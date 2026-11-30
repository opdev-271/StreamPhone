//! Who is online among the user's friends, through a Discord bot of their own.
//!
//! Discord does not give third-party apps a user's friends list: only games
//! using its Social SDK, after Discord approves them, may read it, and logging
//! in with the user's own token ("self-bot") is against Discord's terms. What
//! any developer may do is run a bot. A bot sees the members of the servers it
//! was invited to, with their online status, activity and voice channel, as
//! long as the "Presence" and "Server Members" intents are switched on for it.
//! So the user creates a bot, invites it to the server where their friends are
//! (their own private server will do), and the agent keeps one live connection
//! to Discord (the gateway) for it.
//!
//! The bot's token stays on the PC: in `discord-bot.json` next to the config,
//! never in the config itself (which goes to the phone) and never in answers
//! of the editor's API.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use serde::Serialize;
use serde_json::{json, Value};

use super::{avatar_key, text, Member, Server, AVATAR_HOST};

/// Servers (guilds), server members, voice states, presences.
const INTENTS: u64 = (1 << 0) | (1 << 1) | (1 << 7) | (1 << 8);
/// Online members listed per server; offline ones only when they are friends.
const MAX_LISTED: usize = 150;
/// Above this many members the full list (with the offline ones) is not asked for.
const MAX_REQUESTED: u64 = 2000;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Default, Debug)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Status {
    /// No token.
    #[default]
    Off,
    Connecting,
    Online,
    /// Discord turned the token down.
    Token,
    /// The Presence or Server Members intent is not switched on.
    Intents,
    /// Discord is unreachable; trying again.
    Offline,
}

#[derive(Default, Clone)]
struct Person {
    username: String,
    global: String,
    nick: String,
    avatar: String,
    bot: bool,
}

#[derive(Default)]
struct Guild {
    name: String,
    people: HashMap<String, Person>,
    /// User id → (status, what they do). Missing means offline.
    presence: HashMap<String, (String, String)>,
    /// User id → (voice channel id, muted or deafened).
    voice: HashMap<String, (String, bool)>,
    channels: HashMap<String, String>,
}

#[derive(Default)]
pub(crate) struct Bot {
    token: Mutex<Option<String>>,
    file: Mutex<Option<PathBuf>>,
    status: Mutex<Status>,
    /// The bot's own user id (also its application id) and name.
    me: Mutex<Option<(String, String)>>,
    guilds: Mutex<HashMap<String, Guild>>,
    /// Changes with the token, so a running connection knows to go.
    generation: AtomicU64,
    wake: tokio::sync::Notify,
}

/// A bot token: three dot-separated base64 parts, about 70 characters.
pub(crate) fn valid_token(token: &str) -> bool {
    (50..=120).contains(&token.len())
        && token.matches('.').count() == 2
        && token.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

fn activity(list: Option<&Value>) -> String {
    let list = list.and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]);
    // A game or a song first, the custom status only when there is nothing else.
    for item in list {
        let kind = item.get("type").and_then(Value::as_u64);
        if kind == Some(4) {
            continue;
        }
        let name = text(item, "name");
        let details = text(item, "details");
        if kind == Some(2) && !details.is_empty() {
            return format!("{name}: {details}");
        }
        if !name.is_empty() {
            return name;
        }
    }
    list.iter()
        .find(|item| item.get("type").and_then(Value::as_u64) == Some(4))
        .map(|item| text(item, "state"))
        .unwrap_or_default()
}

fn muted(state: &Value) -> bool {
    ["self_mute", "mute", "self_deaf", "deaf"].iter().any(|key| state.get(key).and_then(Value::as_bool) == Some(true))
}

impl Guild {
    fn add_member(&mut self, member: &Value) {
        let Some(user) = member.get("user") else { return };
        let id = text(user, "id");
        if id.is_empty() {
            return;
        }
        self.people.insert(
            id,
            Person {
                username: text(user, "username"),
                global: text(user, "global_name"),
                nick: text(member, "nick"),
                avatar: text(user, "avatar"),
                bot: user.get("bot").and_then(Value::as_bool) == Some(true),
            },
        );
    }

