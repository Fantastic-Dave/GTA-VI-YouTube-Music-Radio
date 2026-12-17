//! The music app the station plays: a YouTube Music desktop app, signed in to the player's own Google account so their
//! library, liked songs and playlists are all there. Everything else in the DLL asks this module "is this session /
//! this process the player?" instead of looking for Spotify.
//!
//! Supported out of the box (any one of them, installed and signed in):
//! - Pear Desktop (formerly th-ch/youtube-music, "YouTube Music.exe"), https://github.com/pear-devs/pear-desktop
//! - YTMDesktop ("YouTube Music Desktop App.exe"), https://github.com/ytmdesktop/ytmdesktop
//! Both are Electron apps: they publish a Windows media session (play / pause / skip / title / artist / cover) and play
//! their audio from their own process tree, which is all the station needs (link.rs, beat.rs, inject.rs).
//!
//! vi_radio.toml (all optional):
//! - `player_exe = "Some Player.exe, Other.exe"`: process names to capture (replaces the defaults)
//! - `player_id = "some.app.id"`: text the media session's app id contains (replaces the defaults). The log line
//!   "link: media sessions: ..." lists the ids it sees, to copy from.
//! - `player_path = "C:\...\YouTube Music.exe"`: the app to start when the station is tuned and it is not running
//! - `launch_player = false`: never start the app (default true: started once per game session if found)
//!
//! A browser tab or a browser-installed YouTube Music (PWA) is not supported: its media session is the browser's, and
//! capturing the browser's process tree would put every tab's sound on the radio.
use crate::log;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

/// The station's name on the wheel (setup.rs NAME_MAX holds it).
pub const STATION_NAME: &str = "YouTube Music";

const DEFAULT_EXES: [&str; 3] = ["YouTube Music.exe", "Pear Desktop.exe", "YouTube Music Desktop App.exe"];
/// Lowercase pieces of the app ids the supported apps publish their media session under (com.github.th-ch.youtube-music,
/// app.ytmd, or the exe name when an app sets none).
const DEFAULT_IDS: [&str; 6] = ["youtube-music", "youtube music", "youtubemusic", "ytmd", "th-ch", "pear"];

struct Cfg { exes: Vec<String>, ids: Vec<String>, path: Option<PathBuf>, launch: bool }

fn cfg() -> &'static Cfg {
    static C: OnceLock<Cfg> = OnceLock::new();
    C.get_or_init(|| {
        let toml = std::fs::read_to_string(crate::our_dir().join("vi_radio.toml")).unwrap_or_default();
        let c = parse(&toml);
        log(&format!("player: YouTube Music via processes [{}], media session ids containing [{}]{}{}",
            c.exes.join(", "), c.ids.join(", "),
            c.path.as_ref().map(|p| format!(", player_path {}", p.display())).unwrap_or_default(),
            if c.launch { "" } else { ", launch_player = false" }));
        c
    })
}

fn parse(toml: &str) -> Cfg {
    let list = |key: &str, default: &[&str]| -> Vec<String> {
        let v: Vec<String> = raw_value(toml, key).map(|v| v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect())
            .unwrap_or_default();
        if v.is_empty() { default.iter().map(|s| s.to_string()).collect() } else { v }
    };
    let exes = list("player_exe", &DEFAULT_EXES);
    let ids = list("player_id", &DEFAULT_IDS).into_iter().map(|s| s.to_lowercase()).collect();
    let path = raw_value(toml, "player_path").filter(|p| !p.is_empty()).map(PathBuf::from);
    let launch = raw_value(toml, "launch_player").map(|v| v.to_ascii_lowercase() != "false").unwrap_or(true);
    Cfg { exes, ids, path, launch }
}

/// `key = value` as written (case and inner spaces kept, one pair of quotes taken off; `#` starts a comment); the last
/// line with the key wins. Paths and exe names need their case and spaces, unlike link.rs's toml_value.
fn raw_value(toml: &str, key: &str) -> Option<String> {
    toml.lines().rev().find_map(|l| {
        let l = l.split('#').next().unwrap_or("");
        let (k, v) = l.split_once('=')?;
        if !k.trim().eq_ignore_ascii_case(key) { return None; }
        let v = v.trim();
        let v = v.strip_prefix('"').and_then(|v| v.strip_suffix('"'))
            .or_else(|| v.strip_prefix('\'').and_then(|v| v.strip_suffix('\''))).unwrap_or(v);
        Some(v.trim().to_string())
    })
}

/// A media session's app id (SourceAppUserModelId) is the player's.
pub fn is_session(app_id: &str) -> bool {
    let id = app_id.to_lowercase();
    cfg().ids.iter().any(|p| id.contains(p.as_str()))
}

/// A process's exe name (no path) is the player's.
pub fn is_exe(name: &str) -> bool { cfg().exes.iter().any(|e| e.eq_ignore_ascii_case(name)) }

static LAUNCHED: AtomicBool = AtomicBool::new(false);

/// The station is wanted and the player is not running: start it, once per game session (the player signs in once in
/// the app; it stays signed in). Called from the link thread.
pub fn launch_once() {
    if !cfg().launch || LAUNCHED.swap(true, Ordering::SeqCst) { return; }
    if !crate::inject::spotify_pids().is_empty() { return; } // running, just no media session yet (nothing played)
    let Some(exe) = find_installed() else {
        log("player: no YouTube Music app found to start (install Pear Desktop, or set player_path in vi_radio.toml)");
        return;
    };
    match std::process::Command::new(&exe).spawn() {
        Ok(_) => log(&format!("player: started {} (sign in there once to get your own playlists)", exe.display())),
        Err(e) => log(&format!("player: could not start {}: {e}", exe.display())),
    }
}

/// player_path, else the usual per-user and per-machine install folders of the supported apps.
fn find_installed() -> Option<PathBuf> {
    if let Some(p) = &cfg().path { return p.is_file().then(|| p.clone()); }
    let mut roots = Vec::new();
    if let Ok(l) = std::env::var("LOCALAPPDATA") { roots.push(PathBuf::from(l).join("Programs")); }
    for v in ["ProgramFiles", "ProgramFiles(x86)"] { if let Ok(p) = std::env::var(v) { roots.push(PathBuf::from(p)); } }
    let dirs = ["youtube-music", "pear-desktop", "Pear Desktop", "YouTube Music", "youtube-music-desktop-app", "YouTube Music Desktop App"];
    for r in &roots {
        for d in dirs {
            for e in DEFAULT_EXES {
                let p = r.join(d).join(e);
                if p.is_file() { return Some(p); }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_overrides() {
        let c = parse("");
        assert!(c.exes.iter().any(|e| e == "YouTube Music.exe") && c.launch && c.path.is_none());
        let c = parse("player_exe = \"My Player.exe, Other.exe\" # mine\nplayer_id = Some.App\nlaunch_player = FALSE\n\
                       player_path = 'C:\\Apps\\My Player.exe'");
        assert_eq!(c.exes, vec!["My Player.exe", "Other.exe"]);
        assert_eq!(c.ids, vec!["some.app"]);
        assert!(!c.launch);
        assert_eq!(c.path, Some(PathBuf::from("C:\\Apps\\My Player.exe")));
    }
    #[test]
    fn ids_match() {
        let c = parse("");
        let m = |id: &str| { let id = id.to_lowercase(); c.ids.iter().any(|p| id.contains(p.as_str())) };
        assert!(m("com.github.th-ch.youtube-music"));
        assert!(m("app.ytmd"));
        assert!(m("YouTube Music.exe"));
        assert!(!m("Spotify.exe"));
        assert!(!m("Chrome"));
    }
}
