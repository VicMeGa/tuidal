
# Tuidal

A terminal music player for Tidal, built with Rust and ratatui. Streams lossless audio directly in your terminal with album art support via the Kitty graphics protocol.

![tuidal screenshot](./img/2026-03-30-233237_hyprshot.png)
![tuidal screenshot](./img/2026-03-30-233249_hyprshot.png)
![tuidal screenshot](./img/2026-03-30-233255_hyprshot.png)
![tuidal screenshot](./img/2026-03-30-233310_hyprshot.png)

## Features

- 🎵 Stream FLAC lossless and HiRes audio (with automatic quality fallback)
- 🖼️ Album art rendered inline (Kitty terminal)
- 🎤 Synced lyrics (LRC) in the Now tab
- 🔍 Multi-section search — tracks, albums, artists, playlists — with pagination (`m`) and input history (`↑`/`↓`)
- 📋 Queue management (add, remove, next/prev, shuffle, repeat)
- 📚 Library — playlists, mixes, favorite tracks, favorite albums (drill-down views)
- ⚡ Non-blocking UI with async background operations
- 🔑 OAuth Device Flow authentication (no password required)
- 🌐 i18n — ES / EN / DE / RO (`Alt+L`)
- 🔌 REST API on `127.0.0.1:7837` + MPRIS2 desktop integration
- ⚙️ Settings (language, quality, volume) persisted to `~/.config/tuidal/settings.json`

---

## Requirements

### System

