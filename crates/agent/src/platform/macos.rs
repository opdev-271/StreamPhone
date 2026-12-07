//! macOS, through the tools every Mac ships with: `osascript` (AppleScript),
//! `open` and `pmset`. No extra libraries, at the price of a short process
//! start per call.
//!
//! What is playing comes from the system's own Now Playing where the system
//! has it (a video in a browser, any player), asked through `osascript` too;
//! Spotify and Music are asked themselves where it has not.
//!
//! Permissions macOS will ask for the first time each is needed:
//! - Automation, to read and control Spotify or Music themselves;
//! - Accessibility, to send key combinations (and to lock the screen).
//!
//! The parts that build scripts and read their answers are plain text
//! handling, so they are compiled and tested on every platform.
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{anyhow, bail, Context, Result};

use super::{tidy_apps, AppEntry, MediaCmd};
use crate::protocol::{MediaNow, Volume};

/// Separates the fields a script returns; cannot occur in a track title.
const SEP: char = '\u{1f}';

/// Players we know how to talk to, in order of preference.
const PLAYERS: [&str; 2] = ["Spotify", "Music"];

fn osascript(lines: &[&str]) -> Result<String> {
    let mut command = Command::new("osascript");
    for line in lines {
        command.arg("-e").arg(line);
    }
    let out = command.output().context("running osascript")?;
    if !out.status.success() {
        let problem = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        if problem.contains("1002") || problem.contains("not allowed") {
            bail!("macOS blocked it: allow StreamPhone under System Settings → Privacy & Security → Accessibility");
        }
        if problem.contains("-1743") {
            bail!("macOS blocked it: allow StreamPhone under System Settings → Privacy & Security → Automation");
        }
        bail!("{problem}");
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim_end_matches(['\n', '\r']).to_owned())
}

/// Runs a script in JavaScript for Automation and returns what it answered.
/// These scripts ask a private part of the system, which may stop answering
/// with any update: they get three seconds, and every failure is "no answer".
fn jxa(script: &str, argument: Option<&str>) -> Option<String> {
    let mut command = Command::new("/usr/bin/osascript");
    command.args(["-l", "JavaScript", "-e", script]);
    if let Some(argument) = argument {
        command.arg(argument);
    }
    let mut child = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(25)),
            Ok(Some(_)) => return None,
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    // The answer is one short line, well within what the pipe holds.
    let mut answer = Vec::new();
    child.stdout.take()?.read_to_end(&mut answer).ok()?;
    Some(String::from_utf8_lossy(&answer).trim_end_matches(['\n', '\r']).to_owned())
}

/// Asks the system what is playing, in any app: a video in a browser as well
/// as Spotify or Music. Since macOS 15.4 the system tells this to Apple's own
/// programs only, and `osascript` is one. Answers the fields joined by the
/// separator, nothing when nothing plays, "unavailable" on an older macOS.
/// Cover art does not come through this way.
const NOW_PLAYING_JXA: &str = r#"
function run() {
  try {
    $.NSBundle.bundleWithPath('/System/Library/PrivateFrameworks/MediaRemote.framework/').load;
    var request = $.NSClassFromString('MRNowPlayingRequest');
    if (request.isNil()) return 'unavailable';
    var item = request.localNowPlayingItem;
    if (!item || item.isNil()) return '';
    var info = item.nowPlayingInfo;
    if (!info || info.isNil()) return '';
    function value(key) {
      try {
        var found = info.valueForKey('kMRMediaRemoteNowPlayingInfo' + key);
        return found && !found.isNil() ? found.js : undefined;
      } catch (e) {
        return undefined;
      }
    }
    function text(key) {
      var found = value(key);
      return found === undefined || found === null ? '' : String(found);
    }
    function number(key) {
      var found = Number(value(key));
      return isFinite(found) ? found : 0;
    }
    var rate = number('PlaybackRate');
    var flag;
    try { flag = request.localIsPlaying; } catch (e) {}
    var playing = flag === undefined || flag === null ? rate > 0 : !!flag;
    var position = NaN;
    try { position = Number(item.metadata.calculatedPlaybackPosition); } catch (e) {}
    if (!isFinite(position)) {
      position = number('ElapsedTime');
      var stamp = value('Timestamp');
      if (playing && stamp instanceof Date) position += Math.max(0, (Date.now() - stamp.getTime()) / 1000) * (rate || 1);
    }
    var duration = number('Duration');
    if (duration > 0 && position > duration) position = duration;
    var app = '';
    try {
      var client = request.localNowPlayingPlayerPath.client;
      app = String(client.displayName.js || client.bundleIdentifier.js || '');
    } catch (e) {}
    var sep = String.fromCharCode(31);
    return [app, text('Title'), text('Artist'), text('Album'), playing ? 'playing' : 'paused', Math.max(0, position), duration].join(sep);
  } catch (e) {
    return '';
  }
}
"#;

