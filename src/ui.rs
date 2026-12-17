use crate::app::{App, CollectionView, InputMode, RepeatMode, Tab};
use crate::player::PlayerState;
use crate::tidal::{Quality, Track};
use ratatui::{
    Frame,
    layout::{
        Constraint::{Fill, Length, Min},
        Layout, Margin, Rect,
    },
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Clear, Paragraph, Row, Table, TableState, Wrap},
};
use ratatui_image::{
    Resize, StatefulImage,
    picker::{Picker, ProtocolType},
};

const BG: Color = Color::Rgb(13, 20, 25);
const PANEL: Color = Color::Rgb(20, 30, 37);
const SELECTED: Color = Color::Rgb(40, 56, 67);
const ACCENT: Color = Color::Rgb(126, 246, 205);
const TEXT: Color = Color::Rgb(238, 243, 244);
const MUTED: Color = Color::Rgb(161, 179, 187);
const DIM: Color = Color::Rgb(71, 90, 99);
const RED: Color = Color::Rgb(255, 131, 135);

pub fn draw(f: &mut Frame, app: &mut App) {
    let area = f.area();
    f.render_widget(Block::default().bg(BG).fg(TEXT), area);
    let content = area.inner(Margin::new(if area.width >= 96 { 2 } else { 1 }, 0));
    // Search can be opened from any tab. Escape returns to the previous view.
    let tab = if app.input_mode == InputMode::Search {
        Tab::Search
    } else {
        app.active_tab.clone()
    };
    let sidebar = tab != Tab::Now
        && app.player.current.is_some()
        && content.width >= 96
        && content.height >= 20;
    let compact_track = !sidebar && tab != Tab::Now && app.player.current.is_some();
    let footer_height = 4 + u16::from(compact_track);
    let [header, body, footer] =
        Layout::vertical([Length(2), Min(1), Length(footer_height)]).areas(content);
    draw_header(f, app, &tab, header);
    let body = body.inner(Margin::new(0, u16::from(body.height >= 18)));
    let list = if sidebar {
        let [list, panel] = Layout::horizontal([Min(0), Length(body.width / 3)]).areas(body);
        f.render_widget(
            Block::default()
                .borders(Borders::LEFT)
                .border_style(Style::new().fg(DIM)),
            panel,
        );
        draw_playing(f, app, panel.inner(Margin::new(2, 0)));
        list.inner(Margin::new(1, 0))
    } else {
        body
    };
    match tab {
        Tab::Search => draw_search_tab(f, app, list),
        Tab::Queue => draw_track_list(f, app, list, &app.queue, app.lang.strings().queue_title),
        Tab::Now => draw_playing(f, app, body),
        Tab::Library => draw_library_tab(f, app, list),
    }
    draw_footer(f, app, &tab, footer, compact_track);
    if app.device_code.is_some() {
        draw_login_overlay(f, app, area);
    } else if app.show_help {
        draw_help_overlay(f, app, area);
    }
}

