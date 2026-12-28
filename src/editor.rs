use std::path::PathBuf;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent, MouseEventKind};
use unicode_width::UnicodeWidthChar;

use crate::buffer::{Buffer, Position};
use crate::config::Config;
use crate::syntax::Language;
use crate::theme::Theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisualKind {
    Char,
    Line,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    Normal { pending: Option<char> },
    Insert,
    Visual { kind: VisualKind, anchor: Position },
    Command(String),
    Search(String),
}

impl Mode {
    pub const fn normal() -> Self {
        Mode::Normal { pending: None }
    }

    pub const fn label(&self) -> &'static str {
        match self {
            Mode::Normal { .. } => "NORMAL",
            Mode::Insert => "INSERT",
            Mode::Visual {
                kind: VisualKind::Char,
                ..
            } => "VISUAL",
            Mode::Visual {
                kind: VisualKind::Line,
                ..
            } => "V-LINE",
            Mode::Command(_) => "COMMAND",
            Mode::Search(_) => "SEARCH",
        }
    }
}

#[derive(Debug, Clone)]
pub struct StatusMessage {
    pub text: String,
    pub is_error: bool,
}

pub struct Editor {
    pub buffer: Buffer,
    pub cursor: Position,
    pub scroll_row: usize,
    pub scroll_col: usize,
    pub viewport_rows: usize,
    pub viewport_cols: usize,
    pub mode: Mode,
    pub config: Config,
    pub status_message: Option<StatusMessage>,
    pub hover_hint: Option<String>,
    pub help_hover_enabled: bool,
    pub search_query: Option<String>,
    /// Minimal yank buffer: `(text, is_linewise)`.
    pub yank_buf: Option<(String, bool)>,
    pub show_welcome: bool,
    pub persist_config: bool,
    pub should_quit: bool,
}

impl Editor {
    pub fn new(buffer: Buffer, term_cols: u16, term_rows: u16) -> Self {
        Self {
            buffer,
            cursor: Position::new(0, 0),
            scroll_row: 0,
            scroll_col: 0,
            viewport_rows: (term_rows as usize).saturating_sub(2).max(1),
            viewport_cols: (term_cols as usize).max(1),
            mode: Mode::normal(),
            config: Config::default(),
            status_message: None,
            hover_hint: None,
            help_hover_enabled: false,
            search_query: None,
            yank_buf: None,
            show_welcome: false,
            persist_config: false,
            should_quit: false,
        }
    }

    pub fn resize(&mut self, term_cols: u16, term_rows: u16) {
        self.viewport_rows = (term_rows as usize).saturating_sub(2).max(1);
        self.viewport_cols = (term_cols as usize).max(1);
        self.ensure_cursor_visible();
    }

    pub fn set_info(&mut self, msg: impl Into<String>) {
        self.status_message = Some(StatusMessage {
            text: msg.into(),
            is_error: false,
        });
    }

    pub fn set_error(&mut self, msg: impl Into<String>) {
        self.status_message = Some(StatusMessage {
            text: msg.into(),
            is_error: true,
        });
    }

    pub fn language(&self) -> Option<Language> {
        if !self.config.syntax {
            return None;
        }
        self.buffer.path().and_then(Language::from_path)
    }

    pub fn gutter_width(&self) -> usize {
        if !self.config.number {
            return 0;
        }
        self.buffer.line_count().to_string().len().max(3) + 2
    }

    pub fn text_area_cols(&self) -> usize {
        self.viewport_cols.saturating_sub(self.gutter_width()).max(1)
    }

    pub fn visual_col_of(&self, row: usize, char_col: usize) -> usize {
        let line = self.buffer.line_string(row);
        let ts = self.config.tab_stop.max(1);
        let mut vcol = 0usize;
        for ch in line.chars().take(char_col) {
            if ch == '\t' {
                vcol += ts - (vcol % ts);
            } else {
                vcol += ch.width().unwrap_or(1);
            }
        }
        vcol
    }

