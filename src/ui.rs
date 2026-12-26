use std::io::{self, BufWriter, Write};

use crossterm::cursor::{Hide, MoveTo, SetCursorStyle, Show};
use crossterm::queue;
use crossterm::style::{
    Attribute, ResetColor, SetAttribute, SetBackgroundColor, SetForegroundColor,
};
use unicode_width::UnicodeWidthChar;

use crate::editor::Editor;
use crate::mode::{Mode, Position, SearchDirection, VisualKind};

pub fn render(ed: &Editor, out: &mut BufWriter<io::Stdout>) -> io::Result<()> {
    let total_cols = ed.viewport_cols;
    let text_rows = ed.viewport_rows;
    let gutter_w = ed.gutter_width();
    let text_cols = ed.text_area_cols();

    queue!(out, Hide)?;

    // 1. Render either the ASCII FoxVim welcome screen or the text buffer
    if ed.show_welcome {
        render_welcome_screen(ed, out, text_rows, total_cols)?;
    } else {
        render_text_viewport(ed, out, text_rows, total_cols, gutter_w, text_cols)?;
    }

    // 2. Render status bar (row = text_rows)
    render_status_bar(ed, out, text_rows as u16, total_cols)?;

    // 3. Render command / message line (row = text_rows + 1)
    render_command_line(ed, out, (text_rows + 1) as u16, total_cols)?;

    // 4. Position cursor and set cursor shape (keep hidden on welcome screen in Normal mode)
    let show_cursor = !ed.show_welcome || matches!(ed.mode, Mode::Command { .. } | Mode::Search { .. });
    let (cursor_x, cursor_y, cursor_style) = match &ed.mode {
        Mode::Command { input } => {
            let x = (1 + input.chars().map(|c| c.width().unwrap_or(1)).sum::<usize>())
                .min(total_cols.saturating_sub(1));
            (x, text_rows + 1, SetCursorStyle::SteadyBar)
        }
        Mode::Search { input, .. } => {
            let x = (1 + input.chars().map(|c| c.width().unwrap_or(1)).sum::<usize>())
                .min(total_cols.saturating_sub(1));
            (x, text_rows + 1, SetCursorStyle::SteadyBar)
        }
        Mode::Insert => {
            let vcol = ed.visual_col_of(ed.cursor.row, ed.cursor.col);
            let x = gutter_w + vcol.saturating_sub(ed.scroll_col);
            let y = ed.cursor.row.saturating_sub(ed.scroll_row);
            (x, y, SetCursorStyle::SteadyBar)
        }
        Mode::Normal {
            operator: Some(_), ..
        }
        | Mode::Normal {
            pending: Some(_), ..
        } => {
            let vcol = ed.visual_col_of(ed.cursor.row, ed.cursor.col);
            let x = gutter_w + vcol.saturating_sub(ed.scroll_col);
            let y = ed.cursor.row.saturating_sub(ed.scroll_row);
            (x, y, SetCursorStyle::SteadyUnderScore)
        }
        _ => {
            let vcol = ed.visual_col_of(ed.cursor.row, ed.cursor.col);
            let x = gutter_w + vcol.saturating_sub(ed.scroll_col);
            let y = ed.cursor.row.saturating_sub(ed.scroll_row);
            (x, y, SetCursorStyle::SteadyBlock)
        }
    };

    if show_cursor {
        queue!(
            out,
            cursor_style,
            MoveTo(cursor_x as u16, cursor_y as u16),
            Show
        )?;
    }
    out.flush()
}