fn draw_header(f: &mut Frame, app: &App, tab: &Tab, area: Rect) {
    let s = app.lang.strings();
    let tabs = [
        (Tab::Search, s.tab_search),
        (Tab::Queue, s.tab_queue),
        (Tab::Now, s.tab_now),
        (Tab::Library, s.tab_library),
    ];
    let full_width: usize = tabs
        .iter()
        .map(|(_, label)| Span::raw(*label).width() + 3)
        .sum();
    let mut nav = Line::default();
    if area.width >= 28 {
        nav.push_span("◆ tuidal   ".fg(ACCENT).bold());
    }
    let full = nav.width() + full_width <= area.width as usize;
    let count = match tab {
        Tab::Search => app.search_results.len(),
        Tab::Queue => app.queue.len(),
        _ => 0,
    };
    for (id, label) in tabs {
        if id == *tab {
            let label = if count > 0 && area.width >= 90 {
                format!(" {label} ({count}) ")
            } else {
                format!(" {label} ")
            };
            nav.push_span(label.fg(BG).bg(ACCENT).bold());
        } else if full {
            nav.push_span(format!(" {label} ").fg(TEXT));
        } else {
            continue;
        }
        nav.push_span(" ");
    }

    let quality = match &app.player.current {
        Some(track) if track.sample_rate > 0 => {
            format_audio_spec(track.bit_depth, track.sample_rate, &track.codec)
        }
        track => track
            .as_ref()
            .and_then(|t| t.quality.as_deref())
            .and_then(Quality::from_api_str)
            .unwrap_or(app.tidal.quality)
            .label()
            .to_owned(),
    };
    let auth = if app.authenticated {
        "● ".fg(ACCENT)
    } else {
        "○ ".fg(RED)
    };
    let mut info = Line::from(vec![auth, quality.bold()]);
    let available = (area.width as usize).saturating_sub(nav.width());
    if available >= info.width() + 6 {
        info.spans
            .insert(0, format!("{}   ", app.lang.label()).fg(MUTED));
    }
    if available >= info.width() {
        f.render_widget(info.right_aligned(), area);
    }
    f.render_widget(nav, area);
    f.render_widget(
        Block::default()
            .borders(Borders::BOTTOM)
            .border_style(Style::new().fg(DIM)),
        area,
    );
}

fn draw_search_tab(f: &mut Frame, app: &App, area: Rect) {
    let [field, results] = Layout::vertical([Length(2), Min(0)]).areas(area);
    let editing = app.input_mode == InputMode::Search;
    let s = app.lang.strings();
    let split = app
        .search_input
        .char_indices()
        .nth(app.search_cursor)
        .map_or(app.search_input.len(), |(byte, _)| byte);
    let (before, after) = app.search_input.split_at(split);
    let [prefix, input] = Layout::horizontal([Length(3), Min(0)]).areas(field);
    let field_style = Style::new().bg(PANEL);
    f.render_widget(" / ".bg(PANEL).fg(ACCENT).bold(), prefix);
    let mut query = Line::from(before);
    let mut scroll = 0;
    if editing {
        scroll = (query.width() + 1).saturating_sub(input.width as usize);
        query.push_span("▎".fg(ACCENT));
    } else if app.search_input.is_empty() {
        query.push_span(s.search_placeholder.fg(MUTED));
    }
    query.push_span(after);
    f.render_widget(
        Paragraph::new(query)
            .style(field_style)
            .scroll((0, scroll as u16)),
        Rect {
            height: field.height.min(1),
            ..input
        },
    );
    draw_track_list(f, app, results, &app.search_results, s.search_results_title);
}

fn playback_icon(app: &App) -> &'static str {
    match app.player.state {
        PlayerState::Playing => "▶",
        PlayerState::Paused => "Ⅱ",
        PlayerState::Stopped => "■",
    }
}

fn draw_playing(f: &mut Frame, app: &mut App, area: Rect) {
    let s = app.lang.strings();
    let Some(track) = &app.player.current else {
        draw_empty(f, area, s.now_playing_title, s.now_playing_empty);
        return;
    };
    let wide =
        app.active_tab == Tab::Now && app.input_mode == InputMode::Normal && area.width >= 64;
    let (art, details) = if wide {
        let [art, details] = Layout::horizontal([Fill(1), Fill(1)])
            .spacing(3)
            .areas(area);
        (art, details)
    } else {
        let [art, details] = Layout::vertical([Min(0), Length(5)]).areas(area);
        (art, details)
    };
    let width = details.width as usize;
    let title = format!(
        "{} {}",
        playback_icon(app),
        truncate(&track.title, width.saturating_sub(2))
    );
    let lines = vec![
        Line::from(title.fg(ACCENT).bold()),
        Line::from(truncate(&track.artist, width).bold()),
        Line::from(truncate(&track.album, width).fg(MUTED)),
    ];
    let padding = details.height.saturating_sub(3) / 2;
    f.render_widget(
        Paragraph::new(lines),
        details.inner(Margin::new(0, padding)),
    );
    if !art.is_empty() && !app.show_help && app.device_code.is_none() {
        draw_cover(f, app, art);
    }
}