/// Sends a command (2 play/pause, 4 next, 5 previous) to whatever the system
/// shows as playing. Answers "sent", or "idle" when nothing is, so nothing
/// gets started out of the blue.
const MEDIA_COMMAND_JXA: &str = r#"
function run(argv) {
  try {
    $.NSBundle.bundleWithPath('/System/Library/PrivateFrameworks/MediaRemote.framework/').load;
    var request = $.NSClassFromString('MRNowPlayingRequest');
    if (request.isNil()) return 'unavailable';
    var item = request.localNowPlayingItem;
    if (!item || item.isNil()) return 'idle';
    var command = parseInt(argv[0], 10);
    try {
      ObjC.bindFunction('MRMediaRemoteSendCommand', ['bool', ['int', 'id']]);
      if ($.MRMediaRemoteSendCommand(command, $())) return 'sent';
    } catch (e) {}
    var controller = $.NSClassFromString('MRNowPlayingController').localRouteController;
    controller.sendCommandOptionsCompletion(command, $.NSDictionary.alloc.init, null);
    return 'sent';
  } catch (e) {
    return 'failed';
  }
}
"#;

/// The system's answer about what is playing: app, title, artist, album,
/// state, position and length in seconds.
fn parse_system_playing(answer: &str) -> Option<MediaNow> {
    let fields: Vec<&str> = answer.split(SEP).collect();
    let [app, title, artist, album, state, position, duration] = fields[..] else { return None };
    if title.trim().is_empty() {
        return None;
    }
    Some(MediaNow {
        title: title.to_owned(),
        artist: artist.to_owned(),
        album: album.to_owned(),
        app: app.to_owned(),
        playing: state == "playing",
        position_ms: (number(position) * 1000.0).max(0.0) as u64,
        duration_ms: (number(duration) * 1000.0).max(0.0) as u64,
        art: None,
    })
}

/// Text as an AppleScript string literal.
fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

fn is_running(app: &str) -> bool {
    osascript(&[&format!("application {} is running", quoted(app))]).is_ok_and(|answer| answer == "true")
}

fn player() -> Option<&'static str> {
    PLAYERS.into_iter().find(|app| is_running(app))
}

/// The script that asks a player what it is playing. Spotify reports the
/// length in milliseconds, Music in seconds; both are returned as seconds.
fn now_playing_script(app: &str) -> Vec<String> {
    let seconds = if app == "Spotify" { "((duration of current track) / 1000)" } else { "(duration of current track)" };
    vec![
        "set sep to ASCII character 31".to_owned(),
        format!("tell application {}", quoted(app)),
        "if player state is stopped then return \"\"".to_owned(),
        format!(
            "return (name of current track) & sep & (artist of current track) & sep & (album of current track) & sep & (player state as text) & sep & (player position as text) & sep & ({seconds} as text)"
        ),
        "end tell".to_owned(),
    ]
}

/// A number as AppleScript prints it: the decimal mark follows the system
/// language, so "187,5" and "187.5" both occur.
fn number(text: &str) -> f64 {
    text.trim().replace(',', ".").parse().unwrap_or(0.0)
}

