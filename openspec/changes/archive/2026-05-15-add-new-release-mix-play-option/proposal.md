## Why

Tidal's "New Releases" mix is one of the most popular features for music discovery, surfacing fresh albums and tracks from artists the user follows. Currently, Tuidal can list and play user mixes (via `session.mixes()`), but there is no dedicated way to access the curated "New Releases" feed or quickly play new releases without navigating through the Library → Mixes flow manually. A dedicated keybinding would make discovery frictionless.

## What Changes

- Add a new Python bridge command `new_releases` that fetches the user's "New Releases" mix from Tidal
- Add a Rust wrapper method `get_new_releases()` in `tidal.rs`
- Add a new `AppEvent::NewReleasesLoaded` variant for the async result
- Add a keybinding (`n`) in Normal mode (from the Library tab) to trigger loading new releases
- Add a new API endpoint `GET /library/new-releases` for external access via Raycast
- Add i18n strings for all 4 languages (loading status, hints, tab labels)
- Auto-play the first track when new releases load (similar to radio behavior)

## Capabilities

### New Capabilities
- `new-release-mix`: Fetch and play the user's "New Releases" mix from Tidal, with dedicated keybinding, API endpoint, and auto-play behavior

### Modified Capabilities
- `python-bridge-protocol`: Adding the `new_releases` command
- `api-endpoints`: Adding `GET /library/new-releases` endpoint
- `app-events`: Adding `NewReleasesLoaded` event variant

## Impact

- **Files Changed**:
  - `tidal.py` / `src/tidal.py` — new `cmd_new_releases()` function + command dispatch
  - `src/tidal.rs` — new `get_new_releases()` method on `TidalClient`
  - `src/app.rs` — new `AppEvent::NewReleasesLoaded`, new `load_new_releases_bg()` method, event handling
  - `src/main.rs` — keybinding (`n`) in Library tab
  - `src/api.rs` — new `GET /library/new-releases` route
  - `src/i18n.rs` — new strings for all 4 languages
- **APIs**: New HTTP endpoint added; existing endpoints unaffected
- **Dependencies**: None — uses existing `tidalapi` and `session.mixes()` API
- **Cross-process**: New JSON command between Rust ↔ Python bridge; follows existing patterns

## Non-goals

- Custom filtering or sorting of new releases (just fetch the Tidal-curated mix)
- Persistent caching of new releases between sessions
- Adding a dedicated "New Releases" tab to the TUI
- Modifying the Raycast extension UI (API-only support for now)