fn render_welcome_screen(
    ed: &Editor,
    out: &mut BufWriter<io::Stdout>,
    text_rows: usize,
    total_cols: usize,
) -> io::Result<()> {
    let theme = &ed.config.theme;

    const FOX_ART: &[&str] = &[
        "⠀⠀⠀⠀⠀⠀⠀⠀⣠⣄⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣤⡀⠀⠀⠀⠀⠀⠀⠀⠀",
        "⠀⠀⠀⠀⠀⠀⠀⣾⣿⣿⣿⣦⠀⠀⠀⠀⠀⠀⠀⠀⠀⣴⣿⣿⣿⣦⡀⠀⠀⠀⠀⠀⠀",
        "⠀⠀⠀⠀⠀⠀⣾⡿⠛⣿⣿⣿⣧⠀⠀⠀⠀⠀⠀⠀⣸⣿⣿⣿⠃⢻⣧⡀⠀⠀⠀⠀⠀",
        "⠀⠀⠀⠀⠀⣿⡟⠀⠀⠀⣿⣿⣿⣇⠀⠀⠀⠀⠀⢰⣿⣿⣿⠃⠀⠀⢹⣿⡄⠀⠀⠀⠀",
        "⠀⠀⠀⠀⣿⡿⠀⠀⠀⠀⣿⣿⣿⣿⡆⠀⠀⠀⢠⣿⣿⣿⣿⠀⠀⠀⠀⢻⣿⡀⠀⠀⠀",
        "⠀⠀⠀⣼⣿⠀⠀⠀⠀⠀⢸⣿⢿⣿⣷⠀⠀⠀⣼⣿⣿⣿⡇⠀⠀⠀⠀⠀⣿⣧⠀⠀⠀",
        "⠀⠀⠀⣿⡿⠀⠀⠀⠀⠀⢾⣿⣿⢿⣿⣷⣶⣶⣿⡿⢿⣯⡇⠀⠀⠀⠀⠀⣿⣿⡀⠀⠀",
        "⠀⠀⢘⣿⡇⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢸⣿⡇⠀⠀",
        "⠀⠀⢸⣿⡇⠀⣴⡶⠂⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢾⣶⣄⢸⣿⡇⠀⠀",
        "⠀⠀⠀⣿⣴⣿⠏⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢻⣿⣮⣧⠀⠀⠀",
        "⠀⠀⣀⣽⣿⡏⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢿⣿⣥⣀⠀⠀",
        "⠀⢘⣿⣿⠉⠀⠀⠀⠀⠀⢀⣀⡀⠀⠀⠀⠀⠀⠀⠀⢀⣀⡀⠀⠀⠀⠀⠈⠙⣿⣿⠃⠀",
        "⢠⣿⡟⠀⠀⠀⠀⠀⠀⠀⢿⣿⡿⠀⠀⠀⣤⠀⠀⠀⢿⣿⡿⠀⠀⠀⠀⠀⠀⠉⢻⣿⡆",
        "⠀⠻⢿⢶⣄⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣠⣶⠾⠟⠀",
        "⠀⠀⠀⠈⠹⣿⣧⣄⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣴⡿⠋⠁⠀⠀⠀",
        "⠀⠀⠀⠀⠀⠈⠛⠻⠿⣿⣿⣶⣶⣴⣤⣤⣤⣤⣤⣴⣤⣶⣶⡿⠿⠟⠋⠀⠀⠀⠀⠀⠀",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠉⠉⠉⠉⠉⠉⠉⠉⠉⠉⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀",
    ];

    const TITLE_ART: &[&str] = &[
        r" ____              __   __ _            ",
        r"|  __| ___  __  __ \ \ / /(_) _ __ ___  ",
        r"|  _| / _ \ \ \/ /  \ V / | || '_ ` _ \ ",
        r"|_|   \___/ /_/\_\   \_/  |_||_| |_| |_|",
    ];

    const SHORTCUTS: &[(&str, &str)] = &[
        ("i          ", "Start editing (Insert)"),
        ("ca         ", "Choose All (whole file)"),
        (":e <file>  ", "Open or create a file"),
        (":theme next", "Cycle colorschemes"),
        (":theme list", "List all themes"),
        (":help      ", "Quick reference"),
        (":q         ", "Quit FoxVim"),
    ];

    // Fill entire viewport with theme background first
    for r in 0..text_rows {
        queue!(
            out,
            MoveTo(0, r as u16),
            SetBackgroundColor(theme.bg),
            crossterm::style::Print(" ".repeat(total_cols)),
        )?;
    }

    let fox_w: usize = FOX_ART
        .iter()
        .map(|l| l.chars().map(|c| c.width().unwrap_or(1)).sum::<usize>())
        .max()
        .unwrap_or(33);
    let fox_h = FOX_ART.len();

    let version_line = format!("v{}  •  {}", env!("CARGO_PKG_VERSION"), theme.name);
    let tagline = "Modern modal editor in Rust";
    let title_w: usize = TITLE_ART
        .iter()
        .map(|l| l.chars().map(|c| c.width().unwrap_or(1)).sum::<usize>())
        .max()
        .unwrap_or(40);
    let right_w: usize = SHORTCUTS
        .iter()
        .map(|(k, d)| k.len() + 2 + d.len())
        .chain([version_line.chars().count(), tagline.len(), title_w])
        .max()
        .unwrap_or(40);
    let gap = 4usize;

    if total_cols >= fox_w + gap + right_w + 2 {
        // Side-by-side layout: Braille Fox on the left, FoxVim title + shortcuts on the right
        let total_w = fox_w + gap + right_w;
        let start_x = total_cols.saturating_sub(total_w) / 2;
        let fox_y = text_rows.saturating_sub(fox_h) / 2;

        for (i, line) in FOX_ART.iter().enumerate() {
            let y = fox_y + i;
            if y >= text_rows {
                break;
            }
            queue!(
                out,
                MoveTo(start_x as u16, y as u16),
                SetBackgroundColor(theme.bg),
                SetForegroundColor(theme.mode_normal),
                SetAttribute(Attribute::Bold),
                crossterm::style::Print(*line),
                SetAttribute(Attribute::Reset),
            )?;
        }

        let right_x = start_x + fox_w + gap;
        // Right panel height: 3 (title) + 1 + 2 (version+tagline) + 1 + 7 (shortcuts) = 14
        let right_h = TITLE_ART.len() + 1 + 2 + 1 + SHORTCUTS.len();
        let mut ry = text_rows.saturating_sub(right_h) / 2;

        for line in TITLE_ART {
            if ry < text_rows {
                queue!(
                    out,
                    MoveTo(right_x as u16, ry as u16),
                    SetBackgroundColor(theme.bg),
                    SetForegroundColor(theme.cmd_accent_fg),
                    SetAttribute(Attribute::Bold),
                    crossterm::style::Print(*line),
                    SetAttribute(Attribute::Reset),
                )?;
            }
            ry += 1;
        }
        ry += 1;

        if ry < text_rows {
            queue!(
                out,
                MoveTo(right_x as u16, ry as u16),
                SetBackgroundColor(theme.bg),
                SetForegroundColor(theme.fg),
                SetAttribute(Attribute::Bold),
                crossterm::style::Print(&version_line),
                SetAttribute(Attribute::Reset),
            )?;
        }
        ry += 1;

        if ry < text_rows {
            queue!(
                out,
                MoveTo(right_x as u16, ry as u16),
                SetBackgroundColor(theme.bg),
                SetForegroundColor(theme.cmd_info_fg),
                crossterm::style::Print(tagline),
            )?;
        }
        ry += 2;

        for (key_hint, desc) in SHORTCUTS {
            if ry >= text_rows {
                break;
            }
            queue!(
                out,
                MoveTo(right_x as u16, ry as u16),
                SetBackgroundColor(theme.bg),
                SetForegroundColor(theme.gutter_current_fg),
                SetAttribute(Attribute::Bold),
                crossterm::style::Print(*key_hint),
                SetAttribute(Attribute::Reset),
                SetBackgroundColor(theme.bg),
                SetForegroundColor(theme.fg),
                crossterm::style::Print("  "),
                crossterm::style::Print(*desc),
            )?;
            ry += 1;
        }
    } else {
        // Stacked vertical fallback for narrow terminals
        let content_h = fox_h + 1 + TITLE_ART.len() + 1 + 1 + 1 + SHORTCUTS.len();
        let mut y = text_rows.saturating_sub(content_h) / 2;

        let draw_centered = |out: &mut BufWriter<io::Stdout>,
                             row: usize,
                             text: &str,
                             fg: crossterm::style::Color,
                             bold: bool|
         -> io::Result<()> {
            if row >= text_rows {
                return Ok(());
            }
            let w: usize = text.chars().map(|c| c.width().unwrap_or(1)).sum();
            let x = total_cols.saturating_sub(w) / 2;
            let clipped: String = text.chars().take(total_cols).collect();
            queue!(
                out,
                MoveTo(x as u16, row as u16),
                SetBackgroundColor(theme.bg),
                SetForegroundColor(fg)
            )?;
            if bold {
                queue!(out, SetAttribute(Attribute::Bold))?;
            }
            queue!(out, crossterm::style::Print(clipped))?;
            if bold {
                queue!(out, SetAttribute(Attribute::Reset))?;
            }
            Ok(())
        };

        for line in FOX_ART {
            draw_centered(out, y, line, theme.mode_normal, true)?;
            y += 1;
        }
        y += 1;

        for line in TITLE_ART {
            draw_centered(out, y, line, theme.cmd_accent_fg, true)?;
            y += 1;
        }
        y += 1;

        draw_centered(out, y, &version_line, theme.cmd_info_fg, false)?;
        y += 2;

        let block_w = SHORTCUTS
            .iter()
            .map(|(k, d)| k.len() + 2 + d.len())
            .max()
            .unwrap_or(36);
        let block_x = total_cols.saturating_sub(block_w) / 2;

        for (key_hint, desc) in SHORTCUTS {
            if y >= text_rows {
                break;
            }
            let max_len = total_cols.saturating_sub(block_x);
            if max_len == 0 {
                break;
            }
            queue!(
                out,
                MoveTo(block_x as u16, y as u16),
                SetBackgroundColor(theme.bg),
                SetForegroundColor(theme.gutter_current_fg),
                SetAttribute(Attribute::Bold),
                crossterm::style::Print(*key_hint),
                SetAttribute(Attribute::Reset),
                SetBackgroundColor(theme.bg),
                SetForegroundColor(theme.fg),
                crossterm::style::Print("  "),
                crossterm::style::Print(
                    desc.chars()
                        .take(max_len.saturating_sub(key_hint.len() + 2))
                        .collect::<String>()
                ),
            )?;
            y += 1;
        }
    }

    queue!(out, ResetColor)
}

