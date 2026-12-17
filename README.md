<h1 align="center">GTA VI YouTube Music Radio</h1>

<h4 align="center">Your YouTube Music library and playlists as a real station on GTA VI's radio wheel, played through the game's own audio</h4>

A fork of [c4k3ss/GTA-VI-Spotify-Radio](https://github.com/c4k3ss/GTA-VI-Spotify-Radio) that plays **YouTube Music**
instead of Spotify. Everything the original does with the game (the station on the wheel, the car speakers, the
loudness matching, song text, dancing to the beat, controller skips) is unchanged; what it talks to on the PC side is
a YouTube Music desktop app that you sign in to with your own Google account, so your library, liked songs and
playlists are what the station plays.

## Features

* **A station on the wheel** - "YouTube Music", with its own icon, next to the game's stations
* **Your account, your playlists** - sign in once in the YouTube Music app; whatever you start there (a playlist, an
  album, your likes, a mix) is what the station plays
* **Through the game's audio** - plays from the car's speakers like any station, with the game's radio volume
* **Follows the radio** - tune to it and YouTube Music plays, tune away and it pauses (or, with
  `continuous_playback = true`, plays on unheard, like a live station)
* **Starts the app for you** - tune to the station with the app closed and it is opened (once per game session)
* **Song and artist on the wheel**, **album cover** as the station icon (optional), **dances to the beat**
* **One file** - `vi_radio.asi`, loaded from your runtime's `mods` folder or through an .asi loader

## Screenshot

The station on the radio wheel, playing a song from a YouTube Music playlist (VODKA 0.7.7):

<p align="center">
  <img src="docs/images/screenshot-1.png" alt="The YouTube Music station on GTA VI's radio wheel: Africa (Metal Cover) by Leo" width="90%">
</p>

## Requirements

* GTA VI, the Xbox Series build **1.0.2.1**, running on PC under a runtime that loads .asi files (see
  [Tested Layers](#tested-layers)).
* A **YouTube Music desktop app** (not a browser tab):
  * **[Pear Desktop](https://github.com/pear-devs/pear-desktop)** (formerly th-ch/youtube-music; recommended), or
  * **[YTMDesktop](https://github.com/ytmdesktop/ytmdesktop)**
* A Google account with YouTube Music (free works; Premium means no ads and background play without limits)
* **Windows 11** (capturing one app's audio needs a recent Windows).

## Install

These steps take about ten minutes the first time. You need the game already running on PC under a runtime such as
larp or VODKA (see [Tested Layers](#tested-layers)).

### Step 1 - Install the YouTube Music app

1. Go to the [Pear Desktop releases page](https://github.com/pear-devs/pear-desktop/releases/latest).
2. Under **Assets**, download the Windows installer (the `.exe` with `Setup` in its name).
3. Run it. Windows SmartScreen may say it "protected your PC" because the app isn't signed: click **More info**, then
   **Run anyway**. It installs for your user and opens by itself.

(Prefer YTMDesktop? Install it from [its releases page](https://github.com/ytmdesktop/ytmdesktop/releases/latest)
instead; the steps below are the same.)

### Step 2 - Sign in to your Google account

1. In the app, click **Sign in** in the top-right corner.
2. Log in with the Google account that has your YouTube Music library (two-step verification works as normal).
3. Click **Library** and check your playlists, albums and liked songs are there.

You only do this once: the app remembers your account. The mod never sees your password; it only tells the app to
play, pause and skip.

**Optional but recommended (free accounts):** in Pear Desktop open **Plugins** in the menu bar and turn on
**Adblocker**, or YouTube's audio ads will play on the car radio too.

### Step 3 - Download the mod

1. Go to this repository's [**Releases**](../../releases/latest) page.
2. Download **`vi_radio.zip`** and **`SHA256SUMS.txt`**.
3. Optional, to check the download isn't damaged: open PowerShell in your Downloads folder and run
   `Get-FileHash vi_radio.zip`. The hash should match the `vi_radio.zip` line in `SHA256SUMS.txt` (ignore upper/lower case).
4. Right-click `vi_radio.zip` > **Extract All**. Inside is `vi_radio.asi`.

### Step 4 - Put it where your runtime loads mods

1. **Close the game** if it's running.
2. **If you have the Spotify version installed, delete its `vi_radio.asi` (or `vi_radio.dll`) first.** Only one copy
   runs per game, and the Spotify one would also update itself back.
3. Copy `vi_radio.asi` into the folder your runtime loads .asi files from:
   * **larp** and other runtimes with their own `mods` folder: the `mods` folder in the runtime's folder (e.g.
     `Larp\mods\`). Create it if it isn't there.
   * **Other runtimes**: install an .asi loader such as [VISE](https://github.com/letilav0/VISE) and put the file in its
     `plugins\` folder, or [ViceASI](https://github.com/PEVsufferer/ViceASI) and put it in its folder, `plugins\` or `scripts\`.

### Step 5 - Play

1. Open the YouTube Music app and **press play on any playlist once**, then pause it if you like. (Windows only lets
   other programs control an app after it has played something since it opened.)
2. Start the game and get in a car (or put headphones on).
3. Hold the radio button (d-pad left on a controller) to open the radio wheel and pick **YouTube Music**.
4. Your music plays through the car radio, and the app goes quiet on your PC. Tune away and it pauses; tune back and
   it carries on.

To change what's playing, Alt+Tab to the app and start another playlist: the station follows within a second.
If the app was closed when you tuned in, the mod opens it for you; press play in it once and tune in again.

### If it doesn't work

* **No "YouTube Music" on the wheel:** the mod didn't load. Check `vi_radio.log` exists next to `vi_radio.asi`. If it
  doesn't, the file is in the wrong folder (see Step 4). If it says "unsupported game build", your game isn't the Xbox
  build 1.0.2.1.
* **Station is there but silent:** press play in the app once, then tune away and back. Check the app's own volume
  slider is at 100%.
* **Log says `player=no YouTube Music media session`:** the mod can't see the app. That line lists the media apps it
  does see; put the right one in `vi_radio.toml` as `player_id = "..."` (see below).
* **Sound comes from your PC instead of the car:** Windows 10 isn't supported; it needs Windows 11.
* Still stuck? [Open an issue](../../issues/new?template=bug_report.yml) and attach `vi_radio.log`.

Settings go in a `vi_radio.toml` text file next to `vi_radio.asi`, one per line, e.g. `album_art = true`. All are
optional.

**Picking what plays:** switch playlists in the app at any time (Alt+Tab, or a second screen). The station plays
whatever the app is playing, and the wheel shows the new song within a second. Shuffle and repeat are the app's.

**Ads:** a free account plays YouTube's audio ads, and they come out of the car radio too. Pear Desktop has an
ad-blocker plugin; YouTube Premium has no ads.

**Volume:** keep the app's own volume slider at 100%. The station plays as loud as the game's own stations; for
louder or quieter, put `volume_db = 4` (or a negative number) in `vi_radio.toml`, from -20 to +10.

**Skipping songs:** on a controller, hold d-pad left (the radio wheel) and press **B** for the next song or **X** to
go back (**Circle** / **Square** on a DualSense), or use your keyboard's media keys. `controller_skip = false` turns
the controller buttons off.

**App settings in `vi_radio.toml`:**

* `launch_player = false` - never open the app for you (default: opened once per game session if it is installed in
  the usual place)
* `player_path = "C:\Users\you\AppData\Local\Programs\youtube-music\YouTube Music.exe"` - the app to open, if it is
  installed somewhere else
* `player_exe = "YouTube Music.exe"` - the app's process name(s), comma-separated, if you use another YouTube Music
  desktop app. The default covers Pear Desktop and YTMDesktop.
* `player_id = "app.ytmd"` - text the app's Windows media session id contains. If the station doesn't find your app,
  `vi_radio.log` has a line `player=no YouTube Music media session (other sessions: [...])` listing the ids it sees;
  put the right one here.

* `station_name = "My Tunes"` - the station's name on the wheel (default `YouTube Music`, up to 32 characters)

**Updates:** from v0.2.0 on, the mod updates itself from this repository's [Releases](../../releases). When the game
starts it checks for a newer release; if there is one, the new `vi_radio.asi` is downloaded, checked against the size
and SHA-256 GitHub reports for it, and loads at the next game start. The previous copy stays as `vi_radio.asi.old`
until the new one has run a minute; if the new one doesn't start properly, the old one comes back by itself. It only
ever downloads this fork's releases, never the Spotify ones. In `vi_radio.toml`:

* `auto_update = on` (the default) updates by itself, `ask` asks in a Yes / No box when the game starts, `off` never checks
* `auto_update_rc = off` (the default) skips test releases (marked pre-release); `on` or `ask` takes them too

**v0.1.0 doesn't update itself**, so if you have it, download v0.2.0 by hand once (Step 3 and Step 4 above); from
then on updates arrive by themselves.

**Other settings** work as in the original: `pause_on_start`, `continuous_playback`, `world_radios`, `album_art`,
`icon_rgba.bin` for your own icon (`python tools/make_icon.py picture.png icon_rgba.bin`).

**Not supported:** YouTube Music in a browser tab, or installed from the browser as an app. Its media controls are the
browser's, and capturing the browser would put every tab's sound on the radio.

**Differences from the Spotify version:** no local-file loudness matching (YouTube Music has no local files), the
wheel shows the artist text the app gives Windows (usually all of a song's artists), and updates come from this
repository instead of the Spotify one.

**Uninstall:** delete `vi_radio.asi`, any `icon_rgba.bin`, and the `vi_radio*` files next to them.

**Something wrong?** Check `vi_radio.log` next to `vi_radio.asi`; it says what the mod did and which app it found.

## Tested Layers

The runtimes (the compatibility layers that run the Xbox game on PC) all run the same game build, and the mod finds the
game by its code, so it should work on any of them. Only a real run shows it does, and so far only larp and VODKA are tested.

This fork:

| Runtime | Runtime version | Mod version | Result | Report |
| --- | --- | --- | --- | --- |
| VODKA | 0.7.7 | v0.1.0 | Works (with Pear Desktop) | Fantastic-Dave (maintainer) |

The original Spotify mod, which this fork shares all its game code with:

| Runtime | Runtime version | Mod version | Result | Report |
| --- | --- | --- | --- | --- |
| larp | 1.3.0 | v0.3.2 | Works (short session) | c4k3ss (maintainer) |
| larp | 1.3.0 | v0.3.1 | Works; can crash the game after a long session (fixed in v0.3.2-rc.1) | c4k3ss (maintainer) |
| VODKA | 0.7.6 | v0.3.3-rc.2 | Works | c4k3ss (maintainer) |
| VODKA + VISE | 0.7.0 + VISE 0.5.0 | v0.3.2-rc.4 | Works | c4k3ss (maintainer) |
| VODKA | 0.6.3 | v0.3.2-rc.2 | Works | c4k3ss (maintainer) |

**Tried it on another runtime, or a newer version of one?** [Send a test report](../../issues/new?template=layer_report.yml)
with your `vi_radio.log`. A working run helps as much as a broken one. The first report for each runtime or runtime
version gets a row here, with your GitHub name and a link to your report.

**Linux** (through Wine or Proton): untested, and unlikely to work, since the mod finds the app through Windows' own
media controls.

## What It Touches

* **The running game's memory**, while it runs: a copy of a station for the wheel, its name and icon, the song text,
  the dance, and the audio of that one station. No game file is changed, and nothing is left behind when the game
  closes.
* **Spotify's volume in the Windows volume mixer**: while the station plays, Spotify's own output is turned down to
  -80 dB, so you only hear it through the game, and it is put back when you tune away or close the game. The old
  volume is kept in `vi_radio_spotify_volume.txt` until then, so after a crash the next start puts it back (or raise
  Spotify in the volume mixer yourself).
* **Spotify's sound**: it records what Spotify plays, using Windows' per-app audio capture (Spotify's own process only,
  never your microphone or any other app), to play it through the station and to follow its beat for the dancing. Some
  antivirus programs, Kaspersky for one, count any audio recording as microphone access, so they may ask whether the
  game's runtime may use the microphone. That's this capture: allow it, or the station can't play
  Spotify.
* **Spotify's playback**: it plays and pauses Spotify through Windows' media controls (the ones your keyboard's media
  keys use), pauses a Spotify that was already playing when the game world loads (unless `pause_on_start = false`), and
  reads the song from them and the artists (and whether it is a local file) from Spotify's window (UI Automation,
  read-only). With `album_art = true` it also reads the song's cover from those media controls. It reads Spotify's
  settings file to see whether its loudness normalization is on. No Spotify account or keys.
* **Your local files**, read-only: it reads Spotify's list of them (`local-files.bnk` in Spotify's folder) and decodes
  each file once, with Windows' own decoders at background priority, to measure its loudness. Nothing is written to
  them.
* **Your controller**, read-only: while the game window is in front it reads the buttons through XInput (Windows'
  controller API) to see d-pad left + X / B. A DualSense is not an XInput device, so when no
  XInput controller is connected it opens the DualSense's HID device (shared, read-only, USB or Bluetooth) and reads
  its input reports for d-pad left + Circle / Square. Nothing is sent to the controller.
* **The YouTube Music app's mute**: muting the app in the volume mixer would silence it in the game too, so it is unmuted while the
  station plays and muted again afterwards. If the app is closed when you tune in, the mod starts it
  (`launch_player = false` turns that off).
* **The internet, for updates only**: once per game start it asks GitHub's API for this repository's latest release
  (and, with `auto_update_rc` on, its list of recent releases) and, if there is a newer one, downloads its
  `vi_radio.asi` (or `vi_radio.dll`) from GitHub. Nothing else is fetched, and nothing is sent but a plain HTTPS
  request (user agent `vi_radio/<version>`). Turned off with `auto_update = off` in `vi_radio.toml`.
* **A message box**, only with `auto_update = ask` (or `auto_update_rc = ask`) and only when an update is out: it
  asks at game start whether to update, and says when the update is in place.
* **Files next to the DLL**: `vi_radio.log` (what it did; look here if something is off), `vi_radio_state.json`,
  `vi_radio_spotify_volume.txt`, `vi_radio_loudness.txt` (local files measured); after an update `vi_radio.asi.old` and `vi_radio_update.txt` for a while.

## How It Works

* **The station** is a copy of one of the game's stations, made at start-up and added to the wheel with its own name
  and icon.
* **The audio:** the game still streams one of its own songs for the copy (the "carrier"). The DLL hooks the game's
  wave player, and each mixer tick (256 samples) it overwrites the carrier's freshly decoded audio with Spotify's,
  captured from the Spotify process. Everything after that is the game's own mixing: car, distance, volume, effects.
* **The loudness:** every song the game plays has a headroom value in its audio header, and the game plays it at
  minus that headroom (its songs are mastered so that this lands on -14 LUFS). The carrier's headroom would apply to
  your music too, so the DLL raises each block by it. Spotify normalizes to -14 LUFS as well, so they match. Local
  files, which Spotify doesn't normalize, are measured from the files themselves (or from the captured audio, if a
  file can't be read) and turned down to -14 LUFS by the DLL.
* **Song text:** the wheel's title and artist text lookups for this station are answered with the current song.
* **The icon:** a texture the DLL makes with the game's own texture function, put in place of an off-wheel station's
  icon; a cover is a new texture over a second picture buffer.
* **The dance:** the dance reads a beat clock from the station's stream; the DLL gives it one, timed from the tempo it
  measures in Spotify's audio.

Code comments mention research scripts (`tools/*.py` other than `make_icon.py`) and dev notes that are not part of
this repository; every address they refer to is in the source.

## Building From Source

Needs Rust (MSVC toolchain) installed through rustup. `asi/rust-toolchain.toml` pins the compiler the releases are
built and tested with (rustc 1.100.1), and rustup uses it in `asi/`. A standalone Rust install ignores that file and
builds with whatever version it is.

```
cd asi
cargo build --release
```

The DLL is `asi/target/release/vi_radio.dll`; rename it to `vi_radio.asi` for an .asi loader. `--features dev` adds
research exports (memory dumps, text logs, watchpoints, a mixer recorder) for poking at the game; the normal build leaves
them out.

### Keeping up with the original

The game side (finding the game's code, the station, the audio) is c4k3ss's, and a new GTA VI build or runtime fix
will land there first. To bring their changes in:

```
git remote add upstream https://github.com/c4k3ss/GTA-VI-Spotify-Radio
git fetch upstream
git merge upstream/main
```

Expect conflicts in `asi/src/link.rs`, `inject.rs`, `beat.rs`, `update.rs` and the README, where this fork swaps
Spotify for the YouTube Music app (all of that goes through `asi/src/player.rs`). Keep their game changes and this
fork's player changes.

## Credits

* **[c4k3ss](https://github.com/c4k3ss)**, author of [GTA VI Spotify Radio](https://github.com/c4k3ss/GTA-VI-Spotify-Radio),
  which this fork is built on: the game patching, the station, the audio injection, loudness matching, song text,
  dancing and controller support are all their work. This fork only changes which app it talks to.
* **[VI-Patch](https://github.com/ZiZc3/VI-Patch)** (PS5): the custom radio's wave player method, found again on the
  Xbox build

## License

[MIT](LICENSE). Original work copyright (c) 2026 c4k3ss. Not affiliated with Rockstar Games, Take-Two Interactive, Google, YouTube or Spotify. Contains no game files or game
code.
