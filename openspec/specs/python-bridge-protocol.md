# Python Bridge Protocol

The Rust process communicates with the Tidal API through a Python subprocess (`tidal.py`).
Communication is **one-shot per command**: Rust spawns `python3 tidal.py <command> [args...]`, reads JSON from stdout, then the process exits.

> **Rule**: Never print debug/logging output to stdout in `tidal.py`. Use stderr for diagnostics (captured by Rust into the cache log file).

> **Token Persistence**: If `tidalapi` refreshes an expired access token during any command, `tidal.py` automatically saves the updated session back to disk with `0600` permissions.

## Session

- Session file: `~/.config/tidal-tui/tidalapi_session.json`
- Python interpreter: `$TUIDAL_PYTHON_PATH` or `python3` (default)
- Script resolution: binary directory → current directory → fallback `"tidal.py"`

## Commands

### `auth start`

Starts OAuth device authorization flow. The Python process prints the first JSON line immediately, then continues running in the background waiting for user authorization.

**Invocation**: `python3 tidal.py auth start`

**Response**:
```json
{ "url": "link.tidal.com/XXXXX", "code": "ABCDE" }
```
**Error**:
```json
{ "error": "description" }
```

---

### `auth cancel`

Cancels any pending OAuth login flow and removes the temporary `oauth_pending.json` file.

**Invocation**: `python3 tidal.py auth cancel`

**Response**:
```json
{ "cancelled": true }
```

---

### `auth poll`

Checks if the user has completed authorization.

**Invocation**: `python3 tidal.py auth poll`

**Response**:
```json
{ "authenticated": true }
```
or
```json
{ "authenticated": false, "error": "" }
```

---

### `search <query> <limit>`

Searches for tracks.

**Invocation**: `python3 tidal.py search "query string" 20`

**Response**: `Track[]` — JSON array of Track objects.

---

### `stream <track_id> <quality>`

Gets stream URL for a track.

**Invocation**: `python3 tidal.py stream 12345678 LOSSLESS`

Quality values: `HI_RES_LOSSLESS`, `LOSSLESS`, `HIGH`

**Response**:
```json
{
  "url": "https://...",
  "codec": "flac",
  "bit_depth": 16,
  "sample_rate": 44100,
  "mime_type": "audio/flac",
  "quality": "LOSSLESS",
  "cover_url": "https://..."
}
```
(`bit_depth` is `null` for lossy codecs such as `aac`; `quality` reports the quality actually served; `cover_url` is optional.)
**Error**:
```json
{ "error": "description" }
```

---

### `cover <track_id>`

Gets album cover URL for a track.

**Invocation**: `python3 tidal.py cover 12345678`

**Response**:
```json
{ "url": "https://..." }
```

---

### `playlists`

Gets user's playlists.

**Invocation**: `python3 tidal.py playlists`

**Response**: `Playlist[]` — JSON array with camelCase fields:
```json
[{
  "uuid": "...",
  "title": "...",
  "numberOfTracks": 42,
  "duration": 7200,
  "type": "USER",
  "publicPlaylist": true,
  "image": "...",
  "squareImage": "..."
}]
```

---

### `playlist_tracks <uuid>`

Gets tracks from a specific playlist.

**Invocation**: `python3 tidal.py playlist_tracks <uuid>`

**Response**: `Track[]`

---

### `mixes`

Gets user's mixes.

**Invocation**: `python3 tidal.py mixes`

**Response**: `Mix[]` — JSON array with camelCase fields:
```json
[{ "id": "...", "title": "...", "subTitle": "..." }]
```

---

### `mix_tracks <mix_id>`

Gets tracks from a specific mix.

**Invocation**: `python3 tidal.py mix_tracks <mix_id>`

**Response**: `Track[]`

---

### `fav_tracks`

Gets user's favorite tracks.

**Invocation**: `python3 tidal.py fav_tracks`

**Response**: `Track[]`

---

### `fav_albums`

Gets user's favorite albums.

**Invocation**: `python3 tidal.py fav_albums`

**Response**: `FavAlbum[]` — JSON array with camelCase fields:
```json
[{
  "id": 12345,
  "title": "Album Name",
  "numberOfTracks": 12,
  "duration": 3600,
  "artists": [{ "id": 1, "name": "Artist" }],
  "coverUrl": "https://..."
}]
```

---

### `album_tracks <album_id>`

Gets tracks from a specific album.

**Invocation**: `python3 tidal.py album_tracks 12345`

**Response**: `Track[]`

---

### `radio <track_id>`

Gets radio tracks based on a seed track.

**Invocation**: `python3 tidal.py radio 12345678`

**Response**: `Track[]`

---

### `new_releases`

Gets tracks from the user's "New Releases" mix.

**Invocation**: `python3 tidal.py new_releases`

**Response**: `Track[]`

---

## Shared Data Models

### Track
```json
{
  "id": 12345678,
  "title": "Track Title",
  "duration": 240,
  "track_number": 1,
  "artists": [{ "id": 1, "name": "Artist Name" }],
  "album": { "id": 999, "title": "Album Title" },
  "audio_quality": "HI_RES_LOSSLESS",
  "explicit": false
}
```

### Artist
```json
{ "id": 1, "name": "Artist Name" }
```

### Album
```json
{ "id": 999, "title": "Album Title" }
```