fn draw_cover(f: &mut Frame, app: &mut App, area: Rect) {
    if let Some(image) = &app.cover_image {
        let picker = app.picker.get_or_insert_with(|| {
            // Text-only terminals may not report cell dimensions.
            let mut picker = Picker::from_fontsize((8, 16));
            picker.set_protocol_type(ProtocolType::Halfblocks);
            picker
        });
        let protocol = app
            .cover_proto
            .get_or_insert_with(|| picker.new_resize_protocol(image.clone()));
        let (cw, ch) = picker.font_size();
        // A terminal cell is usually about twice as tall as it is wide.
        let side = (area.width as u32 * cw as u32).min(area.height as u32 * ch as u32);
        let width = (side / u32::from(cw.max(1))) as u16;
        let height = (side / u32::from(ch.max(1))) as u16;
        let cover = Rect::new(
            area.x + (area.width - width) / 2,
            area.y + (area.height - height) / 2,
            width,
            height,
        );
        let widget =
            StatefulImage::new().resize(Resize::Scale(Some(image::imageops::FilterType::Triangle)));
        f.render_stateful_widget(widget, cover, protocol);
    } else {
        let center = area.inner(Margin::new(0, area.height.saturating_sub(3) / 2));
        f.render_widget(Block::default().bg(PANEL), area);
        f.render_widget(
            Paragraph::new("   ▂ ▅ ▃ ▇ ▄ ▂   \n   ▔ ▀ ▔ ▀ ▀ ▔   ")
                .fg(ACCENT)
                .centered(),
            center,
        );
    }
}

fn draw_empty(f: &mut Frame, area: Rect, title: &str, message: &str) {
    let lines = vec![
        Line::from(title.trim().bold()),
        Line::default(),
        Line::from(message.trim().fg(MUTED)),
    ];
    f.render_widget(
        Paragraph::new(lines).centered().wrap(Wrap { trim: true }),
        area.inner(Margin::new(0, area.height.saturating_sub(4) / 2)),
    );
}

fn draw_table<'a>(
    f: &mut Frame,
    area: Rect,
    selected: usize,
    header: Row<'a>,
    rows: impl IntoIterator<Item = Row<'a>>,
    widths: &[ratatui::layout::Constraint],
) {
    // Limit formatting and allocation to the visible window, even for large libraries.
    let gap = u16::from(area.height >= 14);
    let count = area.height.saturating_sub(1 + gap) as usize;
    if count == 0 {
        return;
    }
    let offset = (selected + 1).saturating_sub(count);
    let visible = rows.into_iter().skip(offset).take(count);
    let table = Table::new(visible, widths.iter().copied())
        .column_spacing(2)
        .header(header.fg(MUTED).bold().bottom_margin(gap))
        .highlight_symbol("› ")
        .row_highlight_style(Style::new().bg(SELECTED).bold());
    let mut state = TableState::default().with_selected(Some(selected - offset));
    f.render_stateful_widget(table, area, &mut state);
}