fn render_text_viewport(
    ed: &Editor,
    out: &mut BufWriter<io::Stdout>,
    text_rows: usize,
    total_cols: usize,
    gutter_w: usize,
    text_cols: usize,
) -> io::Result<()> {
    let theme = &ed.config.theme;
    let line_count = ed.buffer.line_count();
    let visual = ed.visual_selection_bounds();
    let search_query = if ed.highlight_search {
        ed.last_search.as_ref().map(|(q, _)| q.as_str())
    } else {
        None
    };

    // Render text viewport rows with full theme background fill
    for screen_row in 0..text_rows {
        queue!(out, MoveTo(0, screen_row as u16))?;
        let doc_row = ed.scroll_row + screen_row;

        if doc_row >= line_count {
            let fill = total_cols.saturating_sub(1);
            queue!(
                out,
                SetBackgroundColor(theme.bg),
                SetForegroundColor(theme.tilde_fg),
                crossterm::style::Print("~"),
                crossterm::style::Print(" ".repeat(fill)),
                ResetColor
            )?;
            continue;
        }

        // Line number gutter
        if gutter_w > 0 {
            let num_width = gutter_w - 2;
            let is_current = doc_row == ed.cursor.row;
            let num = if ed.config.relative_number && !is_current {
                doc_row.abs_diff(ed.cursor.row)
            } else {
                doc_row + 1
            };

            let fg = if is_current {
                theme.gutter_current_fg
            } else {
                theme.gutter_fg
            };
            queue!(
                out,
                SetBackgroundColor(theme.gutter_bg),
                SetForegroundColor(fg),
                crossterm::style::Print(format!(" {:>width$} ", num, width = num_width)),
            )?;
        }

        // Compute search matches on this row if search highlighting is active
        let search_matches = match search_query {
            Some(q) => ed
                .buffer
                .find_matches_in_line(doc_row, q, ed.config.ignore_case),
            None => Vec::new(),
        };

        let line = ed.buffer.line_string(doc_row);
        let mut vcol = 0usize;
        let scroll_col = ed.scroll_col;
        let max_vcol = scroll_col + text_cols;

        let line_selected_entirely = matches!(
            visual,
            Some((VisualKind::Line, start, end)) if doc_row >= start.row && doc_row <= end.row
        );

        queue!(
            out,
            SetBackgroundColor(theme.bg),
            SetForegroundColor(theme.fg)
        )?;

        let mut printed_cols = 0usize;
        for (char_idx, ch) in line.chars().enumerate() {
            let (rendered, width) = if ch == '\t' {
                let ts = ed.config.tab_stop.max(1);
                let w = ts - (vcol % ts);
                (" ".repeat(w), w)
            } else {
                let w = ch.width().unwrap_or(1);
                (ch.to_string(), w)
            };

            let next_vcol = vcol + width;
            if next_vcol <= scroll_col {
                vcol = next_vcol;
                continue;
            }
            if vcol >= max_vcol {
                break;
            }

            let is_selected = line_selected_entirely
                || is_char_in_visual(visual, Position::new(doc_row, char_idx));
            let is_search_hit = search_matches
                .iter()
                .any(|&(s, len)| char_idx >= s && char_idx < s + len);

            if is_selected {
                queue!(
                    out,
                    SetBackgroundColor(theme.selection_bg),
                    SetForegroundColor(theme.selection_fg)
                )?;
            } else if is_search_hit {
                queue!(
                    out,
                    SetBackgroundColor(theme.search_bg),
                    SetForegroundColor(theme.search_fg)
                )?;
            }

            if vcol + width <= max_vcol {
                queue!(out, crossterm::style::Print(&rendered))?;
                printed_cols += width;
            }

            if is_selected || is_search_hit {
                queue!(
                    out,
                    SetBackgroundColor(theme.bg),
                    SetForegroundColor(theme.fg)
                )?;
            }

            vcol = next_vcol;
        }

        // Fill remainder of row cleanly with either Visual Line selection or theme.bg
        if printed_cols < text_cols {
            let remaining = text_cols - printed_cols;
            if line_selected_entirely {
                queue!(
                    out,
                    SetBackgroundColor(theme.selection_bg),
                    crossterm::style::Print(" "),
                    SetBackgroundColor(theme.bg),
                    crossterm::style::Print(" ".repeat(remaining - 1)),
                )?;
            } else {
                queue!(
                    out,
                    SetBackgroundColor(theme.bg),
                    crossterm::style::Print(" ".repeat(remaining)),
                )?;
            }
        }
        queue!(out, ResetColor)?;
    }

    Ok(())
}