fn parse_now_playing(app: &str, answer: &str) -> Option<MediaNow> {
    let fields: Vec<&str> = answer.split(SEP).collect();
    let [title, artist, album, state, position, duration] = fields[..] else { return None };
    Some(MediaNow {
        title: title.to_owned(),
        artist: artist.to_owned(),
        album: album.to_owned(),
        app: app.to_owned(),
        playing: state.trim() == "playing",
        position_ms: (number(position) * 1000.0).max(0.0) as u64,
        duration_ms: (number(duration) * 1000.0).max(0.0) as u64,
        art: None,
    })
}

pub fn media_now() -> Result<Option<MediaNow>> {
    // Whatever plays, as the system knows it; else Spotify or Music themselves.
    if let Some(now) = jxa(NOW_PLAYING_JXA, None).as_deref().and_then(parse_system_playing) {
        return Ok(Some(now));
    }
    let Some(app) = player() else { return Ok(None) };
    let script = now_playing_script(app);
    let lines: Vec<&str> = script.iter().map(String::as_str).collect();
    Ok(parse_now_playing(app, &osascript(&lines)?))
}

/// Cover art is not available either way without writing files.
pub fn media_art() -> Result<Option<Vec<u8>>> {
    Ok(None)
}

pub fn media_command(cmd: MediaCmd) -> Result<()> {
    // The numbers the system's media commands go by.
    let code = match cmd {
        MediaCmd::PlayPause => "2",
        MediaCmd::Next => "4",
        MediaCmd::Prev => "5",
    };
    if jxa(MEDIA_COMMAND_JXA, Some(code)).as_deref() == Some("sent") {
        return Ok(());
    }
    let app = player().ok_or_else(|| anyhow!("nothing is playing on this Mac"))?;
    let verb = match cmd {
        MediaCmd::PlayPause => "playpause",
        MediaCmd::Next => "next track",
        MediaCmd::Prev => "previous track",
    };
    osascript(&[&format!("tell application {} to {verb}", quoted(app))]).map(drop)
}

/// "50,false" → half volume, not muted. Some outputs (HDMI, some DACs) have
/// no software volume and answer "missing value".
fn parse_volume(answer: &str) -> Result<Volume> {
    let (level, muted) = answer.split_once(',').ok_or_else(|| anyhow!("unexpected volume answer: {answer}"))?;
    let level: f32 = level.trim().parse().map_err(|_| anyhow!("this audio output has no volume control"))?;
    Ok(Volume { level: (level / 100.0).clamp(0.0, 1.0), muted: muted.trim() == "true" })
}

pub fn volume() -> Result<Volume> {
    parse_volume(&osascript(&[
        "set v to get volume settings",
        "return (output volume of v as text) & \",\" & (output muted of v as text)",
    ])?)
}

pub fn set_volume(level: f32) -> Result<()> {
    let percent = (level.clamp(0.0, 1.0) * 100.0).round() as u32;
    osascript(&[&format!("set volume output volume {percent}")]).map(drop)
}

pub fn toggle_mute() -> Result<()> {
    osascript(&["set volume output muted not (output muted of (get volume settings))"]).map(drop)
}

/// How `open` should be called for a launch target: an app by name, or a
/// file, folder or link.
fn open_arguments(target: &str, args: Option<&str>) -> Vec<String> {
    let mut out = Vec::new();
    // "Safari" or "Visual Studio Code": no path, no scheme, so an app's name.
    let by_name = !target.contains('/') && !target.contains(':') && !target.starts_with('~');
    if by_name {
        out.push("-a".to_owned());
    }
    // `open` does not expand "~" itself (no shell is involved).
    match (target.strip_prefix("~/"), std::env::var("HOME")) {
        (Some(rest), Ok(home)) => out.push(format!("{home}/{rest}")),
        _ => out.push(target.to_owned()),
    }
    if let Some(args) = args.filter(|a| !a.trim().is_empty()) {
        out.push("--args".to_owned());
        out.extend(args.split_whitespace().map(str::to_owned));
    }
    out
}