fn draw_track_list(f: &mut Frame, app: &App, area: Rect, tracks: &[Track], title: &str) {
    let s = app.lang.strings();
    if tracks.is_empty() {
        let msg = if app.loading {
            s.loading
        } else if !app.authenticated {
            s.not_authenticated
        } else {
            s.no_results_hint
        };
        draw_empty(f, area, title, msg);
        return;
    }
    let queue = app.active_tab == Tab::Queue && app.input_mode == InputMode::Normal;
    let selected = if queue || app.active_tab == Tab::Search {
        app.selected
    } else {
        0
    };
    let show_album = area.width >= 90;
    let show_artist = area.width >= 36;
    let mut widths = vec![Length(6), Fill(5)];
    let mut header = vec![
        Cell::from(Line::from("#").right_aligned()),
        Cell::from(s.col_title.trim()),
    ];
    if show_artist {
        widths.push(Fill(4));
        header.push(Cell::from(s.col_artist));
    }
    if show_album {
        widths.push(Fill(4));
        header.push(Cell::from(s.col_album));
    }
    widths.push(Length(6));
    header.push(Cell::from(Line::from(s.col_duration).right_aligned()));

    let rows = tracks.iter().enumerate().map(|(i, track)| {
        let current = app.player.state != PlayerState::Stopped
            && app.current_track_id == Some(track.id)
            && (!queue || app.queue_index == Some(i));
        let marker = if current {
            playback_icon(app).fg(ACCENT)
        } else if i == selected && track.audio_quality.is_some() {
            track.quality_icon().fg(MUTED)
        } else {
            Span::raw(" ")
        };
        let index = Line::from(vec![marker, Span::raw(format!(" {:>4}", i + 1))]);
        let mut cells = vec![Cell::from(index), Cell::from(track.title.as_str())];
        if show_artist {
            cells.push(Cell::from(track.artist_names()));
        }
        if show_album {
            cells.push(Cell::from(track.album.title.as_str()));
        }
        cells.push(Cell::from(Line::from(track.duration_str()).right_aligned()));
        let row = Row::new(cells);
        if current { row.fg(ACCENT).bold() } else { row }
    });
    draw_table(f, area, selected, Row::new(header), rows, &widths);
}

fn draw_library_tab(f: &mut Frame, app: &App, area: Rect) {
    let s = app.lang.strings();
    let albums = app.collection_view == CollectionView::Albums;
    if app.current_list_len() == 0 {
        let (title, message) = if albums {
            (
                s.fav_albums_title,
                if app.loading {
                    s.loading
                } else {
                    s.fav_albums_empty
                },
            )
        } else {
            (
                s.library_title,
                if app.loading {
                    s.library_loading
                } else {
                    s.library_hint
                },
            )
        };
        draw_empty(f, area, title, message);
        return;
    }
    let [heading, list] = Layout::vertical([Length(2), Min(0)]).areas(area);
    let title = if albums {
        app.lang.fav_albums_title_with_count(app.fav_albums.len())
    } else {
        app.lang
            .library_title_with_counts(app.playlists.len(), app.mixes.len())
    };
    f.render_widget(title.trim().fg(ACCENT).bold(), heading);
    if albums {
        let rows = app.fav_albums.iter().map(|album| {
            Row::new([
                Cell::from(album.title.as_str()),
                Cell::from(album.artist_names()),
                Cell::from(app.lang.tracks_count(album.number_of_tracks)).fg(MUTED),
            ])
        });
        draw_table(
            f,
            list,
            app.fav_album_selected,
            Row::new([s.col_album, s.col_artist, s.col_tracks]),
            rows,
            &[Fill(5), Fill(4), Length(12)],
        );
    } else {
        let playlists = app.playlists.iter().map(|playlist| {
            Row::new([
                Cell::from(playlist.title.as_str()),
                Cell::from(app.lang.tracks_count(playlist.number_of_tracks)).fg(MUTED),
                Cell::from("Playlist"),
            ])
        });
        let mixes = app.mixes.iter().map(|mix| {
            Row::new([
                Cell::from(mix.title.as_str()),
                Cell::from(mix.sub_title.as_deref().unwrap_or("")).fg(MUTED),
                Cell::from("Mix").fg(ACCENT),
            ])
        });
        draw_table(
            f,
            list,
            app.library_selected,
            Row::new([s.col_name, s.col_info, s.col_type]),
            playlists.chain(mixes),
            &[Fill(5), Fill(4), Length(8)],
        );
    }
}

