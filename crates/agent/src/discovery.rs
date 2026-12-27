//! Lets the phone find the PC by itself.
//!
//! The Android app shouts a question into the local network (a UDP broadcast);
//! every StreamPhone agent with Wi-Fi switched on answers with its name and
//! port, and the app lists them. Finding the PC gives a phone nothing else: it
//! still has to be paired, or allowed by the person at the PC.
//!
//! A phone that is paired already adds its id and a random number. Its PC
//! proves in the answer that it knows the pairing, so the phone follows it to
//! a new address (routers hand out a different one now and then) by itself.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;

use serde_json::json;
use tokio::net::UdpSocket;

use crate::App;

/// What the app sends; anything else is ignored.
const QUESTION: &[u8] = b"StreamPhone?";

/// Whether this is a question for us and, from a paired phone, its id and the
/// random number: `StreamPhone? <id> <nonce>`.
fn asked(message: &[u8]) -> Option<Option<(&str, &str)>> {
    if message == QUESTION {
        return Some(None);
    }
    let rest = std::str::from_utf8(message.strip_prefix(QUESTION)?.strip_prefix(b" ")?).ok()?;
    let (id, nonce) = rest.split_once(' ')?;
    let hex = |text: &str, length: usize| text.len() == length && text.bytes().all(|b| b.is_ascii_hexdigit());
    (hex(id, 16) && hex(nonce, 32)).then_some(Some((id, nonce)))
}

/// The PC's own address on the way to `peer`: the one the answer comes from.
fn facing(peer: SocketAddr) -> Option<Ipv4Addr> {
    let socket = std::net::UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    // Sends nothing; it only makes the system pick the adapter.
    socket.connect(peer).ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(ip) => Some(ip),
        IpAddr::V6(_) => None,
    }
}

/// The PC's name as shown in the phone's list.
pub fn computer_name() -> String {
    sysinfo::System::host_name().filter(|name| !name.trim().is_empty()).unwrap_or_else(|| "Computer".to_owned())
}

/// Only devices on the local network (and this PC itself) get an answer.
fn local(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => ip.is_private() || ip.is_loopback(),
        IpAddr::V6(_) => false,
    }
}

pub async fn run(app: Arc<App>) {
    // Broadcasts arrive on the wildcard address only; the answer itself goes
    // to private addresses alone, and only while Wi-Fi is switched on.
    let socket = match UdpSocket::bind(SocketAddr::from((Ipv4Addr::UNSPECIFIED, app.port))).await {
        Ok(socket) => socket,
        Err(err) => {
            tracing::warn!("phones will not find this PC by themselves: {err}");
            return;
        }
    };
    let answer = json!({ "streamphone": 1, "name": computer_name(), "port": app.port, "version": env!("CARGO_PKG_VERSION") });
    let mut buffer = [0u8; 128];
    loop {
        let Ok((length, from)) = socket.recv_from(&mut buffer).await else {
            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
            continue;
        };
        let Some(paired) = asked(&buffer[..length]) else { continue };
        if !local(from.ip()) || !app.config.read().unwrap().wireless() {
            continue;
        }
        let mut answer = answer.clone();
        if let Some((id, nonce)) = paired {
            // Somebody else's phone: the plain question it also sends is enough.
            let Some(proof) = facing(from).and_then(|ip| app.pairing.locate(id, nonce, ip, app.port)) else { continue };
            answer["proof"] = proof.into();
        }
        let _ = socket.send_to(answer.to_string().as_bytes(), from).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn questions_are_told_apart() {
        assert_eq!(asked(b"StreamPhone?"), Some(None));
        let (id, nonce) = ("0123456789abcdef", "00112233445566778899aabbccddeeff");
        assert_eq!(asked(format!("StreamPhone? {id} {nonce}").as_bytes()), Some(Some((id, nonce))));
        assert_eq!(asked(b"StreamPhone? x y"), None);
        assert_eq!(asked(b"hello"), None);
    }

    #[test]
    fn only_the_local_network_gets_an_answer() {
        assert!(local("192.168.0.20".parse().unwrap()));
        assert!(local("10.1.2.3".parse().unwrap()));
        assert!(local("127.0.0.1".parse().unwrap()));
        assert!(!local("8.8.8.8".parse().unwrap()));
        assert!(!local("::1".parse().unwrap()));
        assert!(!computer_name().is_empty());
    }
}