pub fn launch(target: &str, args: Option<&str>) -> Result<()> {
    let status = Command::new("open").args(open_arguments(target, args)).status().context("running open")?;
    if !status.success() {
        bail!("macOS could not open \"{target}\"");
    }
    Ok(())
}

/// The apps in the folders macOS keeps them in; a key opens one by its path.
pub fn apps() -> Result<Vec<AppEntry>> {
    let mut folders: Vec<std::path::PathBuf> =
        ["/Applications", "/Applications/Utilities", "/System/Applications", "/System/Applications/Utilities"].into_iter().map(std::path::PathBuf::from).collect();
    if let Ok(home) = std::env::var("HOME") {
        folders.push(std::path::Path::new(&home).join("Applications"));
    }
    let mut found = Vec::new();
    for folder in folders {
        let Ok(entries) = std::fs::read_dir(&folder) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|ending| ending.to_str()) != Some("app") {
                continue;
            }
            let Some(name) = path.file_stem().and_then(|name| name.to_str()) else { continue };
            found.push(AppEntry { name: name.to_owned(), target: path.to_string_lossy().into_owned() });
        }
    }
    Ok(tidy_apps(found))
}

/// Keys without a character, by their macOS key code.
fn key_code(name: &str) -> Option<u8> {
    Some(match name {
        "enter" | "return" => 36,
        "tab" => 48,
        "space" => 49,
        "backspace" => 51,
        "esc" | "escape" => 53,
        "delete" | "del" => 117,
        "home" => 115,
        "end" => 119,
        "pageup" => 116,
        "pagedown" => 121,
        "left" => 123,
        "right" => 124,
        "down" => 125,
        "up" => 126,
        "f1" => 122,
        "f2" => 120,
        "f3" => 99,
        "f4" => 118,
        "f5" => 96,
        "f6" => 97,
        "f7" => 98,
        "f8" => 100,
        "f9" => 101,
        "f10" => 109,
        "f11" => 103,
        "f12" => 111,
        _ => return None,
    })
}

/// "cmd+shift+4" → the AppleScript line that presses it. `ctrl`, `alt` and
/// `win` keep their Windows names so one config works on both systems; `win`
/// is the Command key.
fn keys_script(combo: &str) -> Result<String> {
    let mut modifiers: Vec<&str> = Vec::new();
    let mut key: Option<String> = None;
    for part in combo.split('+') {
        let name = part.trim().to_ascii_lowercase();
        let modifier = match name.as_str() {
            "ctrl" | "control" => Some("control down"),
            "shift" => Some("shift down"),
            "alt" | "option" | "opt" => Some("option down"),
            "cmd" | "command" | "win" | "meta" | "super" => Some("command down"),
            _ => None,
        };
        match modifier {
            Some(modifier) => {
                if !modifiers.contains(&modifier) {
                    modifiers.push(modifier);
                }
            }
            None if key.is_some() => bail!("more than one key in \"{combo}\""),
            None => {
                key = Some(match key_code(&name) {
                    Some(code) => format!("key code {code}"),
                    None if name.chars().count() == 1 => format!("keystroke {}", quoted(&name)),
                    None => bail!("unknown key \"{part}\" in \"{combo}\""),
                });
            }
        }
    }
    let key = key.ok_or_else(|| anyhow!("no key in \"{combo}\""))?;
    let using = if modifiers.is_empty() { String::new() } else { format!(" using {{{}}}", modifiers.join(", ")) };
    Ok(format!("tell application \"System Events\" to {key}{using}"))
}

pub fn send_keys(combo: &str) -> Result<()> {
    osascript(&[&keys_script(combo)?]).map(drop)
}

/// Control-Command-Q is the system's own "Lock Screen" shortcut.
pub fn lock() -> Result<()> {
    send_keys("ctrl+cmd+q")
}

pub fn display_off() -> Result<()> {
    let status = Command::new("pmset").arg("displaysleepnow").status().context("running pmset")?;
    if !status.success() {
        bail!("pmset could not put the display to sleep");
    }
    Ok(())
}

