## MODIFIED Requirements

### Requirement: Python bridge command dispatch
The Python bridge SHALL support the following commands (existing list plus new addition):

- `auth start` / `auth poll` — Authentication
- `search <query> <limit>` — Track search
- `stream <track_id> <quality>` — Stream URL
- `cover <track_id>` — Album cover URL
- `playlists` — User playlists
- `playlist_tracks <uuid>` — Playlist tracks
- `mixes` — User mixes
- `mix_tracks <mix_id>` — Mix tracks
- `fav_tracks` — Favorite tracks
- `fav_albums` — Favorite albums
- `album_tracks <album_id>` — Album tracks
- `radio <track_id>` — Track radio
- **`new_releases`** — New releases mix tracks (NEW)

#### Scenario: new_releases command
- **WHEN** `python3 tidal.py new_releases` is invoked
- **THEN** the bridge SHALL fetch user mixes, find the "New Releases" mix by case-insensitive title match on "new", load its tracks, and output them as a `Track[]` JSON array

**JSON protocol for `new_releases`:**

Invocation: `python3 tidal.py new_releases`

Response (success): `Track[]`
```json
[{"id": 123, "title": "...", "duration": 240, "track_number": 1, "artists": [...], "album": {...}, "audio_quality": "LOSSLESS", "explicit": false}]
```

Response (error):
```json
{"error": "No autenticado"}
```