    fn set_presence(&mut self, presence: &Value) {
        let id = presence.get("user").map(|user| text(user, "id")).unwrap_or_default();
        if id.is_empty() {
            return;
        }
        let status = text(presence, "status");
        if status.is_empty() || status == "offline" || status == "invisible" {
            self.presence.remove(&id);
        } else {
            self.presence.insert(id, (status, activity(presence.get("activities"))));
        }
    }

    fn set_voice(&mut self, state: &Value) {
        let id = text(state, "user_id");
        let channel = text(state, "channel_id");
        if id.is_empty() {
            return;
        }
        if channel.is_empty() {
            self.voice.remove(&id);
        } else {
            self.voice.insert(id, (channel, muted(state)));
        }
    }

    fn list(value: Option<&Value>) -> &[Value] {
        value.and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
    }

    /// What the phone shows for this server. Avatars found go to `avatars`.
    fn server(&self, id: &str, friends: &[String], avatars: &mut Vec<(String, String)>) -> Server {
        let mut online = 0u64;
        let mut members: Vec<Member> = Vec::new();
        for (user, person) in &self.people {
            if person.bot {
                continue;
            }
            let (status, doing) = self.presence.get(user).cloned().unwrap_or_else(|| ("offline".to_owned(), String::new()));
            let mut handles: Vec<String> = [&person.username, &person.global, &person.nick]
                .iter()
                .map(|name| name.trim().to_lowercase())
                .filter(|name| !name.is_empty())
                .collect();
            handles.dedup();
            let friend = handles.iter().any(|name| friends.contains(name));
            if status != "offline" {
                online += 1;
            } else if !friend {
                continue;
            }
            let avatar = (!person.avatar.is_empty()).then(|| {
                let url = format!("{AVATAR_HOST}avatars/{user}/{}.png?size=64", person.avatar);
                let key = avatar_key(&url);
                avatars.push((key.clone(), url));
                key
            });
            let (voice, muted) = self.voice.get(user).map(|(channel, muted)| (self.channels.get(channel).cloned().unwrap_or_default(), *muted)).unwrap_or_default();
            let name = [&person.nick, &person.global, &person.username].into_iter().find(|name| !name.is_empty()).cloned().unwrap_or_default();
            members.push(Member { name, status, activity: doing, voice, muted, avatar, id: Some(user.clone()), handles, friend });
        }
        // Friends first, then the rest by name; a big server is cut short.
        members.sort_by(|a, b| b.friend.cmp(&a.friend).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
        let mut kept = 0;
        members.retain(|m| {
            kept += 1;
            m.friend || kept <= MAX_LISTED
        });
        Server { id: id.to_owned(), name: self.name.clone(), online, members, problem: None, source: Some("bot") }
    }
}

impl Bot {
    /// Reads the token saved next to the config.
    pub(crate) fn load(&self, dir: &Path) {
        let file = dir.join("discord-bot.json");
        let token = std::fs::read_to_string(&file)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .map(|saved| text(&saved, "token"))
            .filter(|token| valid_token(token));
        *self.token.lock().unwrap() = token;
        *self.file.lock().unwrap() = Some(file);
    }

    /// Saves a new token, or forgets it with `None`, and reconnects.
    pub(crate) fn set_token(&self, token: Option<String>) -> std::io::Result<()> {
        if let Some(file) = self.file.lock().unwrap().clone() {
            match &token {
                Some(token) => std::fs::write(&file, json!({ "token": token }).to_string())?,
                None => match std::fs::remove_file(&file) {
                    Err(err) if err.kind() != std::io::ErrorKind::NotFound => return Err(err),
                    _ => {}
                },
            }
        }
        *self.token.lock().unwrap() = token;
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.wake.notify_one();
        Ok(())
    }

    fn set_status(&self, status: Status) {
        *self.status.lock().unwrap() = status;
    }

    pub(crate) fn covers(&self, id: &str) -> bool {
        self.guilds.lock().unwrap().contains_key(id)
    }

