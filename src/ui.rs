use std::io::{self, BufWriter, Write};

use crossterm::cursor::{Hide, MoveTo, SetCursorStyle, Show};
use crossterm::queue;
use crossterm::style::{
    Attribute, ResetColor, SetAttribute, SetBackgroundColor, SetForegroundColor,
};
use unicode_width::UnicodeWidthChar;

use crate::buffer::Position;
use crate::editor::{Editor, Mode, VisualKind};
use crate::syntax::{highlight_line, TokenKind};

pub fn render(ed: &Editor, out: &mut BufWriter<io::Stdout>) -> io::Result<()> {
    let total_cols = ed.viewport_cols;
    let text_rows = ed.viewport_rows;
    let gutter_w = ed.gutter_width();
    let text_cols = ed.text_area_cols();

    queue!(out, Hide)?;

    if ed.show_welcome {
        render_welcome_screen(ed, out, text_rows, total_cols)?;
    } else {
        render_text_viewport(ed, out, text_rows, total_cols, gutter_w, text_cols)?;
    }

    render_status_bar(ed, out, text_rows as u16, total_cols)?;
    render_command_line(ed, out, (text_rows + 1) as u16, total_cols)?;

    let show_cursor = !ed.show_welcome || matches!(ed.mode, Mode::Command(_) | Mode::Search(_));
    let (cursor_x, cursor_y, cursor_style) = match &ed.mode {
        Mode::Command(input) | Mode::Search(input) => {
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
        Mode::Normal { pending: Some(_) } => {
            let vcol = ed.visual_col_of(ed.cursor.row, ed.cursor.col);
            let x = gutter_w + vcol.saturating_sub(ed.scroll_col);
            let y = ed.cursor.row.saturating_sub(ed.scroll_row);
            (x, y, SetCursorStyle::SteadyUnderScore)
        }
        Mode::Normal { pending: None } | Mode::Visual { .. } => {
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
        ("i          ", "Insert mode"),
        ("v / V      ", "Visual / Visual Line mode"),
        ("ca         ", "Choose All (select whole file)"),
        ("dd         ", "Delete current line"),
        ("/<text>    ", "Search in file (n = next)"),
        (":h         ", "Toggle hover config help"),
        (":theme list", "List & switch themes"),
        (":wq / :q!  ", "Save & quit / force quit"),
    ];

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
    let title_w: usize = TITLE_ART.iter().map(|l| l.len()).max().unwrap_or(40);
    let version_line = format!("v{}  •  {}", env!("CARGO_PKG_VERSION"), theme.name);
    let right_w = SHORTCUTS
        .iter()
        .map(|(k, d)| k.len() + 2 + d.len())
        .chain([version_line.chars().count(), title_w])
        .max()
        .unwrap_or(40);
    let gap = 4usize;

    if total_cols >= fox_w + gap + right_w + 2 {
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
        let right_h = TITLE_ART.len() + 1 + 1 + 1 + SHORTCUTS.len();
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
                SetForegroundColor(theme.cmd_info_fg),
                crossterm::style::Print(&version_line),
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
        let content_h = fox_h + 1 + TITLE_ART.len() + 1 + 1 + SHORTCUTS.len();
        let mut y = text_rows.saturating_sub(content_h) / 2;

        for line in FOX_ART {
            if y >= text_rows {
                break;
            }
            let w: usize = line.chars().map(|c| c.width().unwrap_or(1)).sum();
            let x = total_cols.saturating_sub(w) / 2;
            queue!(
                out,
                MoveTo(x as u16, y as u16),
                SetBackgroundColor(theme.bg),
                SetForegroundColor(theme.mode_normal),
                SetAttribute(Attribute::Bold),
                crossterm::style::Print(line.chars().take(total_cols).collect::<String>()),
                SetAttribute(Attribute::Reset),
            )?;
            y += 1;
        }
        y += 1;

        for line in TITLE_ART {
            if y >= text_rows {
                break;
            }
            let x = total_cols.saturating_sub(line.len()) / 2;
            queue!(
                out,
                MoveTo(x as u16, y as u16),
                SetBackgroundColor(theme.bg),
                SetForegroundColor(theme.cmd_accent_fg),
                SetAttribute(Attribute::Bold),
                crossterm::style::Print(line.chars().take(total_cols).collect::<String>()),
                SetAttribute(Attribute::Reset),
            )?;
            y += 1;
        }
    }

    queue!(out, ResetColor)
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
    let search_query = ed.search_query.as_deref();
    let lang = ed.language();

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

        // Line number gutter (respects `fox.opt.number`)
        if gutter_w > 0 {
            let num_width = gutter_w - 2;
            let fg = if doc_row == ed.cursor.row {
                theme.gutter_current_fg
            } else {
                theme.gutter_fg
            };
            queue!(
                out,
                SetBackgroundColor(theme.gutter_bg),
                SetForegroundColor(fg),
                crossterm::style::Print(format!(" {:>width$} ", doc_row + 1, width = num_width)),
            )?;
        }

        let search_matches = match search_query {
            Some(q) => ed.buffer.find_matches_in_line(doc_row, q),
            None => Vec::new(),
        };

        let line = ed.buffer.line_string(doc_row);
        let tokens = lang.map(|l| highlight_line(l, &line));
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
        let tab_stop = ed.config.tab_stop.max(1);
        for (char_idx, ch) in line.chars().enumerate() {
            let (rendered, width) = if ch == '\t' {
                let w = tab_stop - (vcol % tab_stop);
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
            } else if let Some(ref toks) = tokens {
                let kind = toks.get(char_idx).copied().unwrap_or(TokenKind::Normal);
                queue!(
                    out,
                    SetBackgroundColor(theme.bg),
                    SetForegroundColor(theme.syntax_color(kind))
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
        Mode::Command(_) => theme.mode_command,
        Mode::Search(_) => theme.mode_search,
    };

    let mode_pill = format!(" {} ", ed.mode.label());
    let dirty_flag = if ed.buffer.is_dirty() { " [+]" } else { "" };
    let file_info = format!(" {}{}", ed.buffer.display_name(), dirty_flag);
    let help_badge = if ed.help_hover_enabled { "HELP │ " } else { "" };
    let lang_badge = match ed.language() {
        Some(l) => format!("{} │ ", l.label()),
        None => String::new(),
    };
    let right_info = format!(
        " {}{}{} │ {}:{} ",
        help_badge,
        lang_badge,
        theme.name,
        ed.cursor.row + 1,
        ed.cursor.col + 1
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
        Mode::Command(input) => {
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
        Mode::Search(input) => {
            let body: String = input.chars().take(total_cols.saturating_sub(1)).collect();
            queue!(
                out,
                SetBackgroundColor(theme.cmd_bg),
                SetForegroundColor(theme.cmd_search_fg),
                SetAttribute(Attribute::Bold),
                crossterm::style::Print("/"),
                SetAttribute(Attribute::Reset),
                SetBackgroundColor(theme.cmd_bg),
                SetForegroundColor(theme.cmd_fg),
                crossterm::style::Print(body),
                ResetColor
            )?;
        }
        _ => {
            let pending_char = match ed.mode {
                Mode::Normal { pending } => pending,
                _ => None,
            };
            let msg_max = if pending_char.is_some() {
                total_cols.saturating_sub(3)
            } else {
                total_cols
            };

            if let Some(hint) = &ed.hover_hint {
                let badge = "[Config] ";
                let max_body = msg_max.saturating_sub(badge.len());
                let body: String = hint.chars().take(max_body).collect();
                queue!(
                    out,
                    SetBackgroundColor(theme.cmd_bg),
                    SetForegroundColor(theme.cmd_search_fg),
                    SetAttribute(Attribute::Bold),
                    crossterm::style::Print(badge),
                    SetAttribute(Attribute::Reset),
                    SetBackgroundColor(theme.cmd_bg),
                    SetForegroundColor(theme.cmd_fg),
                    crossterm::style::Print(body),
                    ResetColor
                )?;
            } else if let Some(msg) = &ed.status_message {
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

            if let Some(ch) = pending_char {
                if total_cols >= 2 {
                    queue!(
                        out,
                        MoveTo((total_cols - 2) as u16, row),
                        SetBackgroundColor(theme.cmd_bg),
                        SetForegroundColor(theme.cmd_accent_fg),
                        SetAttribute(Attribute::Bold),
                        crossterm::style::Print(ch),
                        SetAttribute(Attribute::Reset),
                        ResetColor
                    )?;
                }
            }
        }
    }

    queue!(out, ResetColor)
}
