## ADDED Requirements

### Requirement: User can load New Releases mix with a keybinding
The system SHALL allow the user to load the "New Releases" mix by pressing `n` while in Normal mode from the Library tab, or by pressing `N` (`Shift+N`) from any tab in Normal mode. The system SHALL fetch tracks from the user's personalized "New Releases" mix on Tidal and auto-play the first track.

#### Scenario: Successful new releases load
- **WHEN** user presses `n` in Normal mode on the Library tab (or `N` from any tab) while authenticated
- **THEN** the system SHALL fetch the user's "New Releases" mix tracks, replace the queue, switch to the Queue tab, and auto-play the first track

#### Scenario: User is not authenticated
- **WHEN** user presses `n` on the Library tab (or `N` from any tab) while not authenticated
- **THEN** the system SHALL display a localized "log in first" status message and take no further action

#### Scenario: No new releases mix found
- **WHEN** the Python bridge cannot find a mix matching "New Releases" in the user's mixes
- **THEN** the system SHALL fall back to the first available mix, or return an empty track list if no mixes exist

### Requirement: New releases accessible via HTTP API
The system SHALL expose a `GET /library/new-releases` endpoint that returns the tracks from the user's "New Releases" mix as a JSON array.

#### Scenario: API returns new release tracks
- **WHEN** an HTTP GET request is made to `/library/new-releases`
- **THEN** the system SHALL return a JSON array of `Track` objects from the new releases mix with a 200 status code

#### Scenario: API error
- **WHEN** the Python bridge fails to fetch new releases
- **THEN** the system SHALL return a 500 status code

### Requirement: Python bridge supports new_releases command
The system SHALL support a `new_releases` command in the Python bridge that fetches the user's "New Releases" mix tracks and outputs them as a JSON array on stdout.

#### Scenario: Successful fetch
- **WHEN** `python3 tidal.py new_releases` is invoked with a valid session
- **THEN** the system SHALL output a JSON array of Track objects from the "New Releases" mix

#### Scenario: Not authenticated
- **WHEN** `python3 tidal.py new_releases` is invoked without a valid session
- **THEN** the system SHALL output `{"error": "No autenticado"}` to stdout

### Requirement: Localized UI strings for new releases
The system SHALL provide localized strings for the new releases feature in all 4 supported languages (ES, EN, DE, RO).

#### Scenario: Status message during loading
- **WHEN** new releases are being fetched
- **THEN** the system SHALL display a localized "Loading new releases..." status message

#### Scenario: Hint bar shows new releases keybinding
- **WHEN** the user is on the Library tab in Normal mode
- **THEN** the hint bar SHALL include a localized label for the `n` keybinding (e.g., "new releases")
