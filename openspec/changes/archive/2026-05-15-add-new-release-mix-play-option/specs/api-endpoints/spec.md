## MODIFIED Requirements

### Requirement: Library endpoints
The API SHALL expose the following library endpoints (existing list plus new addition):

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/library` | Playlists and mixes |
| GET | `/library/favorites` | Favorite tracks |
| GET | `/library/favorite-albums` | Favorite albums |
| GET | `/library/playlist/{uuid}` | Playlist tracks |
| GET | `/library/mix/{id}` | Mix tracks |
| GET | `/library/album/{id}` | Album tracks |
| **GET** | **`/library/new-releases`** | **New releases mix tracks (NEW)** |

#### Scenario: GET /library/new-releases returns tracks
- **WHEN** an HTTP GET request is made to `/library/new-releases`
- **THEN** the API SHALL return a JSON `Track[]` array with status 200

#### Scenario: GET /library/new-releases handles errors
- **WHEN** the Python bridge fails to fetch new releases
- **THEN** the API SHALL return status 500 (Internal Server Error)
