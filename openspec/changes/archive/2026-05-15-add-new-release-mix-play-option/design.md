## Context

Tuidal currently supports loading user mixes via `session.mixes()` in the Python bridge, which returns all of the user's mixes (including "My Daily Discovery", "New Releases", etc.). The user navigates to Library → selects a mix → loads its tracks. However, there's no shortcut to directly fetch and play the "New Releases" mix — the most commonly desired discovery feature.

The tidalapi library provides `session.mixes()` which returns `MixV2` objects. Each mix has an `id` and `title`. The "New Releases" mix can be identified by filtering for a mix whose title contains "New" and "Release" (locale-dependent) or by using a known mix category. The simplest approach: fetch all mixes, find the one titled like "New Releases", and load its tracks.

## Goals / Non-Goals

**Goals:**
- Provide a one-key shortcut (`n`) to load and auto-play the user's New Releases mix
- Expose the feature via the HTTP API for Raycast integration
- Follow all existing patterns (AppEvent, channel-based async, i18n)

**Non-Goals:**
- Creating a separate "New Releases" tab in the TUI
- Supporting multiple release-type mixes simultaneously
- Caching or offline support for the releases list

## Decisions

### 1. Reuse existing mix infrastructure vs. dedicated command

**Decision**: Create a dedicated `new_releases` Python bridge command rather than reusing `mixes` + `mix_tracks`.

**Rationale**: A single command avoids two round-trips (list mixes → find "New Releases" → fetch tracks). The Python side can do the filtering in one call, returning tracks directly.

**Alternative considered**: Having Rust call `mixes`, filter, then call `mix_tracks`. Rejected because it doubles subprocess spawning overhead and adds complexity to the Rust side.

### 2. Mix identification strategy

**Decision**: Use `session.mixes()` and filter by title substring match (case-insensitive "new" in the title). If no match is found, fall back to the first mix.

**Rationale**: Tidal doesn't expose a stable "New Releases" mix ID. The title is localized but consistently contains "new" across supported languages. This is simple and robust enough for a v1.

**Alternative considered**: Hardcoding a known mix ID. Rejected because mix IDs are user-specific and change.

### 3. Event handling: new variant vs. reuse `RadioTracksLoaded`

**Decision**: Reuse `AppEvent::RadioTracksLoaded` since the behavior is identical (load tracks into queue, auto-play first track).

**Rationale**: `RadioTracksLoaded` already handles exactly what we need: replace queue, reset index, switch to Queue tab, auto-play first track. Adding a new event variant would be pure duplication.

**Alternative considered**: New `NewReleasesLoaded` variant. Rejected as unnecessary — the only difference would be the status message, which can be set before spawning the task.

### 4. Thread safety

**Decision**: Follow the established pattern — `tokio::spawn` for the Python subprocess call, result sent via `AppEvent` over `mpsc::unbounded_channel`, handled in the main loop.

No shared mutable state. The `App::load_new_releases_bg()` method sets `loading = true` and spawns the task, which sends `RadioTracksLoaded` on completion.

## Risks / Trade-offs

- **[Title matching may fail]** → Mitigation: Fall back to the first available mix. Log a warning to stderr if "New Releases" not found.
- **[Tidal locale variation]** → Mitigation: Case-insensitive substring match on "new" is broad enough to catch most locale variants (e.g., "New Releases for You", "Neue Veröffentlichungen").
- **[No new releases available]** → Mitigation: Return an empty track list; the UI will show the standard "no results" state.
