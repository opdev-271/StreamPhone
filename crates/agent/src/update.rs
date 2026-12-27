//! Is there a newer StreamPhone? The agent asks GitHub's list of releases
//! when it starts and every few hours after, and the editor offers the update.
//! On Windows it can install it: the installer of the new release is
//! downloaded from GitHub, checked against the digest GitHub publishes for it,
//! and started; the running app then quits so the installer can replace it.
//!
//! Who gets what: someone on a stable version is offered stable versions only;
//! someone already on a beta (a version newer than the latest stable one) is
//! offered betas too. The editor can switch betas on or off for good.
//!
//! Nothing about the PC is sent: one GET to GitHub's public API.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{json, Value};

use crate::App;

/// GitHub repository the releases come from.
pub const REPOSITORY: &str = "opdev-271/StreamPhone";
const EVERY: Duration = Duration::from_secs(6 * 3600);
/// Largest installer that is downloaded.
const MAX_INSTALLER: u64 = 300 * 1024 * 1024;

#[derive(Clone, Serialize, Debug, PartialEq)]
pub struct Found {
    pub version: String,
    pub prerelease: bool,
    /// The release on GitHub, for the browser.
    pub page: String,
    /// The release notes, cut short.
    pub notes: String,
    #[serde(skip)]
    pub installer: Option<(String, Option<String>)>,
    #[serde(skip)]
    pub apk: Option<String>,
}

#[derive(Default)]
pub struct Updates {
    found: Mutex<Option<Found>>,
    problem: Mutex<Option<String>>,
    last: Mutex<Option<Instant>>,
    busy: AtomicBool,
    installing: AtomicBool,
    wake: tokio::sync::Notify,
}

impl Found {
    /// There is an installer, and a digest to check it against.
    fn checkable(&self) -> bool {
        matches!(&self.installer, Some((_, Some(_))))
    }
}

/// `1.5.0`, `v1.5.0` or `1.5.0-beta.1` → (1, 5, 0).
pub fn version(text: &str) -> Option<(u64, u64, u64)> {
    let core = text.trim().trim_start_matches('v').split(['-', '+', ' ']).next()?;
    let mut parts = core.split('.').map(|p| p.parse::<u64>().ok());
    Some((parts.next()??, parts.next().flatten().unwrap_or(0), parts.next().flatten().unwrap_or(0)))
}

fn text(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_str).unwrap_or("").to_owned()
}

/// The release to offer, if any is newer than `current`. `beta`: `None` means
/// "betas only for someone already past the latest stable version".
pub fn newer(current: &str, releases: &Value, beta: Option<bool>) -> Option<Found> {
    let now = version(current)?;
    let list: Vec<&Value> = releases.as_array()?.iter().filter(|r| r.get("draft").and_then(Value::as_bool) != Some(true)).collect();
    let pre = |r: &Value| r.get("prerelease").and_then(Value::as_bool) == Some(true);
    let stable = list.iter().filter(|r| !pre(r)).filter_map(|r| version(&text(r, "tag_name"))).max();
    let betas = beta.unwrap_or_else(|| stable.is_none_or(|s| now > s));
    let best = list
        .iter()
        .filter(|r| betas || !pre(r))
        .filter_map(|r| version(&text(r, "tag_name")).map(|v| (v, *r)))
        .filter(|(v, _)| *v > now)
        .max_by_key(|(v, _)| *v)?
        .1;

    let assets = best.get("assets").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]);
    let asset = |suffix: &str| assets.iter().find(|a| text(a, "name").ends_with(suffix));
    let installer = asset("_x64-setup.exe").map(|a| {
        let digest = text(a, "digest");
        (text(a, "browser_download_url"), digest.strip_prefix("sha256:").map(str::to_owned))
    });
    let notes: String = text(best, "body").chars().take(3000).collect();
    Some(Found {
        version: text(best, "tag_name").trim_start_matches('v').to_owned(),
        prerelease: pre(best),
        page: text(best, "html_url"),
        notes,
        installer,
        apk: asset(".apk").map(|a| text(a, "browser_download_url")),
    })
}

/// Where the list comes from; overridable so tests can use a stand-in.
fn api() -> String {
    std::env::var("STREAMPHONE_UPDATE_API").unwrap_or_else(|_| format!("https://api.github.com/repos/{REPOSITORY}/releases?per_page=20"))
}

fn testing() -> bool {
    std::env::var_os("STREAMPHONE_UPDATE_API").is_some()
}

/// Only GitHub's own addresses are opened or downloaded from.
fn from_github(url: &str) -> bool {
    testing()
        || ["https://github.com/", "https://objects.githubusercontent.com/", "https://release-assets.githubusercontent.com/"]
            .iter()
            .any(|host| url.starts_with(host))
}

