<h1 align="center">GTA VI YouTube Music Radio</h1>

<h4 align="center">Your YouTube Music library and playlists as a real station on GTA VI's radio wheel, played through the game's own audio</h4>

Pick **YouTube Music** on the radio wheel and your own music plays from the car's speakers: your library, liked
songs, playlists and mixes, from the YouTube Music app you're signed in to. Tune away and it pauses; tune back and it
carries on, with the song and artist on the wheel.

Built on [GTA VI Spotify Radio](https://github.com/c4k3ss/GTA-VI-Spotify-Radio) by c4k3ss, which does all the game-side
work (see [Credits](#credits)).

## Features

* **A station on the wheel** - "YouTube Music", with its own icon, next to the game's stations
* **Your account, your playlists** - sign in once in the YouTube Music app; whatever you start there (a playlist, an
  album, your likes, a mix) is what the station plays
* **Through the game's audio** - plays from the car's speakers like any station, with the game's radio volume, and
  as loud as the game's own stations
* **Fades in** - each time you tune in, the music rises gently from silence over two seconds instead of starting at
  full volume
* **Follows the radio** - tune to it and YouTube Music plays, tune away and it pauses (or, with
  `continuous_playback = true`, plays on unheard, like a live station)
* **Starts the app for you** - tune to the station with the app closed and it is opened (once per game session)
* **Song and artist on the wheel**, live, and the **album cover** as the station icon (optional)
* **Dances to the beat** - your character's in-car dance follows the real tempo of the song
* **Skip from the controller** - next / previous song without leaving the game
* **Updates itself** from this repository's releases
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
Settings (station name, fade-in, volume and more) are in `vi_radio.toml`, written next to `vi_radio.asi` the first time
the game runs: see [Settings](#settings).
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

## Settings

The first time the game runs with the mod, it writes a **`vi_radio.toml`** file next to `vi_radio.asi` that lists every
setting with a short explanation, each switched off with a `#` at its default. To change one:

1. Open `vi_radio.toml` in Notepad.
2. Delete the `#` at the start of the setting's line, e.g. `# fade_in_ms = 2000` becomes `fade_in_ms = 2000`.
3. Change the value, save, and restart the game.

The mod never changes a `vi_radio.toml` that's already there (your edits are safe). Delete it and a fresh one is written
at the next game start, for example to see settings added by an update.

### Playing your music

**Picking what plays:** switch playlists in the YouTube Music app at any time (Alt+Tab, or a second screen). The
station plays whatever the app is playing, and the wheel shows the new song within a second. Shuffle and repeat are
the app's own.

**Skipping songs:** on a controller, hold d-pad left (the radio wheel) and press **B** for the next song or **X** to
go back (**Circle** / **Square** on a DualSense), or use your keyboard's media keys. `controller_skip = false` turns
the controller buttons off.

**Volume:** keep the app's own volume slider at 100%. The station plays as loud as the game's own stations; for louder
or quieter, put `volume_db = 4` (or a negative number), from -20 to +10. Much louder than +10 and the loudest songs
would clip.

**Ads:** a free account plays YouTube's audio ads, and they come out of the car radio too. Turn on Pear Desktop's
**Adblocker** plugin, or use YouTube Music Premium.

| Setting | Default | What it does |
| --- | --- | --- |
| `station_name = "My Tunes"` | `YouTube Music` | The station's name on the wheel (up to 32 characters) |
| `album_art = true` | `false` | Shows the playing song's cover as the station's icon (cropped square) |
| `fade_in_ms = 3000` | `2000` | How long the station takes to rise from silence each time you tune in (milliseconds, 0 to 10000; `0` = straight in at full volume) |
| `volume_db = 4` | `0` | The station louder (or, negative, quieter) than the game's stations, -20 to +10 |
| `controller_skip = false` | `true` | Turns off skipping with the controller |
| `pause_on_start = false` | `true` | YouTube Music already playing when the game world loads is paused, so it only plays through the station. `false` leaves it playing on your PC; the station takes it over while you listen and gives it back playing when you tune away |
| `continuous_playback = true` | `false` | Like the game's own stations: once you've tuned in, the music never pauses for you leaving; it plays on unheard, and coming back you hear whatever is playing now. Paused when the game exits |
| `world_radios = true` | `false` | Radios elsewhere tuned to the station (a shop's, another car's) play it too. Off, only your own radio does (the car you're in, or headphones; it keeps playing when you get out, for as long as the game keeps that radio on) |

### The YouTube Music app

| Setting | Default | What it does |
| --- | --- | --- |
| `launch_player = false` | `true` | Never opens the app for you (by default it is opened once per game session when you tune in with it closed, if it is installed in the usual place) |
| `player_path = "D:\Apps\YouTube Music\YouTube Music.exe"` | found by itself | The app to open, if it is installed somewhere unusual |
| `player_exe = "YouTube Music.exe"` | Pear Desktop's and YTMDesktop's | The app's process name(s), comma-separated, for another YouTube Music desktop app |
| `player_id = "app.ytmd"` | Pear Desktop's and YTMDesktop's | Text the app's Windows media session id contains. If the station can't find your app, `vi_radio.log` has a line `player=no YouTube Music media session (other sessions: [...])` listing the ids it sees: put the right one here |

**Not supported:** YouTube Music in a browser tab, or installed from the browser as an app. Its media controls are the
browser's, and capturing the browser would put every tab's sound on the radio.

### Your own icon

The station's music-note icon is built into `vi_radio.asi`. To use your own, make any square picture into
`icon_rgba.bin` with Python and Pillow (`python tools/make_icon.py picture.png icon_rgba.bin`) and put it next to
`vi_radio.asi`. A missing or broken one falls back to the built-in icon.

### Updates

The mod updates itself from this repository's [Releases](../../releases). When the game starts it checks for a newer
release; if there is one, the new `vi_radio.asi` is downloaded, checked against the size and SHA-256 GitHub reports for
it, and loads at the next game start. The previous copy stays as `vi_radio.asi.old` until the new one has run a
minute; if the new one doesn't start properly, the old one comes back by itself and that version is skipped. Your own
`icon_rgba.bin` is never replaced.

| Setting | Default | What it does |
| --- | --- | --- |
| `auto_update = ask` / `off` | `on` | `on` updates by itself, `ask` asks in a Yes / No box when the game starts, `off` never checks |
| `auto_update_rc = on` / `ask` | `off` | Also takes test releases (marked pre-release). Never freer than `auto_update` |

v0.1.0 doesn't update itself: if you have it, download the latest release by hand once (Steps 3 and 4).

### Uninstall

Delete `vi_radio.asi`, any `icon_rgba.bin`, and the `vi_radio*` files next to them.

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

**Linux** (through Wine or Proton): untested, and unlikely to work, since the mod finds the YouTube Music app through
Windows' own media controls and per-app audio capture.

## What It Touches

* **The running game's memory**, while it runs: a copy of a station for the wheel, its name and icon, the song text,
  the dance, and the audio of that one station. No game file is changed, and nothing is left behind when the game
  closes.
* **The YouTube Music app's sound**: it records what the app plays, using Windows' per-app audio capture (the app's
  own processes only, never your microphone or any other app), to play it through the station and to follow its beat
  for the dancing. Some antivirus programs, Kaspersky for one, count any audio recording as microphone access and may
  ask whether the game's runtime may use the microphone. That's this capture: allow it, or the station stays silent.
* **The app's volume in the Windows volume mixer**: while the station plays, the app's own output is turned down to
  -80 dB, so you only hear it through the game, and it is put back when you tune away or close the game. The old
  volume is kept in `vi_radio_player_volume.txt` until then, so after a crash the next start puts it back (or raise
  the app in the volume mixer yourself). It stays lowered while the app is paused between tune-ins, so tuning back in
  never starts it at full volume on your PC; its volume comes back as soon as you play it on the PC yourself, and when
  the game exits. Muting the app in the mixer would silence the station too, so it is unmuted while the station plays
  and muted again afterwards.
* **The app's playback**: it plays, pauses and skips through Windows' media controls (the ones your keyboard's media
  keys use), and reads the song, artists and (with `album_art = true`) the cover from them. It never signs in, never
  sees your Google account, and sends nothing to YouTube.
* **Starting the app**: if you tune in while it is closed, it starts the app once per game session
  (`launch_player = false` turns this off).
* **Your controller**, read-only: while the game window is in front it reads the buttons through XInput (Windows'
  controller API) to see d-pad left + X / B. A DualSense is not an XInput device, so when no XInput controller is
  connected it opens the DualSense's HID device (shared, read-only, USB or Bluetooth) and reads its input reports for
  d-pad left + Circle / Square. Nothing is sent to the controller.
* **The internet, for updates only**: once per game start it asks GitHub's API for this repository's latest release
  (and, with `auto_update_rc` on, its list of recent releases) and, if there is a newer one, downloads its
  `vi_radio.asi` (or `vi_radio.dll`) from GitHub. Nothing else is fetched, and nothing is sent but a plain HTTPS
  request (user agent `vi_radio/<version>`). `auto_update = off` turns it off.
* **A message box**, only with `auto_update = ask` (or `auto_update_rc = ask`) and only when an update is out.
* **Files next to the DLL**: `vi_radio.toml` (your settings; written once if missing, never changed after),
  `vi_radio.log` (what it did; look here if something is off; past 4 MB it starts again
  and the old one is kept as `vi_radio.log.old`), `vi_radio_state.json`,
  `vi_radio_player_volume.txt`; after an update `vi_radio.asi.old` and `vi_radio_update.txt` for a while.

## How It Works

* **The station** is a copy of one of the game's stations, made at start-up and added to the wheel with its own name
  and icon.
* **The audio:** the game still streams one of its own songs for the copy (the "carrier"). The DLL hooks the game's
  wave player, and each mixer tick (256 samples) it overwrites the carrier's freshly decoded audio with the YouTube
  Music app's, captured from the app's processes. Everything after that is the game's own mixing: car, distance,
  volume, effects.
* **The loudness:** every song the game plays has a headroom value in its audio header, and the game plays it at minus
  that headroom (its songs are mastered so that this lands on -14 LUFS). The carrier's headroom would apply to your
  music too, so the DLL raises each block by it. YouTube Music turns loud songs down to about the same level, so they
  match.
* **The app:** found by its process name (for the audio) and its Windows media session (for play / pause / skip and
  the song), both in `asi/src/player.rs`.
* **Song text:** the wheel's title and artist text lookups for this station are answered with the current song.
* **The icon:** a texture the DLL makes with the game's own texture function, put in place of an off-wheel station's
  icon; a cover is a new texture over a second picture buffer.
* **The dance:** the dance reads a beat clock from the station's stream; the DLL gives it one, timed from the tempo it
  measures in the captured audio.

Code comments mention research scripts (`tools/*.py` other than `make_icon.py`) and dev notes from the original project
that are not part of this repository; every address they refer to is in the source. Comments in the game-side code
still say "Spotify" in places: that code is unchanged from the original.

## Building From Source

Needs Rust (MSVC toolchain) installed through rustup. `asi/rust-toolchain.toml` pins the compiler the releases are
built and tested with (rustc 1.100.1), and rustup uses it in `asi/`. A standalone Rust install ignores that file and
builds with whatever version it is.

```
cd asi
cargo build --release
```

Every push to `main` is also built and tested on GitHub (Actions > Build), and publishing a release on the Releases
page (with a new tag matching the version in `asi/Cargo.toml`) builds it and attaches `vi_radio.zip`.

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

Expect conflicts in `asi/src/link.rs`, `inject.rs`, `beat.rs`, `update.rs` and the README, where the original talks
to Spotify and this fork to the YouTube Music app (through `asi/src/player.rs`). Keep their game changes and this
fork's app changes.

## Credits

* **[c4k3ss](https://github.com/c4k3ss)**, author of [GTA VI Spotify Radio](https://github.com/c4k3ss/GTA-VI-Spotify-Radio),
  which this fork is built on: the game patching, the station, the audio injection, loudness matching, song text,
  dancing and controller support are all their work. This fork only changes which app it talks to.
* **[VI-Patch](https://github.com/ZiZc3/VI-Patch)** (PS5): the custom radio's wave player method, found again on the
  Xbox build

## License

[MIT](LICENSE). Original work copyright (c) 2026 c4k3ss. Not affiliated with Rockstar Games, Take-Two Interactive, Google, YouTube or Spotify. Contains no game files or game
code.
