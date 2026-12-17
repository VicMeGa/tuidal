# Tuidal - Project Knowledge Base

This document provides a comprehensive overview of the **Tuidal** project, its architecture, and development guidelines for future contributions.

## 🚀 Project Overview

**Tuidal** is a terminal-based music player for Tidal, featuring lossless audio streaming and a rich TUI (Terminal User Interface). It bridges the gap between high-fidelity streaming and CLI-centric workflows.

### Core Tech Stack
- **Rust (Backend/UI):** Built with `ratatui` for the TUI and `tokio` for asynchronous task management.
- **Python (Tidal Bridge):** Uses `tidalapi` via a bridge script (`tidal.py`) to handle authentication and API calls.
- **Axum (HTTP API):** A built-in local REST server (port `7837`) for external control (e.g., Raycast).
- **MPV:** Used as the underlying audio engine for playback.
- **Souvlaki:** Cross-platform media key support (MPRIS on Linux, Now Playing on macOS).
- **Kitty Graphics Protocol:** Support for high-quality inline album art rendering.

---

## 🏗 Architecture & Data Flow

Tuidal employs a multi-process architecture to ensure a responsive UI while handling network-heavy or blocking operations in the background.

### 1. Process Interaction
```text
[ Raycast / CLI ]  ───HTTP───▶ [ Rust (Axum API) ]
                                      │
                                      ▼
[ Media Keys / OS ] ──souvlaki──▶ [ Rust (Main Loop) ] ◀───Channels──▶ [ Background Tasks ]
                                      │                                     │
                                      ▼                                     ▼
[MPV Subprocess] ◀──Unix Socket── [ player.rs ]                     [ tidal.rs ]
                                                                          │
                                                                          ▼
[ Tidal API ]      ◀────────── [ tidalapi (Python) ] ◀──CLI/JSON── [ tidal.py ]
```

### 2. State Management (`src/app.rs`)
The `App` struct is the central source of truth. It manages:
- **Playback State:** Track info, queue index, volume, and player status.
- **UI State:** Active tab, search input, loading flags, and selected items.
- **Authentication:** OAuth session status and device flow codes.
- **Media:** Album art protocols and stream metadata.

### 3. Asynchronous Events (`AppEvent`)
Background tasks communicate with the main loop using an `mpsc::unbounded_channel`. Events include search results, stream readiness, authentication status, and library updates.

---

## 🌍 Internationalization (i18n)

The project supports multiple languages through `src/i18n.rs`.
- **Supported Languages:** Spanish (ES), English (EN), German (DE), Romanian (RO).
- **Usage:** Strings are accessed via `app.lang.strings()`.
- **Cycle:** Users can switch languages at runtime using the `` ` `` (backtick) key.

---

## 🛠 Development Guidelines

### 1. The Python Bridge (`tidal.py`)
Since Tuidal relies on `python-tidal`, ensure your environment has the library installed. 
- Use `TUIDAL_PYTHON_PATH` to point to a specific virtualenv if needed.
- `tidal.py` communicates exclusively via JSON on stdout. Do not print debugging information to stdout in the Python script.

### 2. Local HTTP API (`src/api.rs`)
The API allows external tools to control the player.
- **Port:** `7837`
- **Commands:** All commands sent to the API are converted into `AppEvent::ApiCmd` and handled by the main app loop to ensure thread-safety.

### 3. Album Art
- Uses `ratatui-image`.
- Optimized for the Kitty graphics protocol.
- Images are fetched in the background and converted to `DynamicImage` before being passed to the UI.

### 4. Media Keys
- Integrated via `souvlaki`.
- Supports Play/Pause, Next, and Previous track controls.
- Automatically updates metadata (Title, Artist, Album) and playback status for the OS "Now Playing" widget.

### 5. Keybindings Logic
- `handle_normal`: Standard navigation and playback controls.
- `handle_search`: Input handling when in search mode.

---

## 📂 Project Structure

- `src/main.rs`: Entry point and the primary `tokio` event loop.
- `src/app.rs`: Core application logic and state.
- `src/ui.rs`: Rendering logic for all TUI components.
- `src/media_controls.rs`: OS media key and "Now Playing" integration.
- `src/tidal.rs`: Rust wrapper for the Python subprocess.
- `src/player.rs`: Subprocess management for `mpv`.
- `src/api.rs`: Axum server implementation.
- `src/i18n.rs`: Translation tables and localized formatting.
- `src/log.rs`: Cache-scoped debug file logger (`tuidal.log`).
- `tidal.py`: Python script interfacing with `tidalapi`.
- `raycast/`: Source code for the Raycast extension.

---

## 📓 Developer Notes
- **Device Flow:** Authentication is non-blocking. The UI polls the Python bridge every 5 seconds while an auth flow is active.
- **Audio Quality:** Mapped to numeric keys `1` (HiRes), `2` (Lossless), `3` (High).
- **Session:** Saved to `~/.config/tidal-tui/tidalapi_session.json`.