fn is_char_in_visual(
    visual: Option<(VisualKind, Position, Position)>,
    pos: Position,
) -> bool {
    match visual {
        Some((VisualKind::Char, start, end)) => pos >= start && pos <= end,
        Some((VisualKind::Line, start, end)) => pos.row >= start.row && pos.row <= end.row,
        None => false,
    }
}

fn render_status_bar(
    ed: &Editor,
    out: &mut BufWriter<io::Stdout>,
    row: u16,
    total_cols: usize,
) -> io::Result<()> {
    let theme = &ed.config.theme;
    queue!(out, MoveTo(0, row))?;

    let mode_bg = match ed.mode {
        Mode::Normal { .. } => theme.mode_normal,
        Mode::Insert => theme.mode_insert,
        Mode::Visual { .. } => theme.mode_visual,
        Mode::Command { .. } => theme.mode_command,
        Mode::Search { .. } => theme.mode_search,
    };

    let mode_pill = format!(" {} ", ed.mode.label());
    let dirty_flag = if ed.buffer.is_dirty() { " [+]" } else { "" };
    let file_info = format!(" {}{}", ed.buffer.display_name(), dirty_flag);

    let line_count = ed.buffer.line_count();
    let pct = if line_count <= 1 {
        "All".to_string()
    } else if ed.cursor.row == 0 {
        "Top".to_string()
    } else if ed.cursor.row + 1 >= line_count {
        "Bot".to_string()
    } else {
        format!("{}%", (ed.cursor.row * 100) / (line_count - 1))
    };

    let right_info = format!(
        " {} │ {}:{}  {} ",
        theme.name,
        ed.cursor.row + 1,
        ed.cursor.col + 1,
        pct
    );

    let mode_w: usize = mode_pill.chars().map(|c| c.width().unwrap_or(1)).sum();
    let right_w: usize = right_info.chars().map(|c| c.width().unwrap_or(1)).sum();
    let middle_space = total_cols.saturating_sub(mode_w + right_w);

    let mut truncated_file = String::new();
    let mut file_w = 0usize;
    for ch in file_info.chars() {
        let w = ch.width().unwrap_or(1);
        if file_w + w > middle_space {
            break;
        }
        truncated_file.push(ch);
        file_w += w;
    }
    let pad_len = middle_space.saturating_sub(file_w);

    queue!(
        out,
        SetBackgroundColor(mode_bg),
        SetForegroundColor(theme.mode_fg),
        SetAttribute(Attribute::Bold),
        crossterm::style::Print(&mode_pill),
        SetAttribute(Attribute::Reset),
        SetBackgroundColor(theme.status_bg),
        SetForegroundColor(theme.status_fg),
        crossterm::style::Print(&truncated_file),
        crossterm::style::Print(" ".repeat(pad_len)),
        SetBackgroundColor(theme.status_pos_bg),
        SetForegroundColor(theme.status_pos_fg),
        SetAttribute(Attribute::Bold),
        crossterm::style::Print(&right_info),
        SetAttribute(Attribute::Reset),
        ResetColor
    )
}

