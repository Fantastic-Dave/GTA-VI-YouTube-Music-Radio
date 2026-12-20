//! vi_radio.toml, the player's settings: written next to the DLL the first time the mod runs (if it is not there), with
//! every setting listed, explained and commented out at its default, so changing one is: open the file, delete the `#`
//! in front of the line, change the value, save, restart the game. An existing file is never touched.
//!
//! Every setting is still read where it is used (link.rs, player.rs, update.rs); this only makes the file. Its lines
//! are all comments, so a freshly written file changes nothing.
use crate::log;
use std::sync::Once;

pub const FILE: &str = "vi_radio.toml";

/// The file as first written. Windows line endings, so any editor shows it right.
const TEMPLATE: &str = r##"# GTA VI YouTube Music Radio - settings
#
# How to change a setting:
#   1. Delete the "#" at the start of its line (the line starting with the setting's name, e.g. "# fade_in_ms = 2000").
#   2. Change the value after the "=".
#   3. Save this file and restart the game.
# Every setting below is shown at its default, so a line left with its "#" just keeps the default.
# Deleting this file is fine too: a fresh one is written the next time the game starts.
# More help: https://github.com/Fantastic-Dave/GTA-VI-YouTube-Music-Radio#settings


# ---- The station ----

# The station's name on the radio wheel (up to 32 characters).
# station_name = "YouTube Music"

# How long the music takes to rise from silence each time you tune in, in milliseconds (0 to 10000).
# 0 = straight in at full volume.
# fade_in_ms = 2000

# How loud the station is compared with the game's own stations, in dB (-20 to 10).
# Try 3 for a bit louder, -3 for a bit quieter.
# volume_db = 0

# Show the playing song's cover as the station's icon on the wheel (true / false).
# album_art = false


# ---- Playing ----

# Skip songs with the controller: hold d-pad left (the radio wheel) and press B for the next song or X to go back
# (Circle / Square on a DualSense) (true / false).
# controller_skip = true

# YouTube Music already playing on your PC when the game loads is paused, so it only plays through the station
# (true / false). false = it keeps playing on your PC until you tune in, and gets it back when you tune away.
# pause_on_start = true

# Like the game's own stations: once you've tuned in, the music keeps playing while you listen to something else,
# and coming back you hear whatever is playing now (true / false). false = it pauses when you tune away.
# continuous_playback = false

# Radios elsewhere tuned to the station (a shop's, another car's) play it too (true / false).
# false = only your own radio plays it.
# world_radios = false


# ---- The YouTube Music app ----

# Open the YouTube Music app for you when you tune in and it isn't running (true / false).
# launch_player = true

# Where the app is, if it's installed somewhere unusual and isn't found by itself. Example:
# player_path = "D:\Apps\YouTube Music\YouTube Music.exe"

# Only for other YouTube Music desktop apps (Pear Desktop and YTMDesktop already work without these; the values
# below are examples): the app's program name(s), comma-separated,
# player_exe = "YouTube Music.exe, YouTube Music Desktop App.exe"
# and text the app's Windows media session id contains. If the station can't find your app, vi_radio.log has a line
# "player=no YouTube Music media session (other sessions: [...])" listing the ids it sees: put the right one here.
# player_id = "youtube-music"


# ---- Updates ----

# on = new versions download by themselves when the game starts and load at the next start,
# ask = a Yes / No box asks first, off = never checks.
# auto_update = on

# Also take test versions (pre-releases): off, ask or on.
# auto_update_rc = off
"##;

/// Write vi_radio.toml next to the DLL if it is not there. Once per game session; every reader calls it first.
pub fn ensure() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let path = crate::our_dir().join(FILE);
        if path.exists() { return; }
        let text = TEMPLATE.replace('\n', "\r\n");
        // create_new: never over a file that appeared meanwhile
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut f) => {
                use std::io::Write;
                match f.write_all(text.as_bytes()) {
                    Ok(()) => log(&format!("config: wrote {FILE} with every setting at its default (edit it to change them)")),
                    Err(e) => log(&format!("config: could not write {FILE}: {e}")),
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => log(&format!("config: could not create {FILE} ({e}); the defaults are used")),
        }
    });
}

#[cfg(test)]
mod tests {
    use super::TEMPLATE;

    /// Every line is a comment (or empty): a freshly written file changes no setting.
    #[test]
    fn template_sets_nothing() {
        for l in TEMPLATE.lines() {
            let t = l.trim();
            assert!(t.is_empty() || t.starts_with('#'), "not a comment: {l}");
        }
    }

    /// Each setting the mod reads is in the file, as `# key = ...`, so uncommenting it is all a player does.
    #[test]
    fn template_lists_every_setting() {
        for key in ["station_name", "fade_in_ms", "volume_db", "album_art", "controller_skip", "pause_on_start",
                    "continuous_playback", "world_radios", "launch_player", "player_path", "player_exe", "player_id",
                    "auto_update", "auto_update_rc"] {
            let line = format!("# {key} = ");
            assert!(TEMPLATE.lines().any(|l| l.starts_with(&line)), "{key} missing");
        }
    }

    /// Uncommented, each example line parses as the default the code uses.
    #[test]
    fn uncommented_defaults_match_the_code() {
        let on = |key: &str| TEMPLATE.lines().find_map(|l| l.strip_prefix("# ").filter(|r| r.starts_with(&format!("{key} = "))))
            .unwrap().to_string();
        assert_eq!(crate::player::station_name_for_test(&on("station_name")), crate::player::STATION_NAME);
        assert_eq!(on("fade_in_ms"), format!("fade_in_ms = {}", crate::inject::FADE_IN_MS_DEFAULT));
    }
}