- [Rust](https://rustup.rs/) (edition 2024)
- OpenSSL development package (`libssl-dev` on Ubuntu, `openssl-devel` on Fedora) — required to build
- [mpv](https://mpv.io/) — audio playback
- [Python 3.10+](https://www.python.org/) with [tidalapi](https://github.com/EbbLabs/python-tidal)
- [Kitty terminal](https://sw.kovidgoyal.net/kitty/) — for album art (optional)

### Python dependency

```bash
pip install tidalapi
```

---

## Installation

```bash
git clone https://github.com/VicMeGa/tuidal
cd tuidal
cargo build --release
```

Copy `tidal.py` to the same directory as the binary:

```bash
cp tidal.py target/release/
```

Or run directly from the project root with `cargo run`.

---

## NixOS

Enter a development shell with all dependencies:

```bash
nix-shell -p rustup mpv pkg-config openssl
```

For Python with tidalapi, use a virtual environment (see below) or add it to your shell:

```nix
# shell.nix
{ pkgs ? import <nixpkgs> {} }:
pkgs.mkShell {
  buildInputs = with pkgs; [
    rustup
    mpv
    pkg-config
    openssl
    python3
  ];
  PKG_CONFIG_PATH = "${pkgs.openssl.dev}/lib/pkgconfig";
}
```

Then install tidalapi inside the shell:

```bash
pip install tidalapi --break-system-packages
```

Or use a virtual environment (recommended on NixOS):

```bash
python3 -m venv ~/my_python
~/my_python/bin/pip install tidalapi
```

### Python Executable Path (`TUIDAL_PYTHON_PATH`)

By default, tuidal uses `python3` as the executable. You can specify a custom Python interpreter **without modifying the code** by setting the environment variable `TUIDAL_PYTHON_PATH` before running tuidal.

**Example:**

```bash
export TUIDAL_PYTHON_PATH="/home/youruser/my_python/bin/python3"
cargo run # or ./target/release/tuidal
```

If not set, tuidal defaults to running `python3` from your system PATH. This makes tuidal portable across environments, virtualenvs, and OS distributions.

### Audio Output Device (`TUIDAL_AUDIO_DEVICE`)

By default tuidal tells mpv to use `alsa/default`. To send audio to a specific device (e.g. a DAC), set the variable to any mpv device name before running:

```bash
mpv --audio-device=help          # list available device names
export TUIDAL_AUDIO_DEVICE="alsa/CARD_NAME"
cargo run
```

With PipeWire/PulseAudio the system default usually switches to a newly connected DAC automatically, so tuidal follows it without any configuration. The variable is only needed to pin a device explicitly.

Changing quality with `Alt+1`/`Alt+2`/`Alt+3` re-streams the current track at the new quality, resuming from the same position (and keeping pause state).

---

## Tidal Authentication

tuidal uses the **OAuth Device Flow** — no password is stored or required.

### Option A — from inside the TUI

1. Run tuidal and press `L`
2. A URL and code will appear on screen
3. Open the URL in your browser, log in to Tidal, and enter the code
4. The session is saved automatically to `~/.config/tidal-tui/tidalapi_session.json`

### Option B — from the command line (recommended for first login)

```bash
python3 tidal.py auth start
```

Output:
```
{"url": "link.tidal.com/XXXXX", "code": "XXXXX"}
```

Open the URL in your browser, log in to Tidal, and enter the displayed code. The process will block until you authorize, then save the session automatically.

### Check if you are logged in

```bash
python3 tidal.py auth poll
```

If logged in:
```json
{"authenticated": true}
```

If not logged in:
```json
{"authenticated": false, "pending": false}
```

Sessions are reused automatically on subsequent runs. If the session expires, run `auth start` again or press `L` inside the TUI.

---

## Usage

```
cargo run
# or after build:
./target/release/tuidal
```

### Keybindings

| Key | Action |
|-----|--------|
| `/` or `s` | Search (jumps to Search tab automatically) |
| `1` / `2` / `3` / `4` | Jump to Search / Queue / Now / Library tab |
| `?` | Toggle help menu |
| `Ctrl+U` | Clear search results and input |
| `Ctrl+C` | Force quit |
| `m` | Load more results (Search tab) |
| `Enter` | Play selected / drill-down into playlist/mix/album / re-search by artist name |
| `Space` | Pause / Resume |
| `n` / `p` | Next / Previous track |
| `←` / `→` | Seek backward / forward (in Library/Search: focus & drill-down navigation) |
| `+` / `-` | Volume up / down |
| `Tab` | Cycle tabs (Search → Queue → Now → Library) |
| `i` | Open Library (last section) |
| `F` | Open Library → Favorite Tracks |
| `A` | Add all tracks to queue (in drill-down / FavTracks view) — otherwise open Library → Favorite Albums |
| `j` / `k` or `↓` / `↑` | Navigate list / change section (sidebar) |
| `↑` / `↓` (in search input) | Browse search history |
| `h` / `l` or `←` / `→` | Focus sidebar / content (in Library / Search) |
| `Esc` | Close help / back from drill-down view / cancel login |
| `a` | Add track to queue (in drill-down / FavTracks) |
| `d` | Delete track from queue (Queue tab only) |
| `Alt+1` | Quality: HiRes FLAC 24bit |
| `Alt+2` | Quality: FLAC 16bit/44.1kHz |
| `Alt+3` | Quality: AAC 320kbps |
| `L` | Login to Tidal |
| `Alt+L` | Cycle language (ES → EN → DE → RO) |
| `q` | Quit |

---

## Project Structure

```
tuidal/
├── src/
│   ├── main.rs             # Entry point, event loop, keybindings
│   ├── app.rs              # Application state, AppEvent dispatch
│   ├── app/
│   │   ├── events.rs       # Async event handlers (SearchDone, StreamReady, …)
│   │   ├── queue.rs        # Queue and playback actions
│   │   ├── search.rs       # SearchState, search history, dedup
│   │   └── library_logic.rs# Library navigation and section loading
│   ├── library.rs          # LibraryState, sections, drill-down view
│   ├── ui.rs               # Terminal UI rendering (ratatui)
│   ├── tidal.rs            # Rust client — JSON-RPC to tidal.py daemon
│   ├── tasks.rs            # Background tokio tasks (search, stream, …)
│   ├── player.rs           # mpv subprocess wrapper (IPC Unix socket)
│   ├── api.rs              # REST server (Axum, port 7837)
│   ├── mpris.rs            # MPRIS2 D-Bus integration
│   ├── settings.rs         # Settings persistence (~/.config/tuidal/settings.json)
│   └── i18n.rs             # Localization ES/EN/DE/RO
├── tidal.py                # Python bridge to tidalapi (daemon + CLI)
└── Cargo.toml
```

---

## How It Works

tuidal uses a two-process architecture:

```
Rust TUI  ──subprocess──►  tidal.py  ──►  Tidal API
(ratatui)                  (tidalapi)
```

`tidal.py` handles all Tidal API calls and OAuth authentication via [tidalapi](https://github.com/EbbLabs/python-tidal). It communicates with the Rust process via stdin/stdout as JSON. This approach avoids dealing with Tidal's unofficial API credentials directly in Rust, and benefits from tidalapi's maintained session handling.

---

## Cargo.toml dependencies

```toml
[dependencies]
ratatui       = "0.29"
crossterm     = { version = "0.28", features = ["event-stream"] }
tokio         = { version = "1", features = ["full"] }
serde         = { version = "1", features = ["derive", "rc"] }
serde_json    = "1"
anyhow        = "1"
dirs          = "5"
libc          = "0.2"
ratatui-image = { version = "6", default-features = false }
image         = "0.25"
reqwest       = { version = "0.12", features = ["json"] }
open          = "5"
axum          = "0.8"
zbus          = "5"
```

---

## REST API & MPRIS

tuidal exposes a REST API on `127.0.0.1:7837` for external control (Raycast, scripts):

```bash
curl -X POST localhost:7837/play-pause
curl -X POST "localhost:7837/just-play?q=daft punk"
curl localhost:7837/status
```

It also registers on D-Bus as `org.mpris.MediaPlayer2.tuidal` (MPRIS2), so desktop media keys and widgets work out of the box.

---

## Notes

- Audio quality depends on your Tidal subscription. If HiRes is unavailable for a track, tuidal automatically falls back to Lossless, then High. The status bar shows the quality Tidal actually serves.
- HiRes FLAC is delivered as a DASH (MPD) manifest served over a local HTTP endpoint; this requires an mpv/ffmpeg build with the `dash` demuxer (standard on Linux).
- Changing quality (`Alt+1/2/3`) applies immediately: the current track restarts at the new quality, resuming at the same position.
- Album art requires the Kitty terminal. In other terminals, a placeholder is shown.
- This project uses tidalapi, an unofficial Tidal API client. Use it only for personal use and in accordance with Tidal's terms of service.

---