fn draw_footer(f: &mut Frame, app: &App, tab: &Tab, area: Rect, compact_track: bool) {
    let [metadata, status, progress, rule, hints] = Layout::vertical([
        Length(u16::from(compact_track)),
        Length(1),
        Length(1),
        Length(1),
        Length(1),
    ])
    .areas(area);
    if compact_track && let Some(track) = &app.player.current {
        let line = Line::from(vec![
            format!("{} ", playback_icon(app)).fg(ACCENT),
            track.title.as_str().bold(),
            format!("  —  {}", track.artist).fg(MUTED),
        ]);
        f.render_widget(line, metadata);
    }
    if !app.status_msg.is_empty() {
        let color = if app.status_msg.starts_with('✗') {
            RED
        } else if app.loading {
            ACCENT
        } else {
            MUTED
        };
        f.render_widget(app.status_msg.as_str().fg(color), status);
    }
    if let Some(track) = &app.player.current {
        let elapsed = format!("{}  ", app.player.elapsed_str());
        let duration = format!("  {}:{:02}", track.duration / 60, track.duration % 60);
        let width = (progress.width as usize).saturating_sub(elapsed.len() + duration.len());
        let filled = (app.player.progress() * width as f64).round() as usize;
        f.render_widget(
            Line::from(vec![
                elapsed.bold(),
                "━".repeat(filled).fg(ACCENT),
                "━".repeat(width - filled).fg(DIM),
                duration.bold(),
            ]),
            progress,
        );
    } else {
        f.render_widget(app.lang.strings().player_stopped.fg(MUTED), progress);
    }
    f.render_widget(
        Block::default()
            .borders(Borders::TOP)
            .border_style(Style::new().fg(DIM)),
        rule,
    );
    draw_hints(f, app, tab, hints);
}

fn draw_hints(f: &mut Frame, app: &App, tab: &Tab, area: Rect) {
    let s = app.lang.strings();
    let mut controls = Line::default();
    if area.width >= 48 {
        let shuffle = if app.shuffle { ACCENT } else { MUTED };
        controls.push_span("⇄  ".fg(shuffle));
        controls.push_span(match app.repeat {
            RepeatMode::All => "↻  ".fg(ACCENT),
            RepeatMode::One => "↻1  ".fg(ACCENT),
            RepeatMode::Off => "↻  ".fg(MUTED),
        });
    }
    controls.push_span("Vol ".fg(ACCENT));
    controls.push_span(format!("{}%", app.player.volume).bold());
    let available = (area.width as usize).saturating_sub(controls.width() + 2);
    f.render_widget(controls.right_aligned(), area);

    let mut hints = Line::default();
    let editing = app.input_mode == InputMode::Search;
    let pause = if app.player.state == PlayerState::Paused {
        s.hint_play
    } else {
        s.hint_pause
    };
    let actions: &[(&str, &str)] = if editing {
        &[("Enter", s.tab_search), ("Esc", s.hint_cancel)]
    } else {
        match tab {
            Tab::Library => &[
                ("i", s.hint_library),
                ("F", s.hint_fav_tracks),
                ("A", s.hint_fav_albums),
                ("n", s.hint_new_releases),
                ("Tab", s.hint_view),
            ],
            Tab::Now => &[
                ("Space", pause),
                ("n/p", s.hint_next_prev),
                ("←/→", s.hint_seek),
                ("Tab", s.hint_view),
            ],
            Tab::Search | Tab::Queue => &[
                ("Enter", s.hint_play),
                ("Space", pause),
                ("n/p", s.hint_next_prev),
                ("/", s.tab_search),
                ("Tab", s.hint_view),
            ],
        }
    };
    let help = Line::from(vec!["? ".fg(ACCENT).bold(), s.hint_help.fg(TEXT)]);
    let limit = if editing {
        available
    } else {
        available.saturating_sub(help.width())
    };
    for (key, desc) in actions {
        let key = format!("{key} ").fg(ACCENT).bold();
        let label = format!("{desc}   ").fg(TEXT);
        if hints.width() + key.width() + label.width() <= limit {
            hints.push_span(key);
            hints.push_span(label);
        }
    }
    if !editing && help.width() <= available {
        hints.spans.extend(help.spans);
    }
    f.render_widget(hints, area);
}