    /// Computes a contextual config hint when hovering over any UI element at `(col, row)`.
    pub fn hover_hint_at(&self, col: usize, row: usize) -> Option<String> {
        if !self.help_hover_enabled {
            return None;
        }
        let status_row = self.viewport_rows;
        let cmd_row = self.viewport_rows + 1;
        let theme = self.config.theme.name;

        if row == cmd_row {
            return Some(format!(
                "Hover help -> :h toggles on/off  |  fox.opt.hover_hints = {}  (settings.lua)",
                self.config.hover_hints
            ));
        }

        if row == status_row {
            let mode_w = self.mode.label().len() + 2;
            let help_badge = if self.help_hover_enabled { "HELP │ " } else { "" };
            let lang_badge = match self.language() {
                Some(l) => format!("{} │ ", l.label()),
                None => String::new(),
            };
            let right_info = format!(
                " {}{}{} │ {}:{} ",
                help_badge,
                lang_badge,
                theme,
                self.cursor.row + 1,
                self.cursor.col + 1
            );
            let right_w: usize = right_info.chars().map(|c| c.width().unwrap_or(1)).sum();

            if col < mode_w {
                return Some(format!(
                    "Mode badge -> fox.opt.theme = \"{theme}\"  (or :theme list)"
                ));
            }
            if col >= self.viewport_cols.saturating_sub(right_w) {
                return Some(format!(
                    "Theme -> fox.opt.theme = \"{theme}\"  (~/.config/foxvim/settings.lua)"
                ));
            }
            return Some(format!(
                "Status bar -> fox.opt.theme = \"{theme}\"  |  Commands: :w  :wq  :q  :q!"
            ));
        }

        if self.show_welcome {
            return Some(format!(
                "Welcome screen -> fox.opt.welcome = {}  |  fox.opt.theme = \"{theme}\"  (settings.lua)",
                self.config.welcome
            ));
        }

        let gutter_w = self.gutter_width();
        if gutter_w > 0 && col < gutter_w {
            return Some(format!(
                "Line numbers -> fox.opt.number = {}  (~/.config/foxvim/settings.lua)",
                self.config.number
            ));
        }

        let doc_row = self.scroll_row + row;
        if doc_row >= self.buffer.line_count() {
            return Some(format!(
                "Canvas / ~ lines -> fox.opt.theme = \"{theme}\"  (~/.config/foxvim/settings.lua)"
            ));
        }

        Some(format!(
            "Editor -> fox.opt.syntax = {} | fox.opt.tab_stop = {} | fox.opt.theme = \"{theme}\"",
            self.config.syntax, self.config.tab_stop
        ))
    }

    pub fn handle_mouse(&mut self, mouse: MouseEvent) {
        match mouse.kind {
            MouseEventKind::Moved => {
                if self.help_hover_enabled {
                    self.hover_hint = self.hover_hint_at(mouse.column as usize, mouse.row as usize);
                }
            }
            MouseEventKind::ScrollUp if !self.show_welcome => {
                self.cursor.row = self.cursor.row.saturating_sub(3);
                self.ensure_cursor_visible();
            }
            MouseEventKind::ScrollDown if !self.show_welcome => {
                let last = self.buffer.line_count().saturating_sub(1);
                self.cursor.row = (self.cursor.row + 3).min(last);
                self.ensure_cursor_visible();
            }
            _ => {}
        }
    }

    pub fn visual_selection_bounds(&self) -> Option<(VisualKind, Position, Position)> {
        if let Mode::Visual { kind, anchor } = self.mode {
            let (start, end) = if anchor <= self.cursor {
                (anchor, self.cursor)
            } else {
                (self.cursor, anchor)
            };
            Some((kind, start, end))
        } else {
            None
        }
    }