fn render_command_line(
    ed: &Editor,
    out: &mut BufWriter<io::Stdout>,
    row: u16,
    total_cols: usize,
) -> io::Result<()> {
    let theme = &ed.config.theme;

    queue!(
        out,
        MoveTo(0, row),
        SetBackgroundColor(theme.cmd_bg),
        SetForegroundColor(theme.cmd_fg),
        crossterm::style::Print(" ".repeat(total_cols)),
        MoveTo(0, row)
    )?;

    match &ed.mode {
        Mode::Command { input } => {
            let body: String = input.chars().take(total_cols.saturating_sub(1)).collect();
            queue!(
                out,
                SetBackgroundColor(theme.cmd_bg),
                SetForegroundColor(theme.cmd_accent_fg),
                SetAttribute(Attribute::Bold),
                crossterm::style::Print(":"),
                SetAttribute(Attribute::Reset),
                SetBackgroundColor(theme.cmd_bg),
                SetForegroundColor(theme.cmd_fg),
                crossterm::style::Print(body),
                ResetColor
            )?;
        }
        Mode::Search { direction, input } => {
            let prefix = match direction {
                SearchDirection::Forward => "/",
                SearchDirection::Backward => "?",
            };
            let body: String = input.chars().take(total_cols.saturating_sub(1)).collect();
            queue!(
                out,
                SetBackgroundColor(theme.cmd_bg),
                SetForegroundColor(theme.cmd_search_fg),
                SetAttribute(Attribute::Bold),
                crossterm::style::Print(prefix),
                SetAttribute(Attribute::Reset),
                SetBackgroundColor(theme.cmd_bg),
                SetForegroundColor(theme.cmd_fg),
                crossterm::style::Print(body),
                ResetColor
            )?;
        }
        _ => {
            let pending = ed.mode.pending_display();
            let pending_reserve = if pending.is_empty() { 0 } else { pending.len() + 2 };
            let msg_max = total_cols.saturating_sub(pending_reserve);

            if let Some(msg) = &ed.status_message {
                let text: String = msg.text.chars().take(msg_max).collect();
                if msg.is_error {
                    queue!(
                        out,
                        SetBackgroundColor(theme.error_bg),
                        SetForegroundColor(theme.error_fg),
                        SetAttribute(Attribute::Bold),
                        crossterm::style::Print(format!(" {text} ")),
                        SetAttribute(Attribute::Reset),
                        ResetColor
                    )?;
                } else {
                    queue!(
                        out,
                        SetBackgroundColor(theme.cmd_bg),
                        SetForegroundColor(theme.cmd_info_fg),
                        crossterm::style::Print(&text),
                        ResetColor
                    )?;
                }
            }

            if !pending.is_empty() && total_cols > pending.len() {
                let x = (total_cols - pending.len() - 1) as u16;
                queue!(
                    out,
                    MoveTo(x, row),
                    SetBackgroundColor(theme.cmd_bg),
                    SetForegroundColor(theme.cmd_accent_fg),
                    SetAttribute(Attribute::Bold),
                    crossterm::style::Print(&pending),
                    SetAttribute(Attribute::Reset),
                    ResetColor
                )?;
            }
        }
    }

    queue!(out, ResetColor)
}
