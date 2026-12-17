# Internationalization (i18n) Contract

Tuidal supports 4 languages, cycled at runtime with the `` ` `` (backtick) key.

## Supported Languages

| Variant | Code | Cycle Order |
|---------|------|-------------|
| `Lang::Es` | ES | → EN |
| `Lang::En` | EN | → DE |
| `Lang::De` | DE | → RO |
| `Lang::Ro` | RO | → ES |

The selected language is persisted in `~/.config/tidal-tui/config.json`.

## Adding New Strings

When adding a new user-facing string, you **must**:

1. Add the field to the `Strings` struct (as `&'static str` for static, or as a method on `Lang` for dynamic strings)
2. Provide translations for **all 4 languages** (ES, EN, DE, RO)
3. Never leave a language blank or use English as a placeholder for other languages

### Static Strings

For strings that don't need interpolation, add a field to `Strings`:

```rust
// In the struct
pub my_new_string: &'static str,

// In each static instance (ES, EN, DE, RO)
my_new_string: "Spanish text",  // ES
my_new_string: "English text",  // EN
my_new_string: "German text",   // DE
my_new_string: "Romanian text", // RO
```

### Dynamic Strings

For strings with variables, add a method to `impl Lang`:

```rust
pub fn my_dynamic_string(self, count: usize) -> String {
    match self {
        Lang::Es => format!("{count} elementos"),
        Lang::En => format!("{count} items"),
        Lang::De => format!("{count} Elemente"),
        Lang::Ro => format!("{count} elemente"),
    }
}
```

## Current String Categories

| Category | Count | Examples |
|----------|-------|---------|
| Tabs | 4 | `tab_search`, `tab_queue`, `tab_now`, `tab_library` |
| Search UI | 2 | `search_placeholder`, `search_results_title` |
| Queue/Now Playing | 5 | `queue_title`, `now_playing_empty`, `loading_image` |
| Table columns | 7 | `col_title`, `col_artist`, `col_album`, `col_duration`, `col_name`, `col_info`, `col_type` |
| Player bar | 1 | `player_stopped` |
| Hint bar | 17 | `hint_play`, `hint_pause`, `hint_prev`, `hint_shuffle`, `hint_repeat`, `hint_help`, etc. |
| Help overlay | 1 | `help_title` |
| Library | 6 | `library_title`, `library_hint`, `fav_albums_title`, etc. |
| Login overlay | 5 | `login_title_text`, `login_open_url`, etc. |
| Status messages | 15 | `status_no_results`, `status_auth_done`, `status_login_cancelled`, `status_ffplay_no_ipc`, `status_playback_error`, etc. |
| Dynamic methods | 16 | `results_count()`, `search_error()`, `quality_downgraded()`, `shuffle_status()`, `repeat_status()`, etc. |

## Access Pattern

```rust
// Static strings
let s = app.lang.strings();
let text = s.tab_search;

// Dynamic strings
let msg = app.lang.searching("query");
```