fn draw_login_overlay(f: &mut Frame, app: &App, area: Rect) {
    let popup = centered_rect(64, 12, area);
    f.render_widget(Clear, popup);

    let user_code = app.user_code.as_deref().unwrap_or("...");
    let auth_url = app.auth_url.as_deref().unwrap_or("...");
    let s = app.lang.strings();

    f.render_widget(
        Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                s.login_title_text,
                Style::default().fg(TEXT).add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from(Span::styled(s.login_open_url, Style::default().fg(MUTED))),
            Line::from(Span::styled(
                format!("     {auth_url}"),
                Style::default().fg(ACCENT),
            )),
            Line::from(""),
            Line::from(vec![
                Span::styled(s.login_code_prefix, Style::default().fg(MUTED)),
                Span::styled(
                    user_code,
                    Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(""),
            Line::from(Span::styled(s.login_waiting, Style::default().fg(MUTED))),
        ])
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(ACCENT))
                .title(Span::styled(
                    s.login_overlay_title,
                    Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
                ))
                .style(Style::default().bg(PANEL)),
        )
        .wrap(Wrap { trim: false }),
        popup,
    );
}

fn help_row<'a>(k1: &'a str, d1: &'a str, k2: &'a str, d2: &'a str) -> Line<'a> {
    Line::from(vec![
        Span::styled(
            format!("  {k1:<8}"),
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        ),
        Span::styled(format!("{d1:<18}"), Style::default().fg(TEXT)),
        Span::styled(
            format!("{k2:<8}"),
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        ),
        Span::styled(d2, Style::default().fg(TEXT)),
    ])
}

fn draw_help_overlay(f: &mut Frame, app: &App, area: Rect) {
    let popup = centered_rect(62, 14, area);
    f.render_widget(Clear, popup);
    let s = app.lang.strings();

    f.render_widget(
        Paragraph::new(vec![
            Line::from(""),
            help_row("/ , s", s.tab_search, "i", s.hint_library),
            help_row("Enter", s.hint_play, "F", s.hint_fav_tracks),
            help_row("Space", s.hint_pause, "A", s.hint_fav_albums),
            help_row("n / >", s.hint_next_prev, "N", s.hint_new_releases),
            help_row("p", s.hint_prev, "r", s.hint_radio),
            help_row("← / →", s.hint_seek, "z", s.hint_shuffle),
            help_row("+ / -", s.hint_volume, "c", s.hint_repeat),
            help_row("Tab", s.hint_view, "`", s.hint_lang),
            help_row("1/2/3", s.hint_quality, "L", "Login"),
            help_row("?", s.hint_help, "q", s.hint_quit),
            Line::from(""),
        ])
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(ACCENT))
                .title(Span::styled(
                    format!(" {} ", s.help_title),
                    Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
                ))
                .style(Style::default().bg(PANEL)),
        )
        .wrap(Wrap { trim: false }),
        popup,
    );
}

pub fn format_audio_spec(bit_depth: Option<u32>, sample_rate: u32, codec: &str) -> String {
    let khz = if sample_rate.is_multiple_of(1000) {
        format!("{}kHz", sample_rate / 1000)
    } else {
        format!("{:.1}kHz", sample_rate as f64 / 1000.0)
    };
    let codec_up = codec.to_uppercase();
    match bit_depth {
        Some(bits) => format!("{bits}bit/{khz} {codec_up}"),
        None => format!("{khz} {codec_up}"),
    }
}

fn truncate(s: &str, max: usize) -> String {
    if max == 0 {
        return String::new();
    }
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max {
        s.to_string()
    } else {
        format!("{}…", chars[..max - 1].iter().collect::<String>())
    }
}

