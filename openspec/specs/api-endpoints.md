# HTTP API Endpoints

Local REST API running on `127.0.0.1:7837` (Axum). Used by the Raycast extension and external tools.

> **Thread safety**: All mutation commands are sent as `AppEvent::ApiCmd(ApiCommand::*)` through an mpsc channel — handlers never mutate state directly.

> **Request Guard**: All endpoints enforce `403 Forbidden` if `Host` is not `127.0.0.1:7837` or `localhost:7837`, if an `Origin` header is present, or if `Sec-Fetch-Site` is present with any value other than `"none"`.

## Status

### `GET /status`
Returns the full player state snapshot.

**Response** (`ApiStatus`):
```json
{
  "state": "playing" | "paused" | "stopped",
  "title": "Track Title",
  "artist": "Artist Name",
  "album": "Album Title",
  "duration": 240,
  "elapsed": 42,
  "volume": 80,
  "progress": 0.175,
  "bit_depth": 16, // integer or null (null for lossy codecs such as AAC)
  "sample_rate": 44100,
  "codec": "flac",
  "cover_url": "https://...",
  "shuffle": false,
  "repeat": "all" | "one" | "off",
  "authenticated": true,
  "queue": [ /* Track[] */ ],
  "queue_index": 3
}
```

## Playback Controls

All return `204 No Content` on success, `503 Service Unavailable` on channel error.

| Method | Endpoint | ApiCommand | Description |
|--------|----------|------------|-------------|
| POST | `/play-pause` | `PlayPause` | Toggle play/pause |
| POST | `/next` | `Next` | Next track |
| POST | `/previous` | `Prev` | Previous track |
| POST | `/volume-up` | `VolumeUp` | Increase volume |
| POST | `/volume-down` | `VolumeDown` | Decrease volume |
| POST | `/volume?level=<0-100>` | `VolumeSet(u8)` | Set exact volume |
| POST | `/seek-forward` | `SeekForward` | Seek forward |
| POST | `/seek-backward` | `SeekBackward` | Seek backward |
| POST | `/shuffle` | `ToggleShuffle` | Toggle shuffle mode |
| POST | `/repeat` | `CycleRepeat` | Cycle: all → one → off → all |

> **Internal command**: `ApiCommand::Stop` (triggered by OS `MediaControlEvent::Stop` via `souvlaki`) stops playback and disables `auto_advance`; it has no HTTP route.

## Track Playback

### `POST /play-track`
Play a specific track by providing its metadata.

**Body** (`ApiTrack`):
```json
{
  "id": 12345678,
  "title": "Track Title",
  "artist": "Artist Name",
  "album": "Album Title",
  "duration": 240
}
```

### `POST /radio?track_id=<optional_id>`
Start radio mode from a track. Uses current track if `track_id` omitted.

### `POST /just-play?q=<query>`
Search-and-play: searches for the query, plays the first result immediately.
Returns `404` if no results found.

## Queue

### `GET /queue`
```json
{
  "tracks": [ /* Track[] */ ],
  "current_index": 3
}
```

## Search

### `GET /search?q=<query>&limit=<20>`
Returns `Track[]`. Default limit: 20.

## Library

### `GET /library`
Returns playlists and mixes.
```json
{
  "playlists": [ /* Playlist[] */ ],
  "mixes": [ /* Mix[] */ ]
}
```

### `GET /library/favorites`
Returns `Track[]` — user's favorite tracks.

### `GET /library/favorite-albums`
Returns `FavAlbum[]` — user's favorite albums.

### `GET /library/playlist/{uuid}`
Returns `Track[]` — tracks from a specific playlist.

### `GET /library/mix/{id}`
Returns `Track[]` — tracks from a specific mix.

### `GET /library/album/{id}`
Returns `Track[]` — tracks from a specific album.

### `GET /library/new-releases`
Returns `Track[]` — tracks from the user's "New Releases" mix.
