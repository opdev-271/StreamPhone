//! Everything OS-specific lives behind this module. Each platform exposes the
//! same free functions; all of them block and are called via `spawn_blocking`.
//!
//! Windows and macOS are implemented; Linux gets the stub until it is ported.

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use self::windows::*;

// Also built for tests elsewhere: its text handling is checked on every platform.
#[cfg(any(target_os = "macos", test))]
mod macos;
#[cfg(target_os = "macos")]
pub use self::macos::*;

#[cfg(not(any(windows, target_os = "macos")))]
mod stub;
#[cfg(not(any(windows, target_os = "macos")))]
pub use self::stub::*;

/// Media transport commands.
#[derive(Debug, Clone, Copy)]
pub enum MediaCmd {
    PlayPause,
    Next,
    Prev,
}

/// An app installed on the computer, and what a key has to open to start it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct AppEntry {
    pub name: String,
    pub target: String,
}

/// Tidies a list of apps for the editor: leaves out the manuals, web links
/// and uninstallers that installers put next to their programs, keeps one
/// entry per target and sorts by name.
#[cfg_attr(not(any(windows, target_os = "macos", test)), allow(dead_code))]
pub fn tidy_apps(mut apps: Vec<AppEntry>) -> Vec<AppEntry> {
    const DOCUMENTS: [&str; 8] = [".url", ".htm", ".html", ".txt", ".pdf", ".chm", ".rtf", ".md"];
    const REMOVERS: [&str; 5] = ["uninstall", "odinstal", "deinstall", "désinstall", "desinstal"];
    let mut seen = std::collections::HashSet::new();
    apps.retain(|app| {
        let name = app.name.trim().to_lowercase();
        let target = app.target.to_lowercase();
        !name.is_empty()
            && !target.is_empty()
            && !target.starts_with("http://")
            && !target.starts_with("https://")
            && !DOCUMENTS.iter().any(|ending| target.ends_with(ending))
            && !REMOVERS.iter().any(|word| name.starts_with(word))
            && seen.insert(target)
    });
    apps.sort_by_cached_key(|app| app.name.to_lowercase());
    apps
}

/// Expands `%NAME%` environment references in a launch target.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn expand_env(input: &str) -> String {
    let mut out = String::new();
    let mut rest = input;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('%') {
            Some(end) => {
                let name = &after[..end];
                match std::env::var(name) {
                    Ok(value) if !name.is_empty() => out.push_str(&value),
                    _ => {
                        out.push('%');
                        out.push_str(name);
                        out.push('%');
                    }
                }
                rest = &after[end + 1..];
            }
            None => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::{expand_env, tidy_apps, AppEntry};

    #[test]
    fn app_lists_lose_manuals_links_and_removers() {
        let app = |name: &str, target: &str| AppEntry { name: name.to_owned(), target: target.to_owned() };
        let tidy = tidy_apps(vec![
            app("Spotify", "shell:AppsFolder\\SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"),
            app("Release Notes", "shell:AppsFolder\\{6D809377}\\VideoLAN\\VLC\\NEWS.txt"),
            app("Node.js website", "https://nodejs.org/"),
            app("Uninstall LFS", "shell:AppsFolder\\C:\\LFS\\UninstallLFS.exe"),
            app("calculator", "shell:AppsFolder\\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"),
            app("Calculator again", "shell:AppsFolder\\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"),
            app("A game", "steam://rungameid/322170"),
            app(" ", "shell:AppsFolder\\Nameless"),
        ]);
        let names: Vec<&str> = tidy.iter().map(|app| app.name.as_str()).collect();
        assert_eq!(names, ["A game", "calculator", "Spotify"]);
    }

    #[test]
    fn expands_known_variables_only() {
        std::env::set_var("SP_TEST_DIR", "C:\\Apps");
        assert_eq!(expand_env("%SP_TEST_DIR%\\x.exe"), "C:\\Apps\\x.exe");
        assert_eq!(expand_env("%SP_NOT_SET_123%\\x"), "%SP_NOT_SET_123%\\x");
        assert_eq!(expand_env("100% done"), "100% done");
        assert_eq!(expand_env("plain"), "plain");
    }
}