#[cfg(feature = "https")]
fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(20))
        .user_agent(concat!("StreamPhone/", env!("CARGO_PKG_VERSION")))
        .build()
}

#[cfg(feature = "https")]
fn fetch_releases() -> Result<Value, String> {
    agent()
        .get(&api())
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|err| err.to_string())?
        .into_json()
        .map_err(|err| err.to_string())
}

#[cfg(not(feature = "https"))]
fn fetch_releases() -> Result<Value, String> {
    Err("built without HTTPS".to_owned())
}

/// For the installer: no limit on the whole download, which a slow line needs
/// minutes for, only on how long nothing may arrive.
#[cfg(feature = "https")]
fn download_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(20))
        .timeout_read(Duration::from_secs(30))
        .user_agent(concat!("StreamPhone/", env!("CARGO_PKG_VERSION")))
        .build()
}

/// Downloads the installer to the temporary folder and checks its digest.
#[cfg(feature = "https")]
fn download(url: &str, digest: &str, version: &str) -> Result<std::path::PathBuf, String> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    if !from_github(url) {
        return Err("the installer is not on GitHub".to_owned());
    }
    let res = download_agent().get(url).call().map_err(|err| err.to_string())?;
    let mut bytes = Vec::new();
    res.into_reader().take(MAX_INSTALLER + 1).read_to_end(&mut bytes).map_err(|err| err.to_string())?;
    if bytes.len() as u64 > MAX_INSTALLER || bytes.len() < 1024 {
        return Err("the download does not look like an installer".to_owned());
    }
    let got: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
    if !got.eq_ignore_ascii_case(digest) {
        return Err("the download does not match GitHub's digest".to_owned());
    }
    let safe: String = version.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '.').collect();
    let path = std::env::temp_dir().join(format!("StreamPhone_{safe}_x64-setup.exe"));
    std::fs::write(&path, &bytes).map_err(|err| err.to_string())?;
    Ok(path)
}

#[cfg(not(feature = "https"))]
fn download(_url: &str, _digest: &str, _version: &str) -> Result<std::path::PathBuf, String> {
    Err("built without HTTPS".to_owned())
}

impl Updates {
    async fn check(&self, app: &App) {
        if self.busy.swap(true, Ordering::SeqCst) {
            return;
        }
        let beta = beta_setting(app);
        let result = tokio::task::spawn_blocking(fetch_releases).await.unwrap_or_else(|err| Err(err.to_string()));
        match result {
            Ok(releases) => {
                let found = newer(env!("CARGO_PKG_VERSION"), &releases, beta);
                if let Some(found) = &found {
                    tracing::info!("StreamPhone {} is available", found.version);
                }
                *self.found.lock().unwrap() = found;
                *self.problem.lock().unwrap() = None;
            }
            Err(err) => {
                tracing::debug!("update check: {err}");
                *self.problem.lock().unwrap() = Some(err);
            }
        }
        *self.last.lock().unwrap() = Some(Instant::now());
        self.busy.store(false, Ordering::SeqCst);
    }

    /// Asks again now (the editor's button).
    pub fn check_now(&self) {
        self.wake.notify_one();
    }

    /// Whether this build can install an update itself: only on Windows, and
    /// only an installer whose digest GitHub publishes.
    pub fn can_install(&self) -> bool {
        cfg!(windows) && self.found.lock().unwrap().as_ref().is_some_and(Found::checkable)
    }

    pub fn report(&self, app: &App) -> Value {
        let settings = app.config.read().unwrap().extra.get("updates").cloned().unwrap_or(Value::Null);
        json!({
            "current": env!("CARGO_PKG_VERSION"),
            "found": *self.found.lock().unwrap(),
            "checking": self.busy.load(Ordering::SeqCst),
            "checked": self.last.lock().unwrap().is_some(),
            "problem": *self.problem.lock().unwrap(),
            "canInstall": self.can_install(),
            "installing": self.installing.load(Ordering::SeqCst),
            "settings": settings,
        })
    }

    /// The release page, for the browser; only GitHub's.
    pub fn page(&self) -> Option<String> {
        self.found.lock().unwrap().as_ref().map(|f| f.page.clone()).filter(|page| from_github(page))
    }