/// A yes/no question on the Mac's screen; "No" is the default.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn confirm(title: &str, text: &str) -> bool {
    let script = format!(
        "display dialog {} with title {} buttons {{\"No\", \"Yes\"}} default button \"No\" with icon note giving up after 90",
        quoted(text),
        quoted(title)
    );
    osascript(&[&script]).is_ok_and(|answer| answer.contains("Yes"))
}

/// The firewall is only handled on Windows.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn firewall_open(_port: u16) -> Option<bool> {
    None
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn open_firewall(_port: u16) -> Result<()> {
    Err(anyhow::anyhow!("not supported on this system"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_combos_become_applescript() {
        assert_eq!(keys_script("cmd+shift+4").unwrap(), "tell application \"System Events\" to keystroke \"4\" using {command down, shift down}");
        assert_eq!(keys_script("ctrl+alt+esc").unwrap(), "tell application \"System Events\" to key code 53 using {control down, option down}");
        assert_eq!(keys_script("f5").unwrap(), "tell application \"System Events\" to key code 96");
        assert_eq!(keys_script("win+\"").unwrap(), "tell application \"System Events\" to keystroke \"\\\"\" using {command down}");
        assert!(keys_script("ctrl+shift").is_err());
        assert!(keys_script("ctrl+a+b").is_err());
        assert!(keys_script("ctrl+nonsense").is_err());
    }

    #[test]
    fn players_answers_are_understood() {
        let answer = ["Píseň \"X\"", "Kapela", "Album", "playing", "62,5", "187.4"].join(&SEP.to_string());
        let now = parse_now_playing("Spotify", &answer).unwrap();
        assert_eq!((now.title.as_str(), now.app.as_str(), now.playing), ("Píseň \"X\"", "Spotify", true));
        assert_eq!((now.position_ms, now.duration_ms), (62_500, 187_400));
        assert!(parse_now_playing("Music", "").is_none());
        assert!(now_playing_script("Spotify")[3].contains("/ 1000"));
        assert!(!now_playing_script("Music")[3].contains("/ 1000"));
    }

    #[test]
    fn the_systems_now_playing_is_understood() {
        let answer = ["Google Chrome", "A video – YouTube", "", "", "playing", "62.5", "187.4"].join(&SEP.to_string());
        let now = parse_system_playing(&answer).unwrap();
        assert_eq!((now.app.as_str(), now.title.as_str(), now.playing), ("Google Chrome", "A video – YouTube", true));
        assert_eq!((now.position_ms, now.duration_ms), (62_500, 187_400));
        let paused = ["Spotify", "Song", "Band", "Album", "paused", "0", "0"].join(&SEP.to_string());
        assert!(!parse_system_playing(&paused).unwrap().playing);
        // Nothing playing, an older macOS, or a title that is missing.
        assert!(parse_system_playing("").is_none());
        assert!(parse_system_playing("unavailable").is_none());
        assert!(parse_system_playing(&["Safari", " ", "", "", "playing", "1", "2"].join(&SEP.to_string())).is_none());
        // The scripts ask for the names the system uses.
        assert!(NOW_PLAYING_JXA.contains("MRNowPlayingRequest") && NOW_PLAYING_JXA.contains("String.fromCharCode(31)"));
        assert!(MEDIA_COMMAND_JXA.contains("MRMediaRemoteSendCommand"));
    }

    #[test]
    fn volume_answers_are_understood() {
        let v = parse_volume("50,false").unwrap();
        assert_eq!((v.level, v.muted), (0.5, false));
        assert!(parse_volume("0,true").unwrap().muted);
        assert!(parse_volume("missing value,false").is_err());
    }

    #[test]
    fn launch_targets_map_to_open() {
        assert_eq!(open_arguments("Safari", None), ["-a", "Safari"]);
        assert_eq!(open_arguments("https://example.com", None), ["https://example.com"]);
        assert_eq!(open_arguments("/Applications/Notes.app", Some("--new  window")), ["/Applications/Notes.app", "--args", "--new", "window"]);
        assert_eq!(open_arguments("spotify:", Some(" ")), ["spotify:"]);
    }
}