    pub fn clamp_cursor(&mut self) {
        let last_row = self.buffer.line_count().saturating_sub(1);
        self.cursor.row = self.cursor.row.min(last_row);
        let max_col = match self.mode {
            Mode::Insert => self.buffer.line_len(self.cursor.row),
            _ => self.buffer.max_normal_col(self.cursor.row),
        };
        self.cursor.col = self.cursor.col.min(max_col);
    }

    pub fn ensure_cursor_visible(&mut self) {
        self.clamp_cursor();
        let rows = self.viewport_rows.max(1);

        if self.cursor.row < self.scroll_row {
            self.scroll_row = self.cursor.row;
        } else if self.cursor.row >= self.scroll_row + rows {
            self.scroll_row = self.cursor.row + 1 - rows;
        }

        let vcol = self.visual_col_of(self.cursor.row, self.cursor.col);
        let cols = self.text_area_cols();
        if vcol < self.scroll_col {
            self.scroll_col = vcol;
        } else if vcol >= self.scroll_col + cols {
            self.scroll_col = vcol.saturating_sub(cols - 1);
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        self.hover_hint = None;
        match self.mode.clone() {
            Mode::Normal { pending } => self.handle_normal_key(key, pending),
            Mode::Insert => self.handle_insert_key(key),
            Mode::Visual { kind, anchor } => self.handle_visual_key(key, kind, anchor),
            Mode::Command(input) => self.handle_command_key(key, input),
            Mode::Search(input) => self.handle_search_key(key, input),
        }

        if self.show_welcome
            && (matches!(self.mode, Mode::Insert | Mode::Visual { .. })
                || self.buffer.is_dirty()
                || self.buffer.len_chars() > 0)
        {
            self.show_welcome = false;
        }

        self.ensure_cursor_visible();
    }

    // -------------------------------------------------------------------------
    // Normal Mode
    // -------------------------------------------------------------------------

    fn handle_normal_key(&mut self, key: KeyEvent, pending: Option<char>) {
        if key.code == KeyCode::Esc {
            self.mode = Mode::normal();
            self.status_message = None;
            self.search_query = None;
            return;
        }

        // Handle 2-key sequences: `dd` (delete line) and `ca` (Choose All)
        if let Some(prev) = pending {
            self.mode = Mode::normal();
            match (prev, key.code) {
                ('d', KeyCode::Char('d')) => {
                    let row = self.cursor.row;
                    let deleted = self.buffer.delete_lines(row, row);
                    self.yank_buf = Some((deleted, true));
                    self.cursor.col = 0;
                    self.clamp_cursor();
                }
                ('c', KeyCode::Char('a')) => {
                    self.choose_all();
                }
                _ => {}
            }
            return;
        }

        match key.code {
            // Movement
            KeyCode::Char('h') | KeyCode::Left => {
                self.cursor.col = self.cursor.col.saturating_sub(1);
            }
            KeyCode::Char('l') | KeyCode::Right => {
                let max = self.buffer.max_normal_col(self.cursor.row);
                self.cursor.col = (self.cursor.col + 1).min(max);
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.cursor.row = self.cursor.row.saturating_sub(1);
            }
            KeyCode::Char('j') | KeyCode::Down => {
                let last = self.buffer.line_count().saturating_sub(1);
                self.cursor.row = (self.cursor.row + 1).min(last);
            }
            // Start 2-key sequences (`dd`, `ca`)
            KeyCode::Char('d') => {
                self.mode = Mode::Normal { pending: Some('d') };
            }
            KeyCode::Char('c') => {
                self.mode = Mode::Normal { pending: Some('c') };
            }
            // Basic Visual mode (`v` charwise, `V` linewise)
            KeyCode::Char('v') => {
                self.mode = Mode::Visual {
                    kind: VisualKind::Char,
                    anchor: self.cursor,
                };
                self.status_message = None;
            }
            KeyCode::Char('V') => {
                self.mode = Mode::Visual {
                    kind: VisualKind::Line,
                    anchor: self.cursor,
                };
                self.status_message = None;
            }
            // Enter Insert mode
            KeyCode::Char('i') => {
                self.mode = Mode::Insert;
                self.status_message = None;
            }
            KeyCode::Char('a') => {
                let len = self.buffer.line_len(self.cursor.row);
                if len > 0 {
                    self.cursor.col = (self.cursor.col + 1).min(len);
                }
                self.mode = Mode::Insert;
                self.status_message = None;
            }
            KeyCode::Char('o') => {
                let end_col = self.buffer.line_len(self.cursor.row);
                self.cursor = self
                    .buffer
                    .insert_char(Position::new(self.cursor.row, end_col), '\n');
                self.mode = Mode::Insert;
                self.status_message = None;
            }
            // Delete character under cursor
            KeyCode::Char('x') | KeyCode::Delete => {
                if self.cursor.col < self.buffer.line_len(self.cursor.row) {
                    let idx = self.buffer.pos_to_char_idx(self.cursor);
                    self.buffer.delete_char_at(idx);
                }
            }
            // Paste yanked/deleted text
            KeyCode::Char('p') => {
                self.paste();
            }
            // Command & Search
            KeyCode::Char(':') => {
                self.mode = Mode::Command(String::new());
                self.status_message = None;
            }
            KeyCode::Char('/') => {
                self.mode = Mode::Search(String::new());
                self.status_message = None;
            }
            KeyCode::Char('n') => {
                if let Some(q) = self.search_query.clone() {
                    self.run_search(&q);
                }
            }
            _ => {}
        }
    }

    /// `ca` (Choose All): select the entire file in Visual Line mode.
    fn choose_all(&mut self) {
        let last_row = self.buffer.line_count().saturating_sub(1);
        let last_col = self.buffer.max_normal_col(last_row);
        self.cursor = Position::new(last_row, last_col);
        self.mode = Mode::Visual {
            kind: VisualKind::Line,
            anchor: Position::new(0, 0),
        };
        self.set_info(format!(
            "Choose All: selected {} line(s)",
            self.buffer.line_count()
        ));
    }

    fn paste(&mut self) {
        let Some((text, linewise)) = self.yank_buf.clone() else {
            return;
        };
        if linewise {
            let new_row = self.buffer.insert_lines_below(self.cursor.row, &text);
            self.cursor = Position::new(new_row, 0);
        } else {
            let line_len = self.buffer.line_len(self.cursor.row);
            let insert_col = if line_len == 0 {
                0
            } else {
                (self.cursor.col + 1).min(line_len)
            };
            let end_pos = self
                .buffer
                .insert_str(Position::new(self.cursor.row, insert_col), &text);
            let end_idx = self.buffer.pos_to_char_idx(end_pos);
            self.cursor = if end_idx > 0 && !text.is_empty() {
                self.buffer.char_idx_to_pos(end_idx - 1)
            } else {
                end_pos
            };
        }
    }

    // -------------------------------------------------------------------------
    // Basic Visual Mode (`v` / `V` / `ca`)
    // -------------------------------------------------------------------------

    fn handle_visual_key(&mut self, key: KeyEvent, kind: VisualKind, anchor: Position) {
        match key.code {
            KeyCode::Esc => {
                self.mode = Mode::normal();
                self.status_message = None;
            }
            KeyCode::Char('v') => {
                self.mode = if kind == VisualKind::Char {
                    Mode::normal()
                } else {
                    Mode::Visual {
                        kind: VisualKind::Char,
                        anchor,
                    }
                };
            }
            KeyCode::Char('V') => {
                self.mode = if kind == VisualKind::Line {
                    Mode::normal()
                } else {
                    Mode::Visual {
                        kind: VisualKind::Line,
                        anchor,
                    }
                };
            }
            // Move selection end
            KeyCode::Char('h') | KeyCode::Left => {
                self.cursor.col = self.cursor.col.saturating_sub(1);
            }
            KeyCode::Char('l') | KeyCode::Right => {
                let max = self.buffer.max_normal_col(self.cursor.row);
                self.cursor.col = (self.cursor.col + 1).min(max);
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.cursor.row = self.cursor.row.saturating_sub(1);
            }
            KeyCode::Char('j') | KeyCode::Down => {
                let last = self.buffer.line_count().saturating_sub(1);
                self.cursor.row = (self.cursor.row + 1).min(last);
            }
            // Delete selection
            KeyCode::Char('d') | KeyCode::Char('x') | KeyCode::Delete | KeyCode::Backspace => {
                self.delete_visual_selection(kind, anchor, false);
            }
            // Change selection (delete and enter Insert mode)
            KeyCode::Char('c') => {
                self.delete_visual_selection(kind, anchor, true);
            }
            // Yank (copy) selection
            KeyCode::Char('y') => {
                self.yank_visual_selection(kind, anchor);
            }
            _ => {}
        }
    }

    fn visual_char_range(&self, start: Position, end: Position) -> (usize, usize) {
        let start_idx = self.buffer.pos_to_char_idx(start);
        let mut end_idx = self.buffer.pos_to_char_idx(end);
        if self
            .buffer
            .char_at_idx(end_idx)
            .is_some_and(|ch| ch != '\n')
        {
            end_idx += 1;
        }
        (start_idx, end_idx)
    }

    fn yank_visual_selection(&mut self, kind: VisualKind, anchor: Position) {
        let (start, end) = if anchor <= self.cursor {
            (anchor, self.cursor)
        } else {
            (self.cursor, anchor)
        };
        self.mode = Mode::normal();

        match kind {
            VisualKind::Line => {
                let text = self.buffer.get_lines_text(start.row, end.row);
                let count = end.row - start.row + 1;
                self.yank_buf = Some((text, true));
                self.cursor = Position::new(start.row, 0);
                self.set_info(format!("{count} line(s) yanked"));
            }
            VisualKind::Char => {
                let (s_idx, e_idx) = self.visual_char_range(start, end);
                let text = self.buffer.slice_char_range(s_idx, e_idx);
                let count = text.chars().count();
                self.yank_buf = Some((text, false));
                self.cursor = start;
                self.set_info(format!("{count} char(s) yanked"));
            }
        }
    }

    fn delete_visual_selection(&mut self, kind: VisualKind, anchor: Position, enter_insert: bool) {
        let (start, end) = if anchor <= self.cursor {
            (anchor, self.cursor)
        } else {
            (self.cursor, anchor)
        };

        match kind {
            VisualKind::Line => {
                let deleted = self.buffer.delete_lines(start.row, end.row);
                self.yank_buf = Some((deleted, true));
                if enter_insert {
                    let row = if self.buffer.len_chars() == 0 && start.row == 0 {
                        0
                    } else if start.row >= self.buffer.line_count() {
                        self.buffer
                            .insert_lines_below(self.buffer.line_count() - 1, "")
                    } else {
                        self.buffer.insert_lines_above(start.row, "")
                    };
                    self.cursor = Position::new(row, 0);
                    self.mode = Mode::Insert;
                    self.status_message = None;
                } else {
                    let row = start.row.min(self.buffer.line_count().saturating_sub(1));
                    self.cursor = Position::new(row, 0);
                    self.mode = Mode::normal();
                    self.status_message = None;
                }
            }
            VisualKind::Char => {
                let (s_idx, e_idx) = self.visual_char_range(start, end);
                let deleted = self.buffer.delete_char_range(s_idx, e_idx);
                self.yank_buf = Some((deleted, false));
                self.cursor = self.buffer.char_idx_to_pos(s_idx);
                self.mode = if enter_insert {
                    Mode::Insert
                } else {
                    Mode::normal()
                };
                self.status_message = None;
            }
        }
    }

    // -------------------------------------------------------------------------
    // Insert Mode
    // -------------------------------------------------------------------------

    fn handle_insert_key(&mut self, key: KeyEvent) {
        if key.code == KeyCode::Esc {
            if self.cursor.col > 0 {
                self.cursor.col -= 1;
            }
            self.mode = Mode::normal();
            return;
        }

        match key.code {
            KeyCode::Char(ch) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.cursor = self.buffer.insert_char(self.cursor, ch);
            }
            KeyCode::Enter => {
                self.cursor = self.buffer.insert_char(self.cursor, '\n');
            }
            KeyCode::Tab => {
                let spaces = " ".repeat(self.config.tab_stop.max(1));
                self.cursor = self.buffer.insert_str(self.cursor, &spaces);
            }
            KeyCode::Backspace => {
                let idx = self.buffer.pos_to_char_idx(self.cursor);
                if idx > 0 {
                    self.buffer.delete_char_at(idx - 1);
                    self.cursor = self.buffer.char_idx_to_pos(idx - 1);
                }
            }
            KeyCode::Delete => {
                let idx = self.buffer.pos_to_char_idx(self.cursor);
                self.buffer.delete_char_at(idx);
            }
            KeyCode::Left => {
                if self.cursor.col > 0 {
                    self.cursor.col -= 1;
                } else if self.cursor.row > 0 {
                    self.cursor.row -= 1;
                    self.cursor.col = self.buffer.line_len(self.cursor.row);
                }
            }
            KeyCode::Right => {
                let len = self.buffer.line_len(self.cursor.row);
                if self.cursor.col < len {
                    self.cursor.col += 1;
                } else if self.cursor.row + 1 < self.buffer.line_count() {
                    self.cursor.row += 1;
                    self.cursor.col = 0;
                }
            }
            KeyCode::Up => {
                self.cursor.row = self.cursor.row.saturating_sub(1);
            }
            KeyCode::Down => {
                let last = self.buffer.line_count().saturating_sub(1);
                self.cursor.row = (self.cursor.row + 1).min(last);
            }
            _ => {}
        }
    }