fn centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    area.inner(Margin::new(
        area.width.saturating_sub(width) / 2,
        area.height.saturating_sub(height) / 2,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;
    use crate::player::TrackInfo;
    use crate::tidal::{Album, Artist};
    use ratatui::{Terminal, backend::TestBackend};

    fn render(app: &mut App, width: u16, height: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| draw(frame, app)).unwrap();
        let buffer = terminal.backend().buffer();
        buffer
            .content
            .chunks(width as usize)
            .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn queue_separates_selection_from_playback_and_collapses_cover_on_resize() {
        let mut app = App::new();
        app.lang = Lang::En;
        app.authenticated = true;
        app.active_tab = Tab::Queue;
        let track = Track {
            id: 1,
            title: "Low Sun".into(),
            duration: 248,
            track_number: None,
            artists: vec![Artist {
                id: 1,
                name: "Mira Vale".into(),
            }],
            album: Album {
                id: 1,
                title: "Afterlight".into(),
                cover_url: None,
            },
            audio_quality: None,
            explicit: None,
        };
        app.queue = vec![
            track.clone(),
            Track {
                title: "Drift".into(),
                id: 2,
                ..track.clone()
            },
        ];
        app.selected = 1;
        app.queue_index = Some(0);
        app.current_track_id = Some(track.id);
        app.player.state = PlayerState::Playing;
        app.player.current = Some(TrackInfo {
            artist: track.artist_names(),
            title: track.title,
            album: track.album.title,
            duration: track.duration,
            bit_depth: Some(24),
            sample_rate: 96000,
            codec: "flac".into(),
            quality: None,
        });
        app.cover_image = Some(image::DynamicImage::new_rgb8(64, 64));
        let wide = render(&mut app, 120, 26);
        assert!(
            wide.lines()
                .any(|row| row.trim_start().starts_with("▶") && row.contains("Low Sun"))
        );
        assert!(
            wide.lines()
                .any(|row| row.contains("›") && row.contains("Drift"))
        );
        assert!(wide.contains("│") && wide.contains("Afterlight"));
        assert!(app.cover_proto.is_some());
        assert_eq!(
            app.picker.unwrap().protocol_type(),
            ProtocolType::Halfblocks
        );
        let narrow = render(&mut app, 60, 16);
        assert!(!narrow.contains("│"));
        assert!(narrow.contains("▶ Low Sun  —  Mira Vale"));
        assert!(narrow.contains("Drift"));
        app.active_tab = Tab::Now;
        let now = render(&mut app, 100, 24);
        assert_eq!(now.matches("4:08").count(), 1);
    }

    #[test]
    fn search_from_other_tabs_keeps_cursor_visible() {
        let mut app = App::new();
        app.active_tab = Tab::Library;
        app.input_mode = InputMode::Search;
        app.search_input = "星".repeat(60);
        app.search_end();
        for lang in [Lang::En, Lang::Ro, Lang::Es, Lang::De] {
            app.lang = lang;
            let screen = render(&mut app, 48, 14);
            assert!(screen.contains("▎"));
            assert!(screen.contains(lang.strings().tab_search));
        }
    }

    #[test]
    fn truncate_handles_multibyte_and_boundaries() {
        assert_eq!(truncate("Árbol", 0), "");
        assert_eq!(truncate("Árbol", 1), "…");
        assert_eq!(truncate("Árbol", 5), "Árbol");
        assert_eq!(truncate("Română 🎵", 5), "Româ…");
        assert_eq!(truncate("🎵🎶🎸", 2), "🎵…");
    }

    #[test]
    fn format_audio_spec_handles_optional_bit_depth_and_fractional_khz() {
        assert_eq!(
            format_audio_spec(Some(24), 96000, "flac"),
            "24bit/96kHz FLAC"
        );
        assert_eq!(
            format_audio_spec(Some(16), 44100, "flac"),
            "16bit/44.1kHz FLAC"
        );
        assert_eq!(format_audio_spec(None, 44100, "aac"), "44.1kHz AAC");
    }
}
