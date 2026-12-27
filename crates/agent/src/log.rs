//! The desktop app's log: a file next to the config, since a window has no
//! console to print to. It is what a problem report needs. When it grows past
//! a megabyte the previous part is kept as `streamphone.old.log`.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::config::Config;

const NAME: &str = "streamphone.log";
const OLD: &str = "streamphone.old.log";
const MAX_SIZE: u64 = 1024 * 1024;

struct LogFile {
    dir: PathBuf,
    /// `None` only while the files are being swapped, or when that failed.
    file: Option<File>,
    size: u64,
}

impl LogFile {
    fn open(dir: &Path) -> io::Result<Self> {
        std::fs::create_dir_all(dir)?;
        let file = OpenOptions::new().create(true).append(true).open(dir.join(NAME))?;
        let size = file.metadata()?.len();
        Ok(Self { dir: dir.to_owned(), file: Some(file), size })
    }

    fn swap(&mut self) -> io::Result<()> {
        // Windows does not rename a file that is open.
        self.file = None;
        let moved = std::fs::rename(self.dir.join(NAME), self.dir.join(OLD));
        *self = Self::open(&self.dir.clone())?;
        if moved.is_err() {
            // Somebody holds the file; try again a megabyte later.
            self.size = 0;
        }
        Ok(())
    }
}

impl Write for LogFile {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.size > 0 && self.size + bytes.len() as u64 > MAX_SIZE {
            self.swap()?;
        }
        let Some(file) = self.file.as_mut() else { return Ok(bytes.len()) };
        let written = file.write(bytes)?;
        self.size += written as u64;
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.as_mut().map_or(Ok(()), |file| file.flush())
    }
}

/// Sends the agent's messages, and the reason of a crash, to the log file.
/// Returns where it is.
pub fn start() -> Option<PathBuf> {
    let dir = Config::default_path().parent()?.to_owned();
    let file = LogFile::open(&dir).ok()?;
    tracing_subscriber::fmt().with_target(false).with_ansi(false).with_writer(Mutex::new(file)).try_init().ok()?;
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        tracing::error!("crashed: {info}");
        usual(info);
    }));
    tracing::info!("StreamPhone {} on {}", env!("CARGO_PKG_VERSION"), std::env::consts::OS);
    Some(dir.join(NAME))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_log_starts_over_and_keeps_the_previous_part() {
        let dir = std::env::temp_dir().join(format!("streamphone-log-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut log = LogFile::open(&dir).unwrap();
        log.write_all(&vec![b'a'; MAX_SIZE as usize]).unwrap();
        log.write_all(b"next").unwrap();
        assert_eq!(std::fs::read(dir.join(NAME)).unwrap(), b"next");
        assert_eq!(std::fs::metadata(dir.join(OLD)).unwrap().len(), MAX_SIZE);
        drop(log);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
