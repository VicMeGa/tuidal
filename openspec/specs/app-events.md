# Application Events

All background tasks communicate with the main loop via `AppEvent` sent through an `mpsc::unbounded_channel`.

> **Rule**: Never mutate `App` state from a background task. Always send an `AppEvent` and handle it in `App::handle_event()`.

## Event Variants

### Search

| Event | Payload | State Changes |
|-------|---------|---------------|
| `SearchDone(Ok(tracks))` | `Vec<Track>` | Sets `search_results`, resets `selected` to 0, switches to `Tab::Search`, clears `loading` |
| `SearchDone(Err(e))` | `String` | Sets error `status_msg`, clears `loading` |

### Streaming

| Event | Payload | State Changes |
|-------|---------|---------------|
| `StreamReady` | `{ track, info, queue_index, generation }` | Guards on `generation` match, sets `queue_index`, `current_track_id`, creates `TrackInfo`, calls `player.play(..., generation, tx)`, enables `auto_advance`, triggers `load_cover_bg()` |
| `StreamError(e)` | `String` | Sets error `status_msg`, clears `loading` |

### Player IPC

| Event | Payload | State Changes |
|-------|---------|---------------|
| `PlayerTimePos` | `{ generation, secs }` | Guards on `generation` match; updates `player.elapsed` authoritatively from mpv `time-pos` |
| `PlayerEnded` | `{ generation, reason }` | Guards on `generation`; marks stopped; `Eof` advances once via `play_next_bg()`; `Error` sets error status without advancing |
| `PlayerExited` | `{ generation, success }` | Guards on `generation` and ignores if `PlayerEnded` already handled this generation; marks stopped; advances only for `Ffplay` on `success`, or sets error status on `!success` |

### Authentication

| Event | Payload | State Changes |
|-------|---------|---------------|
| `AuthStarted` | `{ url, code, device_code, auth_task }` | Sets `device_code`, `user_code`, `auth_url`, stores `auth_task` handle, opens browser, clears `loading` |
| `AuthDone` | — | Sets `authenticated = true`, clears auth fields & `auth_task`, clears `loading` |
| `AuthError(e)` | `String` | Clears `auth_task`, sets error `status_msg`, clears `loading` |
| `SessionChecked(ok)` | `bool` | Clears `session_checking` and `loading`, sets `authenticated` and startup status message |

### Cover Art

| Event | Payload | State Changes |
|-------|---------|---------------|
| `CoverReady` | `{ info: CoverInfo, image: DynamicImage }` | Sets `cover_info`, `cover_image`, resets `cover_proto` and `last_img_area` |
| `CoverError` | — | Clears `cover_image` and `cover_proto` |

### Library

| Event | Payload | State Changes |
|-------|---------|---------------|
| `LibraryLoaded` | `{ playlists, mixes }` | Sets `playlists`, `mixes`, switches to `Tab::Library`, clears `loading` |
| `PlaylistTracksLoaded` | `Vec<Track>` | Replaces `queue`, resets `queue_index`, switches to `Tab::Queue`, clears `loading` |
| `RadioTracksLoaded` | `Vec<Track>` | Same as playlist + auto-plays first track |
| `FavTracksLoaded` | `Vec<Track>` | Same as playlist tracks |
| `FavAlbumsLoaded` | `Vec<FavAlbum>` | Sets `fav_albums`, switches to `CollectionView::Albums`, `Tab::Library` |

### External Control

| Event | Payload | State Changes |
|-------|---------|---------------|
| `ApiCmd(cmd)` | `ApiCommand` | Dispatches to matching handler (see API spec) |

### General

| Event | Payload | State Changes |
|-------|---------|---------------|
| `StatusMsg(msg)` | `String` | Sets `status_msg` |

## Post-Event Hook

After every event, `update_media_controls()` is called to sync OS "Now Playing" metadata and playback status.

## Stream Generation Guard

`stream_generation` is a monotonic counter incremented each time `stream_track_bg()` is called. `StreamReady` and `Player*` events carry the generation at spawn time. If the generation doesn't match `self.stream_generation`, the event is silently discarded. Additionally, `playback_ended_gen` prevents `PlayerExited` from double-advancing after `PlayerEnded`. Auto-advance runs exclusively via `PlayerEnded { reason: EndReason::Eof }` (or `PlayerExited { success: true }` for `ffplay`).
