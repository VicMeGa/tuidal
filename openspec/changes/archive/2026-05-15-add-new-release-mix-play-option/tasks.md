## 1. i18n layer

- [x] 1.1 Add `status_loading_new_releases` and `hint_new_releases` to `src/i18n.rs` for all 4 languages (ES, EN, DE, RO)

## 2. Python Bridge

- [x] 2.1 Implement `cmd_new_releases()` in `tidal.py` and `src/tidal.py` to fetch mixes, find one containing "new" (case-insensitive), and return its tracks (or fall back to first mix)
- [x] 2.2 Add `new_releases` argument dispatching in `tidal.py` and `src/tidal.py`

## 3. Rust Wrapper

- [x] 3.1 Implement `get_new_releases()` method in `TidalClient` (`src/tidal.rs`) to invoke the `new_releases` command and parse `Vec<Track>`

## 4. App State & Logic

- [x] 4.1 Implement `load_new_releases_bg()` in `src/app.rs` to set `loading = true`, spawn async task using `get_new_releases()`, and send `AppEvent::RadioTracksLoaded` (or `PlaylistTracksLoaded`/error) via the tx channel

## 5. UI & Input

- [x] 5.1 Add keybinding `n` in `src/main.rs` (`handle_normal` under `Tab::Library`) to call `app.load_new_releases_bg()` and play the new releases mix
- [x] 5.2 Update library tab hint bar to show `n` key for new releases

## 6. API

- [x] 6.1 Implement `handle_library_new_releases` in `src/api.rs` calling `s.tidal().get_new_releases()`
- [x] 6.2 Add the `GET /library/new-releases` route to the Axum Router in `src/api.rs`
