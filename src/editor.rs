use std::path::PathBuf;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use unicode_width::UnicodeWidthChar;

use crate::buffer::{Buffer, Position};
use crate::config::Config;
use crate::theme::Theme;

pub const TAB_STOP: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Insert,
    Command(String),
    Search(String),
}

impl Mode {
    pub const fn label(&self) -> &'static str {
        match self {
            Mode::Normal => "NORMAL",
            Mode::Insert => "INSERT",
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
    pub search_query: Option<String>,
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
            mode: Mode::Normal,
            config: Config::default(),
            status_message: None,
            search_query: None,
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

    pub fn gutter_width(&self) -> usize {
        self.buffer.line_count().to_string().len().max(3) + 2
    }

    pub fn text_area_cols(&self) -> usize {
        self.viewport_cols.saturating_sub(self.gutter_width()).max(1)
    }

    pub fn visual_col_of(&self, row: usize, char_col: usize) -> usize {
        let line = self.buffer.line_string(row);
        let mut vcol = 0usize;
        for ch in line.chars().take(char_col) {
            if ch == '\t' {
                vcol += TAB_STOP - (vcol % TAB_STOP);
            } else {
                vcol += ch.width().unwrap_or(1);
            }
        }
        vcol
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
        match self.mode.clone() {
            Mode::Normal => self.handle_normal_key(key),
            Mode::Insert => self.handle_insert_key(key),
            Mode::Command(input) => self.handle_command_key(key, input),
            Mode::Search(input) => self.handle_search_key(key, input),
        }

        if self.show_welcome
            && (matches!(self.mode, Mode::Insert)
                || self.buffer.is_dirty()
                || self.buffer.len_chars() > 0)
        {
            self.show_welcome = false;
        }

        self.ensure_cursor_visible();
    }

    // -------------------------------------------------------------------------
    // Normal Mode (strictly minimal)
    // -------------------------------------------------------------------------

    fn handle_normal_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                self.status_message = None;
                self.search_query = None;
            }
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

    // -------------------------------------------------------------------------
    // Insert Mode
    // -------------------------------------------------------------------------

    fn handle_insert_key(&mut self, key: KeyEvent) {
        if key.code == KeyCode::Esc {
            if self.cursor.col > 0 {
                self.cursor.col -= 1;
            }
            self.mode = Mode::Normal;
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
                self.cursor = self.buffer.insert_str(self.cursor, &" ".repeat(TAB_STOP));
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
    // Command Mode (`:`) — only `:q`, `:q!`, `:w`, `:wq`, `:theme`
    // -------------------------------------------------------------------------

    fn handle_command_key(&mut self, key: KeyEvent, mut input: String) {
        match key.code {
            KeyCode::Esc => self.mode = Mode::Normal,
            KeyCode::Backspace => {
                if input.pop().is_none() {
                    self.mode = Mode::Normal;
                } else {
                    self.mode = Mode::Command(input);
                }
            }
            KeyCode::Enter => {
                self.mode = Mode::Normal;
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
            KeyCode::Esc => self.mode = Mode::Normal,
            KeyCode::Backspace => {
                if input.pop().is_none() {
                    self.mode = Mode::Normal;
                } else {
                    self.mode = Mode::Search(input);
                }
            }
            KeyCode::Enter => {
                self.mode = Mode::Normal;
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

        // Append text
        type_keys(&mut ed, "la!");
        ed.handle_key(key(KeyCode::Esc));
        assert_eq!(ed.buffer.line_string(0), "hi!");
        assert!(ed.buffer.is_dirty());

        // `:q` refuses when dirty, `:q!` forces quit
        ed.execute_command("q");
        assert!(!ed.should_quit);
        ed.execute_command("q!");
        assert!(ed.should_quit);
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

        ed.execute_command("theme catppuccin mocha");
        assert_eq!(ed.config.theme.name, "catppuccin-mocha");
    }
}