    // -------------------------------------------------------------------------
    // Command Mode (`:`) — `:q`, `:q!`, `:w`, `:wq`, `:theme`
    // -------------------------------------------------------------------------

    fn handle_command_key(&mut self, key: KeyEvent, mut input: String) {
        match key.code {
            KeyCode::Esc => self.mode = Mode::normal(),
            KeyCode::Backspace => {
                if input.pop().is_none() {
                    self.mode = Mode::normal();
                } else {
                    self.mode = Mode::Command(input);
                }
            }
            KeyCode::Enter => {
                self.mode = Mode::normal();
                self.execute_command(&input);
            }
            KeyCode::Char(ch) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                input.push(ch);
                self.mode = Mode::Command(input);
            }
            _ => {}
        }
    }

    pub fn execute_command(&mut self, raw: &str) {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return;
        }

        let mut parts = trimmed.splitn(2, char::is_whitespace);
        let cmd = parts.next().unwrap_or("");
        let arg = parts.next().map(str::trim).filter(|s| !s.is_empty());

        match cmd {
            "q" => {
                if self.buffer.is_dirty() {
                    self.set_error("No write since last change (use :q! to override)");
                } else {
                    self.should_quit = true;
                }
            }
            "q!" => {
                self.should_quit = true;
            }
            "w" => match self.buffer.save(arg.map(PathBuf::from)) {
                Ok(path) => self.set_info(format!("\"{}\" written", path.display())),
                Err(e) => self.set_error(format!("Write failed: {e}")),
            },
            "wq" => match self.buffer.save(arg.map(PathBuf::from)) {
                Ok(_) => self.should_quit = true,
                Err(e) => self.set_error(format!("Write failed: {e}")),
            },
            "theme" => self.execute_theme_command(arg),
            "h" | "help" => {
                self.help_hover_enabled = !self.help_hover_enabled;
                self.hover_hint = None;
                if self.help_hover_enabled {
                    self.set_info("Help mode ON — hover mouse over any UI element (:h to turn off)");
                } else {
                    self.set_info("Help mode OFF");
                }
            }
            _ => self.set_error(format!("Unknown command: {trimmed}")),
        }
    }

    fn execute_theme_command(&mut self, arg: Option<&str>) {
        let Some(name) = arg else {
            self.set_info(format!(
                "Theme: {} — :theme <name|next|prev|list>",
                self.config.theme.name
            ));
            return;
        };

        let switched = match name.trim().to_lowercase().as_str() {
            "list" => {
                self.set_info(format!("Themes: {}", Theme::list_names().join(", ")));
                return;
            }
            "next" => Some(self.config.theme.next()),
            "prev" => Some(self.config.theme.prev()),
            _ => Theme::by_name(name),
        };

        match switched {
            Some(t) => {
                self.config.theme = t;
                if self.persist_config {
                    match self.config.save() {
                        Ok(_) => self.set_info(format!("Theme: {} (saved)", t.name)),
                        Err(e) => self.set_error(format!("Theme: {} (save failed: {e})", t.name)),
                    }
                } else {
                    self.set_info(format!("Theme: {}", t.name));
                }
            }
            None => self.set_error(format!("Unknown theme \"{name}\" — try :theme list")),
        }
    }

    // -------------------------------------------------------------------------
    // Search Mode (`/`)
    // -------------------------------------------------------------------------

    fn handle_search_key(&mut self, key: KeyEvent, mut input: String) {
        match key.code {
            KeyCode::Esc => self.mode = Mode::normal(),
            KeyCode::Backspace => {
                if input.pop().is_none() {
                    self.mode = Mode::normal();
                } else {
                    self.mode = Mode::Search(input);
                }
            }
            KeyCode::Enter => {
                self.mode = Mode::normal();
                if !input.is_empty() {
                    self.search_query = Some(input.clone());
                    self.run_search(&input);
                }
            }
            KeyCode::Char(ch) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                input.push(ch);
                self.mode = Mode::Search(input);
            }
            _ => {}
        }
    }

    fn run_search(&mut self, query: &str) {
        if let Some((pos, wrapped)) = self.buffer.find_next_forward(self.cursor, query) {
            self.cursor = pos;
            if wrapped {
                self.set_info("Search hit BOTTOM, continuing at TOP");
            } else {
                self.status_message = None;
            }
        } else {
            self.set_error(format!("Pattern not found: {query}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn type_keys(ed: &mut Editor, keys: &str) {
        for ch in keys.chars() {
            ed.handle_key(key(KeyCode::Char(ch)));
        }
    }

    #[test]
    fn core_insert_move_delete_and_quit_guard() {
        let mut ed = Editor::new(Buffer::from_str("hi"), 80, 24);

        type_keys(&mut ed, "la!");
        ed.handle_key(key(KeyCode::Esc));
        assert_eq!(ed.buffer.line_string(0), "hi!");
        assert!(ed.buffer.is_dirty());

        ed.execute_command("q");
        assert!(!ed.should_quit);
        ed.execute_command("q!");
        assert!(ed.should_quit);
    }

    #[test]
    fn dd_deletes_line_and_p_pastes_it() {
        let mut ed = Editor::new(Buffer::from_str("line 1\nline 2\nline 3"), 80, 24);

        type_keys(&mut ed, "dd");
        assert_eq!(ed.buffer.line_count(), 2);
        assert_eq!(ed.buffer.line_string(0), "line 2");

        // Paste deleted line below line 2
        type_keys(&mut ed, "p");
        assert_eq!(ed.buffer.line_count(), 3);
        assert_eq!(ed.buffer.line_string(1), "line 1");
    }

    #[test]
    fn ca_selects_entire_file_and_supports_delete_yank_change() {
        let mut ed = Editor::new(Buffer::from_str("first\nsecond\nthird"), 80, 24);

        // `ca` selects whole file in Visual Line
        type_keys(&mut ed, "ca");
        assert_eq!(
            ed.visual_selection_bounds(),
            Some((VisualKind::Line, Position::new(0, 0), Position::new(2, 4)))
        );

        // `y` yanks entire file
        type_keys(&mut ed, "y");
        assert_eq!(ed.yank_buf, Some(("first\nsecond\nthird".to_string(), true)));

        // `ca` + `d` clears entire file
        type_keys(&mut ed, "cad");
        assert_eq!(ed.buffer.line_count(), 1);
        assert_eq!(ed.buffer.line_string(0), "");

        // `ca` + `c` replaces entire file
        let mut ed2 = Editor::new(Buffer::from_str("old1\nold2"), 80, 24);
        type_keys(&mut ed2, "cacnew text");
        ed2.handle_key(key(KeyCode::Esc));
        assert_eq!(ed2.buffer.line_count(), 1);
        assert_eq!(ed2.buffer.line_string(0), "new text");
    }

    #[test]
    fn basic_visual_char_and_line_modes() {
        let mut ed = Editor::new(Buffer::from_str("hello world\nsecond line"), 80, 24);

        // Select "hello" with `vllll` and delete with `d`
        type_keys(&mut ed, "vlllld");
        assert_eq!(ed.buffer.line_string(0), " world");

        // Visual Line (`V`) + `j` + `d` deletes both lines
        type_keys(&mut ed, "Vjd");
        assert_eq!(ed.buffer.line_count(), 1);
        assert_eq!(ed.buffer.line_string(0), "");
    }

    #[test]
    fn search_and_theme_commands() {
        let mut ed = Editor::new(Buffer::from_str("alpha\nbeta\ngamma\nbeta"), 80, 24);

        type_keys(&mut ed, "/beta");
        ed.handle_key(key(KeyCode::Enter));
        assert_eq!(ed.cursor, Position::new(1, 0));

        type_keys(&mut ed, "n");
        assert_eq!(ed.cursor, Position::new(3, 0));

        ed.execute_command("theme everforest hard");
        assert_eq!(ed.config.theme.name, "everforest-hard");
    }

    #[test]
    fn hover_hints_toggle_with_h_command_and_identify_ui_elements() {
        let mut ed = Editor::new(Buffer::from_str("hello\nworld"), 80, 24);

        // Off by default until `:h` is run
        assert!(!ed.help_hover_enabled);
        assert!(ed.hover_hint_at(1, 0).is_none());

        // `:h` enables hover-to-config mode
        ed.execute_command("h");
        assert!(ed.help_hover_enabled);

        let gutter_hint = ed.hover_hint_at(1, 0).unwrap();
        assert!(gutter_hint.contains("fox.opt.number"));

        let text_hint = ed.hover_hint_at(10, 0).unwrap();
        assert!(text_hint.contains("fox.opt.tab_stop"));

        let mode_hint = ed.hover_hint_at(2, ed.viewport_rows).unwrap();
        assert!(mode_hint.contains("fox.opt.theme"));

        let cmd_hint = ed.hover_hint_at(5, ed.viewport_rows + 1).unwrap();
        assert!(cmd_hint.contains(":h"));

        ed.show_welcome = true;
        let welcome_hint = ed.hover_hint_at(20, 5).unwrap();
        assert!(welcome_hint.contains("fox.opt.welcome"));

        // `:h` again disables hover mode
        ed.execute_command("h");
        assert!(!ed.help_hover_enabled);
        assert!(ed.hover_hint_at(1, 0).is_none());
    }
}