    /// The servers the bot sees, as the phone shows them, or one line saying
    /// what is wrong with the bot.
    pub(crate) fn servers(&self, friends: &[String]) -> (Vec<Server>, Vec<(String, String)>) {
        let status = *self.status.lock().unwrap();
        let mut avatars = Vec::new();
        let guilds = self.guilds.lock().unwrap();
        let mut servers: Vec<Server> = guilds.iter().map(|(id, guild)| guild.server(id, friends, &mut avatars)).collect();
        servers.sort_by_key(|s| s.name.to_lowercase());
        let problem = match status {
            Status::Off | Status::Connecting => None,
            Status::Online if servers.is_empty() => Some("noserver"),
            Status::Online => None,
            Status::Token => Some("token"),
            Status::Intents => Some("intents"),
            Status::Offline => Some("offline"),
        };
        if let Some(problem) = problem {
            servers.insert(0, Server { id: "bot".to_owned(), name: "Discord bot".to_owned(), problem: Some(problem), source: Some("bot"), ..Server::default() });
        }
        (servers, avatars)
    }

    /// For the editor: never the token itself.
    pub(crate) fn report(&self) -> Value {
        let me = self.me.lock().unwrap().clone();
        let guilds = self.guilds.lock().unwrap();
        let mut servers: Vec<Value> = guilds
            .values()
            .map(|g| json!({ "name": g.name, "members": g.people.values().filter(|p| !p.bot).count(), "online": g.presence.len() }))
            .collect();
        servers.sort_by_key(|s| s["name"].as_str().unwrap_or("").to_lowercase());
        json!({
            "configured": self.token.lock().unwrap().is_some(),
            "status": *self.status.lock().unwrap(),
            "name": me.as_ref().map(|(_, name)| name.clone()),
            "invite": me.is_some(),
            "servers": servers,
        })
    }

    /// The address that invites the bot to a server; known once it is online.
    pub(crate) fn invite_url(&self) -> Option<String> {
        // No permissions: the bot only looks.
        self.me.lock().unwrap().as_ref().map(|(id, _)| format!("https://discord.com/oauth2/authorize?client_id={id}&scope=bot&permissions=0"))
    }