    /// Downloads and starts the installer, then quits so it can replace us.
    pub async fn install(&self) -> Result<(), String> {
        let found = self.found.lock().unwrap().clone().ok_or("no update")?;
        let (url, digest) = found.installer.clone().ok_or("this release has no Windows installer")?;
        // Nothing to check it against: never started unchecked.
        let digest = digest.ok_or("GitHub gives no digest for this installer")?;
        if !cfg!(windows) {
            return Err("only on Windows".to_owned());
        }
        if self.installing.swap(true, Ordering::SeqCst) {
            return Err("already installing".to_owned());
        }
        let version = found.version.clone();
        let downloaded = tokio::task::spawn_blocking(move || download(&url, &digest, &version)).await;
        let path = match downloaded {
            Ok(Ok(path)) => path,
            Ok(Err(err)) => {
                self.installing.store(false, Ordering::SeqCst);
                return Err(err);
            }
            Err(err) => {
                self.installing.store(false, Ordering::SeqCst);
                return Err(err.to_string());
            }
        };
        let shown = path.to_string_lossy().into_owned();
        let started = tokio::task::spawn_blocking(move || crate::platform::launch(&shown, None)).await;
        if !matches!(started, Ok(Ok(()))) {
            self.installing.store(false, Ordering::SeqCst);
            return Err("the installer did not start".to_owned());
        }
        tracing::info!("installer started; quitting so it can replace this version");
        // Long enough for the editor to get its answer.
        tokio::spawn(async {
            tokio::time::sleep(Duration::from_millis(1500)).await;
            std::process::exit(0);
        });
        Ok(())
    }
}

/// `updates.beta` in the config: true, false, or unset for automatic.
fn beta_setting(app: &App) -> Option<bool> {
    app.config.read().unwrap().extra.get("updates").and_then(|u| u.get("beta")).and_then(Value::as_bool)
}

fn enabled(app: &App) -> bool {
    app.config.read().unwrap().extra.get("updates").and_then(|u| u.get("check")).and_then(Value::as_bool) != Some(false)
}

pub fn spawn(app: Arc<App>) {
    tokio::spawn(async move {
        // Not in the first seconds of the PC's start-up; then every few hours.
        let mut wait = Duration::from_secs(15);
        loop {
            let asked = tokio::select! {
                _ = tokio::time::sleep(wait) => false,
                _ = app.updates.wake.notified() => true,
            };
            wait = EVERY;
            // The editor's button asks even when automatic checks are off.
            if asked || enabled(&app) {
                app.updates.check(&app).await;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str, pre: bool) -> Value {
        json!({
            "tag_name": tag, "prerelease": pre, "draft": false, "html_url": format!("https://github.com/{REPOSITORY}/releases/tag/{tag}"), "body": "notes",
            "assets": [
                { "name": format!("StreamPhone_{}_x64-setup.exe", &tag[1..]), "browser_download_url": format!("https://github.com/x/{tag}.exe"), "digest": "sha256:ab12" },
                { "name": format!("StreamPhone-{}.apk", &tag[1..]), "browser_download_url": format!("https://github.com/x/{tag}.apk") }
            ]
        })
    }

    #[test]
    fn versions_compare_by_number() {
        assert_eq!(version("v1.10.2"), Some((1, 10, 2)));
        assert_eq!(version("1.5.0-beta.1"), Some((1, 5, 0)));
        assert!(version("1.10.0") > version("1.9.9"));
        assert_eq!(version("nonsense"), None);
    }

    #[test]
    fn stable_users_get_stable_versions_only() {
        let list = json!([release("v1.6.0", true), release("v1.5.1", false), release("v1.5.0", false), { "tag_name": "v9.0.0", "draft": true }]);
        let found = newer("1.5.0", &list, None).unwrap();
        assert_eq!(found.version, "1.5.1");
        assert_eq!(found.installer.as_ref().unwrap().1.as_deref(), Some("ab12"));
        assert!(found.apk.unwrap().ends_with(".apk"));
        assert!(newer("1.5.1", &list, None).is_none());
        // Asked for betas, the beta is offered.
        assert_eq!(newer("1.5.1", &list, Some(true)).unwrap().version, "1.6.0");
    }

    #[test]
    fn beta_users_get_betas_too() {
        let list = json!([release("v1.4.3", true), release("v1.2.1", false)]);
        // 1.4.2 is past the latest stable 1.2.1, so it is on the beta line.
        assert_eq!(newer("1.4.2", &list, None).unwrap().version, "1.4.3");
        assert!(newer("1.4.2", &list, Some(false)).is_none());
    }

    #[test]
    fn an_installer_without_a_digest_is_not_installed() {
        let mut one = release("v1.6.0", false);
        assert!(newer("1.5.1", &json!([one.clone()]), None).unwrap().checkable());
        one["assets"][0]["digest"] = Value::Null;
        assert!(!newer("1.5.1", &json!([one]), None).unwrap().checkable());
    }

    #[test]
    fn only_github_addresses_are_used() {
        if testing() {
            return;
        }
        assert!(from_github("https://github.com/opdev-271/StreamPhone/releases/download/v1/a.exe"));
        assert!(!from_github("https://evil.example/a.exe"));
        assert!(!from_github("http://github.com/a.exe"));
    }
}