    /// Applies one event from the gateway. Returns a message to send back, if any.
    fn dispatch(&self, kind: &str, data: &Value) -> Option<Value> {
        let guild_id = text(data, "guild_id");
        let mut guilds = self.guilds.lock().unwrap();
        match kind {
            "READY" => {
                let user = data.get("user").cloned().unwrap_or_default();
                *self.me.lock().unwrap() = Some((text(&user, "id"), text(&user, "username")));
                drop(guilds);
                self.set_status(Status::Online);
                tracing::info!("Discord bot online: {}", text(&user, "username"));
            }
            "GUILD_CREATE" => {
                if data.get("unavailable").and_then(Value::as_bool) == Some(true) {
                    return None;
                }
                let id = text(data, "id");
                let mut guild = Guild { name: text(data, "name"), ..Guild::default() };
                for channel in Guild::list(data.get("channels")) {
                    guild.channels.insert(text(channel, "id"), text(channel, "name"));
                }
                for member in Guild::list(data.get("members")) {
                    guild.add_member(member);
                }
                for presence in Guild::list(data.get("presences")) {
                    guild.set_presence(presence);
                }
                for state in Guild::list(data.get("voice_states")) {
                    guild.set_voice(state);
                }
                let count = data.get("member_count").and_then(Value::as_u64).unwrap_or(0);
                let missing = (guild.people.len() as u64) < count && count <= MAX_REQUESTED;
                guilds.insert(id.clone(), guild);
                // Big servers come without the members who are offline; ask for all of them.
                if missing {
                    return Some(json!({ "op": 8, "d": { "guild_id": id, "query": "", "limit": 0, "presences": true } }));
                }
            }
            "GUILD_UPDATE" => {
                if let Some(guild) = guilds.get_mut(&text(data, "id")) {
                    guild.name = text(data, "name");
                }
            }
            "GUILD_DELETE" => {
                guilds.remove(&text(data, "id"));
            }
            "GUILD_MEMBERS_CHUNK" => {
                if let Some(guild) = guilds.get_mut(&guild_id) {
                    for member in Guild::list(data.get("members")) {
                        guild.add_member(member);
                    }
                    for presence in Guild::list(data.get("presences")) {
                        guild.set_presence(presence);
                    }
                }
            }
            "GUILD_MEMBER_ADD" | "GUILD_MEMBER_UPDATE" => {
                if let Some(guild) = guilds.get_mut(&guild_id) {
                    guild.add_member(data);
                }
            }
            "GUILD_MEMBER_REMOVE" => {
                if let Some(guild) = guilds.get_mut(&guild_id) {
                    let id = data.get("user").map(|user| text(user, "id")).unwrap_or_default();
                    guild.people.remove(&id);
                    guild.presence.remove(&id);
                    guild.voice.remove(&id);
                }
            }
            "PRESENCE_UPDATE" => {
                if let Some(guild) = guilds.get_mut(&guild_id) {
                    guild.set_presence(data);
                }
            }
            "VOICE_STATE_UPDATE" => {
                if let Some(guild) = guilds.get_mut(&guild_id) {
                    guild.set_voice(data);
                }
            }
            "CHANNEL_CREATE" | "CHANNEL_UPDATE" => {
                if let Some(guild) = guilds.get_mut(&guild_id) {
                    guild.channels.insert(text(data, "id"), text(data, "name"));
                }
            }
            "CHANNEL_DELETE" => {
                if let Some(guild) = guilds.get_mut(&guild_id) {
                    guild.channels.remove(&text(data, "id"));
                }
            }
            _ => {}
        }
        None
    }
}

/// How a connection ended.
#[cfg_attr(not(feature = "https"), allow(dead_code))]
enum End {
    /// The token changed or was removed.
    Changed,
    /// Discord refused the token.
    Token,
    /// The intents are not switched on for the bot.
    Intents,
    /// The connection dropped; `true` when it had been up.
    Lost(bool),
}

/// The gateway's address; overridable so tests can use a stand-in.
#[cfg_attr(not(feature = "https"), allow(dead_code))]
fn gateway() -> String {
    std::env::var("STREAMPHONE_DISCORD_GATEWAY").unwrap_or_else(|_| "wss://gateway.discord.gg/?v=10&encoding=json".to_owned())
}

#[cfg(feature = "https")]
async fn session(bot: &Bot, token: &str, generation: u64) -> End {
    use futures_util::{SinkExt, StreamExt};
    use std::time::Duration;
    use tokio::time::{interval_at, timeout, Instant};
    use tokio_tungstenite::tungstenite::Message;

    let connected = timeout(Duration::from_secs(15), tokio_tungstenite::connect_async(gateway())).await;
    let mut ws = match connected {
        Ok(Ok((ws, _))) => ws,
        Ok(Err(err)) => {
            tracing::debug!("Discord gateway: {err}");
            return End::Lost(false);
        }
        Err(_) => return End::Lost(false),
    };
    let mut seq: Option<u64> = None;
    // Replaced by Discord's own interval as soon as it says hello.
    let mut beat = interval_at(Instant::now() + Duration::from_secs(3600), Duration::from_secs(3600));
    let mut acked = true;
    let mut ready = false;
    loop {
        if bot.generation.load(Ordering::SeqCst) != generation {
            let _ = ws.close(None).await;
            return End::Changed;
        }
        let outgoing: Option<Value> = tokio::select! {
            _ = bot.wake.notified() => None,
            _ = beat.tick() => {
                // No answer to the last heartbeat: the connection is dead.
                if !acked {
                    return End::Lost(ready);
                }
                acked = false;
                Some(json!({ "op": 1, "d": seq }))
            }
            message = ws.next() => {
                let Some(Ok(message)) = message else { return End::Lost(ready) };
                match message {
                    Message::Text(body) => {
                        let Ok(event) = serde_json::from_str::<Value>(body.as_str()) else { continue };
                        if let Some(s) = event.get("s").and_then(Value::as_u64) {
                            seq = Some(s);
                        }
                        let data = event.get("d").cloned().unwrap_or(Value::Null);
                        match event.get("op").and_then(Value::as_u64) {
                            Some(10) => {
                                let every = Duration::from_millis(data.get("heartbeat_interval").and_then(Value::as_u64).unwrap_or(41_250).max(1000));
                                beat = interval_at(Instant::now() + every / 2, every);
                                Some(json!({
                                    "op": 2,
                                    "d": {
                                        "token": token,
                                        "intents": INTENTS,
                                        "large_threshold": 250,
                                        "properties": { "os": std::env::consts::OS, "browser": "StreamPhone", "device": "StreamPhone" },
                                    },
                                }))
                            }
                            Some(11) => {
                                acked = true;
                                None
                            }
                            Some(1) => Some(json!({ "op": 1, "d": seq })),
                            // Reconnect, or a session Discord dropped: start over.
                            Some(7) | Some(9) => return End::Lost(ready),
                            Some(0) => {
                                let kind = event.get("t").and_then(Value::as_str).unwrap_or("");
                                if kind == "READY" {
                                    ready = true;
                                }
                                bot.dispatch(kind, &data)
                            }
                            _ => None,
                        }
                    }
                    Message::Close(frame) => {
                        let code = frame.map(|f| u16::from(f.code)).unwrap_or(0);
                        tracing::info!("Discord gateway closed the connection ({code})");
                        return match code {
                            4004 => End::Token,
                            4013 | 4014 => End::Intents,
                            _ => End::Lost(ready),
                        };
                    }
                    _ => None,
                }
            }
        };
        if let Some(outgoing) = outgoing {
            if ws.send(Message::Text(outgoing.to_string().into())).await.is_err() {
                return End::Lost(ready);
            }
        }
    }
}

/// Keeps the bot connected while it has a token.
pub(crate) async fn run(app: std::sync::Arc<crate::App>) {
    use std::time::Duration;
    let bot = &app.discord.bot;
    bot.load(app.config_path.parent().unwrap_or(Path::new(".")));
    #[cfg(feature = "https")]
    {
        // ureq brings the same provider; installing it twice is harmless.
        let _ = rustls::crypto::ring::default_provider().install_default();
    }
    let mut pause = Duration::from_secs(2);
    loop {
        let token = bot.token.lock().unwrap().clone();
        let generation = bot.generation.load(Ordering::SeqCst);
        let Some(token) = token else {
            bot.set_status(Status::Off);
            bot.guilds.lock().unwrap().clear();
            *bot.me.lock().unwrap() = None;
            bot.wake.notified().await;
            continue;
        };
        if *bot.status.lock().unwrap() == Status::Off {
            bot.set_status(Status::Connecting);
        }

        #[cfg(feature = "https")]
        let end = session(bot, &token, generation).await;
        #[cfg(not(feature = "https"))]
        let end = {
            let _ = (&token, generation);
            End::Lost(false)
        };

        bot.guilds.lock().unwrap().clear();
        let wait = match end {
            End::Changed => {
                *bot.me.lock().unwrap() = None;
                bot.set_status(Status::Connecting);
                pause = Duration::from_secs(2);
                continue;
            }
            End::Token => {
                tracing::warn!("Discord turned the bot's token down");
                *bot.me.lock().unwrap() = None;
                bot.set_status(Status::Token);
                // Nothing to retry until the token is replaced.
                Duration::from_secs(24 * 3600)
            }
            End::Intents => {
                tracing::warn!("the Discord bot needs the Presence and Server Members intents");
                bot.set_status(Status::Intents);
                Duration::from_secs(60)
            }
            End::Lost(was_up) => {
                if was_up {
                    pause = Duration::from_secs(2);
                }
                bot.set_status(Status::Offline);
                let wait = pause;
                pause = (pause * 2).min(Duration::from_secs(120));
                wait
            }
        };
        tokio::select! {
            _ = bot.wake.notified() => {}
            _ = tokio::time::sleep(wait) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bot_with_guild() -> Bot {
        let bot = Bot::default();
        bot.dispatch("READY", &json!({ "user": { "id": "900", "username": "Panel" } }));
        bot.dispatch(
            "GUILD_CREATE",
            &json!({
                "id": "1", "name": "Parta", "member_count": 4,
                "channels": [{ "id": "10", "name": "Herna" }],
                "members": [
                    { "user": { "id": "a", "username": "adam", "global_name": "Adam", "avatar": "abc" } },
                    { "user": { "id": "z", "username": "zuzka_", "global_name": "Zuzka" }, "nick": "Zuzi" },
                    { "user": { "id": "o", "username": "olda" } },
                    { "user": { "id": "900", "username": "Panel", "bot": true } }
                ],
                "presences": [
                    { "user": { "id": "a" }, "status": "online", "activities": [{ "type": 4, "state": "chill" }, { "type": 0, "name": "Factorio" }] },
                    { "user": { "id": "z" }, "status": "idle", "activities": [] }
                ],
                "voice_states": [{ "user_id": "a", "channel_id": "10", "self_mute": true }]
            }),
        );
        bot
    }

    #[test]
    fn online_people_and_offline_friends_are_listed() {
        let bot = bot_with_guild();
        let (servers, avatars) = bot.servers(&["olda".to_owned()]);
        assert_eq!(servers.len(), 1);
        let server = &servers[0];
        assert_eq!((server.name.as_str(), server.online), ("Parta", 2));
        let names: Vec<&str> = server.members.iter().map(|m| m.name.as_str()).collect();
        // The friend first even though offline; the bot itself is never listed.
        assert_eq!(names, ["olda", "Adam", "Zuzi"]);
        assert_eq!(server.members[0].status, "offline");
        let adam = &server.members[1];
        assert_eq!((adam.activity.as_str(), adam.voice.as_str(), adam.muted), ("Factorio", "Herna", true));
        assert_eq!(avatars.len(), 1);
        assert!(avatars[0].1.starts_with("https://cdn.discordapp.com/avatars/a/abc.png"));
    }

    #[test]
    fn offline_people_who_are_not_friends_stay_out() {
        let bot = bot_with_guild();
        let (servers, _) = bot.servers(&[]);
        assert_eq!(servers[0].members.len(), 2);
    }

    #[test]
    fn updates_change_the_list() {
        let bot = bot_with_guild();
        bot.dispatch("PRESENCE_UPDATE", &json!({ "guild_id": "1", "user": { "id": "a" }, "status": "offline" }));
        bot.dispatch("VOICE_STATE_UPDATE", &json!({ "guild_id": "1", "user_id": "z", "channel_id": "10" }));
        let (servers, _) = bot.servers(&[]);
        let names: Vec<&str> = servers[0].members.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, ["Zuzi"]);
        assert_eq!(servers[0].members[0].voice, "Herna");
        bot.dispatch("GUILD_DELETE", &json!({ "id": "1" }));
        let (servers, _) = bot.servers(&[]);
        assert_eq!(servers[0].problem, Some("noserver"));
    }

    #[test]
    fn a_big_server_is_asked_for_its_offline_members() {
        let bot = Bot::default();
        let ask = bot.dispatch("GUILD_CREATE", &json!({ "id": "2", "name": "Big", "member_count": 300, "members": [] }));
        assert_eq!(ask.unwrap()["op"], 8);
    }

    #[test]
    fn tokens_are_checked_and_never_reported() {
        // Built here: a realistic-looking literal would trip secret scanners.
        let shaped = format!("{}.{}.{}", "A".repeat(24), "b".repeat(6), "c-_".repeat(13));
        assert!(valid_token(&shaped));
        assert!(!valid_token("not a token"));
        assert!(!valid_token("a.b.c"));
        let bot = bot_with_guild();
        *bot.token.lock().unwrap() = Some(format!("{}.secret", "A".repeat(24)));
        let report = bot.report().to_string();
        assert!(!report.contains("secret"));
        assert!(report.contains("Parta"));
        assert!(bot.invite_url().unwrap().contains("client_id=900"));
    }
}
