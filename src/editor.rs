use std::path::PathBuf;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use unicode_width::UnicodeWidthChar;

use crate::buffer::Buffer;
use crate::config::Config;
use crate::mode::{
    FindKind, Mode, Operator, PendingKey, Position, SearchDirection, VisualKind,
};
use crate::motion::{compute_motion, first_non_blank_col, Motion, MotionKind};
use crate::register::{RegisterKind, Registers};
use crate::theme::Theme;

#[derive(Debug, Clone)]
pub struct StatusMessage {
    pub text: String,
    pub is_error: bool,
}

pub struct Editor {
    pub buffer: Buffer,
    pub cursor: Position,
    pub desired_col: usize,
    pub scroll_row: usize,
    pub scroll_col: usize,
    pub viewport_rows: usize,
    pub viewport_cols: usize,
    pub mode: Mode,
    pub registers: Registers,
    pub config: Config,
    pub status_message: Option<StatusMessage>,
    pub last_search: Option<(String, SearchDirection)>,
    pub highlight_search: bool,
    pub last_find: Option<(FindKind, char)>,
    pub show_welcome: bool,
    pub persist_config: bool,
    pub should_quit: bool,
}

impl Editor {
    pub fn new(buffer: Buffer, term_cols: u16, term_rows: u16) -> Self {
        let mut editor = Self {
            buffer,
            cursor: Position::new(0, 0),
            desired_col: 0,
            scroll_row: 0,
            scroll_col: 0,
            viewport_rows: (term_rows as usize).saturating_sub(2).max(1),
            viewport_cols: (term_cols as usize).max(1),
            mode: Mode::normal(),
            registers: Registers::default(),
            config: Config::default(),
            status_message: None,
            last_search: None,
            highlight_search: false,
            last_find: None,
            show_welcome: false,
            persist_config: false,
            should_quit: false,
        };
        editor.set_info("FoxVim ready — :help for commands, ca = Choose All");
        editor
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
        if !self.config.number && !self.config.relative_number {
            return 0;
        }
        let digits = self.buffer.line_count().to_string().len().max(3);
        digits + 2 // leading space + digits + trailing space
    }

    pub fn text_area_cols(&self) -> usize {
        self.viewport_cols.saturating_sub(self.gutter_width()).max(1)
    }

    /// Computes visual display column of `pos.col` on `pos.row` (accounting for tabs & Unicode width).
    pub fn visual_col_of(&self, row: usize, char_col: usize) -> usize {
        let line = self.buffer.line_string(row);
        let mut vcol = 0usize;
        for ch in line.chars().take(char_col) {
            if ch == '\t' {
                let ts = self.config.tab_stop.max(1);
                vcol += ts - (vcol % ts);
            } else {
                vcol += ch.width().unwrap_or(1);
            }
        }
        vcol
    }

    pub fn visual_selection_bounds(&self) -> Option<(VisualKind, Position, Position)> {
        if let Mode::Visual { kind, anchor, .. } = self.mode {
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
        let scrolloff = self.config.scroll_off.min(rows / 2);

        if self.cursor.row < self.scroll_row + scrolloff {
            self.scroll_row = self.cursor.row.saturating_sub(scrolloff);
        } else if self.cursor.row >= self.scroll_row + rows.saturating_sub(scrolloff) {
            self.scroll_row = self
                .cursor
                .row
                .saturating_add(scrolloff + 1)
                .saturating_sub(rows);
        }

        let max_scroll_row = self.buffer.line_count().saturating_sub(1);
        self.scroll_row = self.scroll_row.min(max_scroll_row);

        let vcol = self.visual_col_of(self.cursor.row, self.cursor.col);
        let cols = self.text_area_cols();
        if vcol < self.scroll_col {
            self.scroll_col = vcol;
        } else if vcol >= self.scroll_col + cols {
            self.scroll_col = vcol.saturating_sub(cols - 1);
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        // Global emergency quit on Ctrl-Q if unmodified, or Esc always resets sub-states.
        match self.mode.clone() {
            Mode::Normal {
                count,
                operator,
                pending,
            } => self.handle_normal_key(key, count, operator, pending),
            Mode::Insert => self.handle_insert_key(key),
            Mode::Visual {
                kind,
                anchor,
                count,
                pending,
            } => self.handle_visual_key(key, kind, anchor, count, pending),
            Mode::Command { input } => self.handle_command_key(key, input),
            Mode::Search { direction, input } => self.handle_search_key(key, direction, input),
        }
        // Dismiss welcome screen automatically once editing or selecting begins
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

    fn handle_normal_key(
        &mut self,
        key: KeyEvent,
        count: Option<usize>,
        operator: Option<Operator>,
        pending: Option<PendingKey>,
    ) {
        if key.code == KeyCode::Esc {
            self.mode = Mode::normal();
            self.status_message = None;
            return;
        }

        // Ctrl-modified shortcuts in Normal mode
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            match key.code {
                KeyCode::Char('r') => {
                    self.mode = Mode::normal();
                    self.perform_redo();
                    return;
                }
                KeyCode::Char('d') => {
                    self.apply_normal_motion(count, operator, Motion::HalfPageDown);
                    return;
                }
                KeyCode::Char('u') => {
                    self.apply_normal_motion(count, operator, Motion::HalfPageUp);
                    return;
                }
                KeyCode::Char('f') => {
                    self.apply_normal_motion(count, operator, Motion::PageDown);
                    return;
                }
                KeyCode::Char('b') => {
                    self.apply_normal_motion(count, operator, Motion::PageUp);
                    return;
                }
                KeyCode::Char('c') => {
                    self.mode = Mode::normal();
                    return;
                }
                _ => {}
            }
        }

        // Handle pending multi-key sequences (`g`, `f`/`F`/`t`/`T`, `r`)
        if let Some(p) = pending {
            match (p, key.code) {
                (PendingKey::G, KeyCode::Char('g')) => {
                    self.apply_normal_motion(count, operator, Motion::FileStart);
                }
                (PendingKey::Find(kind), KeyCode::Char(ch)) => {
                    self.last_find = Some((kind, ch));
                    self.apply_normal_motion(count, operator, Motion::FindChar { kind, ch });
                }
                (PendingKey::Replace, KeyCode::Char(ch)) => {
                    self.mode = Mode::normal();
                    let n = count.unwrap_or(1);
                    self.buffer.begin_undo_group(self.cursor);
                    let mut pos = self.cursor;
                    for i in 0..n {
                        if pos.col >= self.buffer.line_len(pos.row) {
                            break;
                        }
                        self.buffer.replace_char(pos, ch);
                        if i + 1 < n && pos.col + 1 < self.buffer.line_len(pos.row) {
                            pos.col += 1;
                        }
                    }
                    self.cursor = pos;
                    self.desired_col = pos.col;
                    self.buffer.end_undo_group(self.cursor);
                }
                _ => {
                    self.mode = Mode::normal();
                }
            }
            return;
        }

        // FoxVim signature ergonomic shortcut: `ca` = Choose All (select entire file)!
        if operator == Some(Operator::Change) && key.code == KeyCode::Char('a') {
            self.choose_all();
            return;
        }

        // Digit count prefix (note: `0` is LineStart if no count is active yet)
        if let KeyCode::Char(ch @ '0'..='9') = key.code {
            let digit = (ch as u8 - b'0') as usize;
            if digit != 0 || count.is_some() {
                let next = count.unwrap_or(0).saturating_mul(10).saturating_add(digit);
                self.mode = Mode::Normal {
                    count: Some(next.min(100_000)),
                    operator,
                    pending: None,
                };
                return;
            }
        }

        // Linewise doubled operators: `dd`, `yy`, `cc`, `>>`, `<<`
        if let Some(op) = operator {
            let doubled = matches!(
                (op, key.code),
                (Operator::Delete, KeyCode::Char('d'))
                    | (Operator::Yank, KeyCode::Char('y'))
                    | (Operator::Change, KeyCode::Char('c'))
                    | (Operator::Indent, KeyCode::Char('>'))
                    | (Operator::Dedent, KeyCode::Char('<'))
            );
            if doubled {
                let n = count.unwrap_or(1);
                let start_row = self.cursor.row;
                let end_row = (start_row + n - 1).min(self.buffer.line_count().saturating_sub(1));
                self.mode = Mode::normal();
                self.apply_linewise_operator(op, start_row, end_row);
                return;
            }
        }

        // Motions (also work as targets for pending operators!)
        match key.code {
            KeyCode::Char('h') | KeyCode::Left => {
                self.apply_normal_motion(count, operator, Motion::Left);
                return;
            }
            KeyCode::Char('l') | KeyCode::Right => {
                self.apply_normal_motion(count, operator, Motion::Right);
                return;
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.apply_normal_motion(count, operator, Motion::Up);
                return;
            }
            KeyCode::Char('j') | KeyCode::Down => {
                self.apply_normal_motion(count, operator, Motion::Down);
                return;
            }
            KeyCode::Char('w') => {
                self.apply_normal_motion(count, operator, Motion::WordForward);
                return;
            }
            KeyCode::Char('b') => {
                self.apply_normal_motion(count, operator, Motion::WordBackward);
                return;
            }
            KeyCode::Char('e') => {
                self.apply_normal_motion(count, operator, Motion::WordEnd);
                return;
            }
            KeyCode::Char('0') | KeyCode::Home => {
                self.apply_normal_motion(count, operator, Motion::LineStart);
                return;
            }
            KeyCode::Char('^') => {
                self.apply_normal_motion(count, operator, Motion::FirstNonBlank);
                return;
            }
            KeyCode::Char('$') | KeyCode::End => {
                self.apply_normal_motion(count, operator, Motion::LineEnd);
                return;
            }
            KeyCode::Char('G') => {
                self.apply_normal_motion(
                    None,
                    operator,
                    Motion::FileEnd {
                        explicit_line: count,
                    },
                );
                return;
            }
            KeyCode::Char('%') => {
                self.apply_normal_motion(count, operator, Motion::MatchBracket);
                return;
            }
            KeyCode::PageDown => {
                self.apply_normal_motion(count, operator, Motion::PageDown);
                return;
            }
            KeyCode::PageUp => {
                self.apply_normal_motion(count, operator, Motion::PageUp);
                return;
            }
            KeyCode::Char('g') => {
                self.mode = Mode::Normal {
                    count,
                    operator,
                    pending: Some(PendingKey::G),
                };
                return;
            }
            KeyCode::Char('f') => {
                self.mode = Mode::Normal {
                    count,
                    operator,
                    pending: Some(PendingKey::Find(FindKind::Forward)),
                };
                return;
            }
            KeyCode::Char('F') => {
                self.mode = Mode::Normal {
                    count,
                    operator,
                    pending: Some(PendingKey::Find(FindKind::Backward)),
                };
                return;
            }
            KeyCode::Char('t') => {
                self.mode = Mode::Normal {
                    count,
                    operator,
                    pending: Some(PendingKey::Find(FindKind::TillForward)),
                };
                return;
            }
            KeyCode::Char('T') => {
                self.mode = Mode::Normal {
                    count,
                    operator,
                    pending: Some(PendingKey::Find(FindKind::TillBackward)),
                };
                return;
            }
            KeyCode::Char(';') => {
                if let Some((kind, ch)) = self.last_find {
                    self.apply_normal_motion(count, operator, Motion::FindChar { kind, ch });
                } else {
                    self.mode = Mode::normal();
                }
                return;
            }
            KeyCode::Char(',') => {
                if let Some((kind, ch)) = self.last_find {
                    self.apply_normal_motion(
                        count,
                        operator,
                        Motion::FindChar {
                            kind: kind.invert(),
                            ch,
                        },
                    );
                } else {
                    self.mode = Mode::normal();
                }
                return;
            }
            _ => {}
        }

        // If an operator was pending and the key wasn't a valid motion or doubled op, cancel.
        if operator.is_some() {
            self.mode = Mode::normal();
            return;
        }

        // Pure Normal-mode commands (no pending operator)
        let n = count.unwrap_or(1);
        match key.code {
            // Operators
            KeyCode::Char('d') => {
                self.mode = Mode::Normal {
                    count,
                    operator: Some(Operator::Delete),
                    pending: None,
                };
            }
            KeyCode::Char('c') => {
                self.mode = Mode::Normal {
                    count,
                    operator: Some(Operator::Change),
                    pending: None,
                };
            }
            KeyCode::Char('y') => {
                self.mode = Mode::Normal {
                    count,
                    operator: Some(Operator::Yank),
                    pending: None,
                };
            }
            KeyCode::Char('>') => {
                self.mode = Mode::Normal {
                    count,
                    operator: Some(Operator::Indent),
                    pending: None,
                };
            }
            KeyCode::Char('<') => {
                self.mode = Mode::Normal {
                    count,
                    operator: Some(Operator::Dedent),
                    pending: None,
                };
            }
            // Shortcuts equivalent to operator+$ / operator+line
            KeyCode::Char('D') => {
                self.apply_normal_motion(count, Some(Operator::Delete), Motion::LineEnd);
            }
            KeyCode::Char('C') => {
                self.apply_normal_motion(count, Some(Operator::Change), Motion::LineEnd);
            }
            KeyCode::Char('Y') => {
                let start_row = self.cursor.row;
                let end_row = (start_row + n - 1).min(self.buffer.line_count().saturating_sub(1));
                self.mode = Mode::normal();
                self.apply_linewise_operator(Operator::Yank, start_row, end_row);
            }
            // Enter Insert mode variants
            KeyCode::Char('i') => {
                self.enter_insert_mode();
            }
            KeyCode::Char('a') => {
                if self.buffer.line_len(self.cursor.row) > 0 {
                    self.cursor.col = (self.cursor.col + 1).min(self.buffer.line_len(self.cursor.row));
                }
                self.enter_insert_mode();
            }
            KeyCode::Char('I') => {
                self.cursor.col = first_non_blank_col(&self.buffer, self.cursor.row);
                self.enter_insert_mode();
            }
            KeyCode::Char('A') => {
                self.cursor.col = self.buffer.line_len(self.cursor.row);
                self.enter_insert_mode();
            }
            KeyCode::Char('o') => {
                self.buffer.begin_undo_group(self.cursor);
                let indent = if self.config.auto_indent {
                    self.buffer.line_indent(self.cursor.row)
                } else {
                    String::new()
                };
                let new_row = self
                    .buffer
                    .insert_lines_below(self.cursor.row, &indent, self.cursor);
                self.cursor = Position::new(new_row, indent.chars().count());
                self.desired_col = self.cursor.col;
                self.mode = Mode::Insert;
                self.status_message = None;
            }
            KeyCode::Char('O') => {
                self.buffer.begin_undo_group(self.cursor);
                let indent = if self.config.auto_indent {
                    self.buffer.line_indent(self.cursor.row)
                } else {
                    String::new()
                };
                let new_row = self
                    .buffer
                    .insert_lines_above(self.cursor.row, &indent, self.cursor);
                self.cursor = Position::new(new_row, indent.chars().count());
                self.desired_col = self.cursor.col;
                self.mode = Mode::Insert;
                self.status_message = None;
            }
            // Character edits
            KeyCode::Char('x') | KeyCode::Delete => {
                self.mode = Mode::normal();
                let line_len = self.buffer.line_len(self.cursor.row);
                if line_len > 0 && self.cursor.col < line_len {
                    let start = self.buffer.pos_to_char_idx(self.cursor);
                    let end = start + n.min(line_len - self.cursor.col);
                    let deleted = self.buffer.delete_char_range(start, end, self.cursor);
                    self.registers.set(deleted, RegisterKind::Charwise);
                    self.clamp_cursor();
                    self.desired_col = self.cursor.col;
                }
            }
            KeyCode::Char('X') => {
                self.mode = Mode::normal();
                if self.cursor.col > 0 {
                    let del_count = n.min(self.cursor.col);
                    let end = self.buffer.pos_to_char_idx(self.cursor);
                    let start = end - del_count;
                    let deleted = self.buffer.delete_char_range(start, end, self.cursor);
                    self.registers.set(deleted, RegisterKind::Charwise);
                    self.cursor.col -= del_count;
                    self.desired_col = self.cursor.col;
                }
            }
            KeyCode::Char('r') => {
                self.mode = Mode::Normal {
                    count,
                    operator: None,
                    pending: Some(PendingKey::Replace),
                };
            }
            KeyCode::Char('s') => {
                self.mode = Mode::normal();
                let line_len = self.buffer.line_len(self.cursor.row);
                self.buffer.begin_undo_group(self.cursor);
                if line_len > 0 && self.cursor.col < line_len {
                    let start = self.buffer.pos_to_char_idx(self.cursor);
                    let end = start + n.min(line_len - self.cursor.col);
                    let deleted = self.buffer.delete_char_range(start, end, self.cursor);
                    self.registers.set(deleted, RegisterKind::Charwise);
                }
                self.mode = Mode::Insert;
                self.status_message = None;
            }
            KeyCode::Char('J') => {
                self.mode = Mode::normal();
                self.join_lines(n);
            }
            // Paste
            KeyCode::Char('p') => {
                self.mode = Mode::normal();
                self.paste(false, n);
            }
            KeyCode::Char('P') => {
                self.mode = Mode::normal();
                self.paste(true, n);
            }
            // Undo
            KeyCode::Char('u') => {
                self.mode = Mode::normal();
                for _ in 0..n {
                    if !self.perform_undo() {
                        break;
                    }
                }
            }
            // Visual modes
            KeyCode::Char('v') => {
                self.mode = Mode::Visual {
                    kind: VisualKind::Char,
                    anchor: self.cursor,
                    count: None,
                    pending: None,
                };
                self.status_message = None;
            }
            KeyCode::Char('V') => {
                self.mode = Mode::Visual {
                    kind: VisualKind::Line,
                    anchor: self.cursor,
                    count: None,
                    pending: None,
                };
                self.status_message = None;
            }
            // Command & Search modes
            KeyCode::Char(':') => {
                self.mode = Mode::Command {
                    input: String::new(),
                };
                self.status_message = None;
            }
            KeyCode::Char('/') => {
                self.mode = Mode::Search {
                    direction: SearchDirection::Forward,
                    input: String::new(),
                };
                self.status_message = None;
            }
            KeyCode::Char('?') => {
                self.mode = Mode::Search {
                    direction: SearchDirection::Backward,
                    input: String::new(),
                };
                self.status_message = None;
            }
            KeyCode::Char('n') => {
                self.mode = Mode::normal();
                self.repeat_search(false);
            }
            KeyCode::Char('N') => {
                self.mode = Mode::normal();
                self.repeat_search(true);
            }
            _ => {
                self.mode = Mode::normal();
            }
        }
    }

    /// FoxVim's `ca` (Choose All): instantly selects the entire file in Visual Line mode.
    fn choose_all(&mut self) {
        let last_row = self.buffer.line_count().saturating_sub(1);
        let last_col = self.buffer.max_normal_col(last_row);
        self.cursor = Position::new(last_row, last_col);
        self.desired_col = last_col;
        self.mode = Mode::Visual {
            kind: VisualKind::Line,
            anchor: Position::new(0, 0),
            count: None,
            pending: None,
        };
        self.set_info(format!("Choose All: selected all {} line(s)", self.buffer.line_count()));
    }

    fn apply_normal_motion(
        &mut self,
        count: Option<usize>,
        operator: Option<Operator>,
        motion: Motion,
    ) {
        let n = count.unwrap_or(1);
        self.mode = Mode::normal();

        // Vim ergonomics: `cw` acts like `ce` when starting on a non-whitespace character.
        let effective_motion = match (operator, motion) {
            (Some(Operator::Change), Motion::WordForward)
                if self.buffer.char_at(self.cursor).is_some_and(|c| !c.is_whitespace()) =>
            {
                Motion::WordEnd
            }
            _ => motion,
        };

        let Some(res) = compute_motion(
            &self.buffer,
            self.cursor,
            self.desired_col,
            n,
            self.viewport_rows,
            effective_motion,
        ) else {
            return;
        };

        let Some(op) = operator else {
            self.cursor = res.target;
            if res.update_desired_col {
                self.desired_col = self.cursor.col;
            }
            return;
        };

        // Apply operator over the motion range.
        if res.kind == MotionKind::Linewise
            || matches!(op, Operator::Indent | Operator::Dedent)
        {
            let start_row = self.cursor.row.min(res.target.row);
            let end_row = self.cursor.row.max(res.target.row);
            self.apply_linewise_operator(op, start_row, end_row);
            return;
        }

        // Charwise operator range.
        let mut target = res.target;
        let mut kind = res.kind;

        // `dw` / `yw` at end of line should not eat the newline into the next line.
        if effective_motion == Motion::WordForward && target.row > self.cursor.row {
            target = Position::new(self.cursor.row, self.buffer.line_len(self.cursor.row));
            kind = MotionKind::CharExclusive;
        }

        let from_idx = self.buffer.pos_to_char_idx(self.cursor);
        let to_idx = self.buffer.pos_to_char_idx(target);

        let (start_idx, mut end_idx) = if from_idx <= to_idx {
            (from_idx, to_idx)
        } else {
            (to_idx, from_idx)
        };

        if kind == MotionKind::CharInclusive && end_idx < self.buffer.len_chars() {
            // Only include the target character if it's on the line (not past EOF / newline).
            if self.buffer.rope().char(end_idx) != '\n' {
                end_idx += 1;
            }
        }

        match op {
            Operator::Yank => {
                let text = self.buffer.slice_char_range(start_idx, end_idx);
                self.registers.set(text, RegisterKind::Charwise);
                self.cursor = self.buffer.char_idx_to_pos(start_idx);
                self.desired_col = self.cursor.col;
            }
            Operator::Delete => {
                let deleted = self.buffer.delete_char_range(start_idx, end_idx, self.cursor);
                self.registers.set(deleted, RegisterKind::Charwise);
                self.cursor = self.buffer.char_idx_to_pos(start_idx);
                self.clamp_cursor();
                self.desired_col = self.cursor.col;
            }
            Operator::Change => {
                self.buffer.begin_undo_group(self.cursor);
                let deleted = self.buffer.delete_char_range(start_idx, end_idx, self.cursor);
                self.registers.set(deleted, RegisterKind::Charwise);
                self.cursor = self.buffer.char_idx_to_pos(start_idx);
                self.desired_col = self.cursor.col;
                self.mode = Mode::Insert;
                self.status_message = None;
            }
            Operator::Indent | Operator::Dedent => unreachable!(),
        }
    }

    fn apply_linewise_operator(&mut self, op: Operator, start_row: usize, end_row: usize) {
        let last = self.buffer.line_count().saturating_sub(1);
        let s = start_row.min(last);
        let e = end_row.min(last);
        if s > e {
            return;
        }
        let line_count = e - s + 1;

        match op {
            Operator::Yank => {
                let text = self.buffer.get_lines_text(s, e);
                self.registers.set(text, RegisterKind::Linewise);
                self.cursor.row = s;
                self.clamp_cursor();
                self.set_info(format!("{line_count} line(s) yanked"));
            }
            Operator::Delete => {
                let deleted = self.buffer.delete_lines(s, e, self.cursor);
                self.registers.set(deleted, RegisterKind::Linewise);
                let target_row = s.min(self.buffer.line_count().saturating_sub(1));
                self.cursor = Position::new(target_row, first_non_blank_col(&self.buffer, target_row));
                self.desired_col = self.cursor.col;
            }
            Operator::Change => {
                self.buffer.begin_undo_group(self.cursor);
                let indent = if self.config.auto_indent {
                    self.buffer.line_indent(s)
                } else {
                    String::new()
                };
                let deleted = self.buffer.delete_lines(s, e, self.cursor);
                self.registers.set(deleted, RegisterKind::Linewise);

                // Ensure there is an empty (indented) line at `s` to type into.
                let new_row = if self.buffer.len_chars() == 0 && s == 0 {
                    if !indent.is_empty() {
                        self.buffer.insert_str(Position::new(0, 0), &indent);
                    }
                    0
                } else if s >= self.buffer.line_count() {
                    self.buffer
                        .insert_lines_below(self.buffer.line_count() - 1, &indent, self.cursor)
                } else {
                    self.buffer.insert_lines_above(s, &indent, self.cursor)
                };

                self.cursor = Position::new(new_row, indent.chars().count());
                self.desired_col = self.cursor.col;
                self.mode = Mode::Insert;
                self.status_message = None;
            }
            Operator::Indent => {
                self.indent_lines(s, e);
            }
            Operator::Dedent => {
                self.dedent_lines(s, e);
            }
        }
    }

    fn indent_lines(&mut self, start_row: usize, end_row: usize) {
        let indent_str = if self.config.expand_tab {
            " ".repeat(self.config.tab_stop)
        } else {
            "\t".to_string()
        };
        self.buffer.begin_undo_group(self.cursor);
        for row in start_row..=end_row {
            if self.buffer.line_len(row) > 0 {
                self.buffer.insert_str(Position::new(row, 0), &indent_str);
            }
        }
        self.cursor = Position::new(start_row, first_non_blank_col(&self.buffer, start_row));
        self.desired_col = self.cursor.col;
        self.buffer.end_undo_group(self.cursor);
    }

    fn dedent_lines(&mut self, start_row: usize, end_row: usize) {
        self.buffer.begin_undo_group(self.cursor);
        for row in start_row..=end_row {
            let line = self.buffer.line_string(row);
            let remove_chars = if line.starts_with('\t') {
                1
            } else {
                line.chars()
                    .take(self.config.tab_stop)
                    .take_while(|&c| c == ' ')
                    .count()
            };
            if remove_chars > 0 {
                let start_idx = self.buffer.pos_to_char_idx(Position::new(row, 0));
                self.buffer
                    .delete_char_range(start_idx, start_idx + remove_chars, self.cursor);
            }
        }
        self.cursor = Position::new(start_row, first_non_blank_col(&self.buffer, start_row));
        self.desired_col = self.cursor.col;
        self.buffer.end_undo_group(self.cursor);
    }

    fn join_lines(&mut self, count: usize) {
        let joins = count.max(1);
        self.buffer.begin_undo_group(self.cursor);
        for _ in 0..joins {
            if self.cursor.row + 1 >= self.buffer.line_count() {
                break;
            }
            let cur_len = self.buffer.line_len(self.cursor.row);
            let next_line = self.buffer.line_string(self.cursor.row + 1);
            let leading_ws = next_line.chars().take_while(|c| c.is_whitespace()).count();
            let newline_idx = self.buffer.pos_to_char_idx(Position::new(self.cursor.row, cur_len));
            self.buffer
                .delete_char_range(newline_idx, newline_idx + 1 + leading_ws, self.cursor);

            let needs_space = cur_len > 0 && leading_ws < next_line.chars().count();
            if needs_space {
                self.buffer.insert_char(Position::new(self.cursor.row, cur_len), ' ');
                self.cursor.col = cur_len;
            } else {
                self.cursor.col = cur_len.saturating_sub(1);
            }
        }
        self.desired_col = self.cursor.col;
        self.buffer.end_undo_group(self.cursor);
    }

    fn paste(&mut self, before: bool, count: usize) {
        let Some(reg) = self.registers.get().cloned() else {
            return;
        };
        let n = count.max(1);
        self.buffer.begin_undo_group(self.cursor);

        match reg.kind {
            RegisterKind::Linewise => {
                let repeated = std::iter::repeat(reg.text.as_str())
                    .take(n)
                    .collect::<Vec<_>>()
                    .join("\n");
                let new_row = if before {
                    self.buffer
                        .insert_lines_above(self.cursor.row, &repeated, self.cursor)
                } else {
                    self.buffer
                        .insert_lines_below(self.cursor.row, &repeated, self.cursor)
                };
                self.cursor = Position::new(new_row, first_non_blank_col(&self.buffer, new_row));
                self.desired_col = self.cursor.col;
            }
            RegisterKind::Charwise => {
                let repeated = reg.text.repeat(n);
                let line_len = self.buffer.line_len(self.cursor.row);
                let insert_col = if before || line_len == 0 {
                    self.cursor.col.min(line_len)
                } else {
                    (self.cursor.col + 1).min(line_len)
                };
                let insert_pos = Position::new(self.cursor.row, insert_col);
                let end_pos = self.buffer.insert_str(insert_pos, &repeated);
                let end_idx = self.buffer.pos_to_char_idx(end_pos);
                self.cursor = if end_idx > 0 && !repeated.is_empty() {
                    self.buffer.char_idx_to_pos(end_idx - 1)
                } else {
                    end_pos
                };
                self.clamp_cursor();
                self.desired_col = self.cursor.col;
            }
        }

        self.buffer.end_undo_group(self.cursor);
    }

    fn perform_undo(&mut self) -> bool {
        if let Some(pos) = self.buffer.undo() {
            self.cursor = pos;
            self.clamp_cursor();
            self.desired_col = self.cursor.col;
            self.set_info("Undid change");
            true
        } else {
            self.set_info("Already at oldest change");
            false
        }
    }

    fn perform_redo(&mut self) -> bool {
        if let Some(pos) = self.buffer.redo() {
            self.cursor = pos;
            self.clamp_cursor();
            self.desired_col = self.cursor.col;
            self.set_info("Redid change");
            true
        } else {
            self.set_info("Already at newest change");
            false
        }
    }

    // -------------------------------------------------------------------------
    // Insert Mode
    // -------------------------------------------------------------------------

    fn enter_insert_mode(&mut self) {
        self.buffer.begin_undo_group(self.cursor);
        self.mode = Mode::Insert;
        self.status_message = None;
    }

    fn handle_insert_key(&mut self, key: KeyEvent) {
        if key.code == KeyCode::Esc
            || (key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c'))
        {
            if self.cursor.col > 0 {
                self.cursor.col -= 1;
            }
            self.mode = Mode::normal();
            self.clamp_cursor();
            self.desired_col = self.cursor.col;
            self.buffer.end_undo_group(self.cursor);
            return;
        }

        match key.code {
            KeyCode::Char(ch) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.cursor = self.buffer.insert_char(self.cursor, ch);
                self.desired_col = self.cursor.col;
            }
            KeyCode::Enter => {
                let indent = if self.config.auto_indent {
                    self.buffer.line_indent(self.cursor.row)
                } else {
                    String::new()
                };
                let mut text = String::with_capacity(1 + indent.len());
                text.push('\n');
                text.push_str(&indent);
                self.cursor = self.buffer.insert_str(self.cursor, &text);
                self.desired_col = self.cursor.col;
            }
            KeyCode::Tab => {
                let text = if self.config.expand_tab {
                    " ".repeat(self.config.tab_stop)
                } else {
                    "\t".to_string()
                };
                self.cursor = self.buffer.insert_str(self.cursor, &text);
                self.desired_col = self.cursor.col;
            }
            KeyCode::Backspace => {
                let idx = self.buffer.pos_to_char_idx(self.cursor);
                if idx > 0 {
                    self.buffer.delete_char_range(idx - 1, idx, self.cursor);
                    self.cursor = self.buffer.char_idx_to_pos(idx - 1);
                    self.desired_col = self.cursor.col;
                }
            }
            KeyCode::Delete => {
                let idx = self.buffer.pos_to_char_idx(self.cursor);
                if idx < self.buffer.len_chars() {
                    self.buffer.delete_char_range(idx, idx + 1, self.cursor);
                }
            }
            KeyCode::Left => {
                if self.cursor.col > 0 {
                    self.cursor.col -= 1;
                } else if self.cursor.row > 0 {
                    self.cursor.row -= 1;
                    self.cursor.col = self.buffer.line_len(self.cursor.row);
                }
                self.desired_col = self.cursor.col;
            }
            KeyCode::Right => {
                let line_len = self.buffer.line_len(self.cursor.row);
                if self.cursor.col < line_len {
                    self.cursor.col += 1;
                } else if self.cursor.row + 1 < self.buffer.line_count() {
                    self.cursor.row += 1;
                    self.cursor.col = 0;
                }
                self.desired_col = self.cursor.col;
            }
            KeyCode::Up => {
                if self.cursor.row > 0 {
                    self.cursor.row -= 1;
                    self.cursor.col = self.desired_col.min(self.buffer.line_len(self.cursor.row));
                }
            }
            KeyCode::Down => {
                if self.cursor.row + 1 < self.buffer.line_count() {
                    self.cursor.row += 1;
                    self.cursor.col = self.desired_col.min(self.buffer.line_len(self.cursor.row));
                }
            }
            KeyCode::Home => {
                self.cursor.col = 0;
                self.desired_col = 0;
            }
            KeyCode::End => {
                self.cursor.col = self.buffer.line_len(self.cursor.row);
                self.desired_col = self.cursor.col;
            }
            _ => {}
        }
    }

    // -------------------------------------------------------------------------
    // Visual & Visual Line Mode
    // -------------------------------------------------------------------------

    fn handle_visual_key(
        &mut self,
        key: KeyEvent,
        kind: VisualKind,
        anchor: Position,
        count: Option<usize>,
        pending: Option<PendingKey>,
    ) {
        if key.code == KeyCode::Esc
            || (key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c'))
        {
            self.mode = Mode::normal();
            self.status_message = None;
            return;
        }

        if let Some(p) = pending {
            match (p, key.code) {
                (PendingKey::G, KeyCode::Char('g')) => {
                    self.apply_visual_motion(kind, anchor, count, Motion::FileStart);
                }
                (PendingKey::Find(fk), KeyCode::Char(ch)) => {
                    self.last_find = Some((fk, ch));
                    self.apply_visual_motion(
                        kind,
                        anchor,
                        count,
                        Motion::FindChar { kind: fk, ch },
                    );
                }
                _ => {
                    self.mode = Mode::Visual {
                        kind,
                        anchor,
                        count: None,
                        pending: None,
                    };
                }
            }
            return;
        }

        if key.modifiers.contains(KeyModifiers::CONTROL) {
            match key.code {
                KeyCode::Char('d') => {
                    self.apply_visual_motion(kind, anchor, count, Motion::HalfPageDown);
                    return;
                }
                KeyCode::Char('u') => {
                    self.apply_visual_motion(kind, anchor, count, Motion::HalfPageUp);
                    return;
                }
                KeyCode::Char('f') => {
                    self.apply_visual_motion(kind, anchor, count, Motion::PageDown);
                    return;
                }
                KeyCode::Char('b') => {
                    self.apply_visual_motion(kind, anchor, count, Motion::PageUp);
                    return;
                }
                _ => {}
            }
        }

        // Count prefix inside Visual mode
        if let KeyCode::Char(ch @ '0'..='9') = key.code {
            let digit = (ch as u8 - b'0') as usize;
            if digit != 0 || count.is_some() {
                let next = count.unwrap_or(0).saturating_mul(10).saturating_add(digit);
                self.mode = Mode::Visual {
                    kind,
                    anchor,
                    count: Some(next.min(100_000)),
                    pending: None,
                };
                return;
            }
        }

        match key.code {
            KeyCode::Char('v') => {
                if kind == VisualKind::Char {
                    self.mode = Mode::normal();
                } else {
                    self.mode = Mode::Visual {
                        kind: VisualKind::Char,
                        anchor,
                        count: None,
                        pending: None,
                    };
                }
            }
            KeyCode::Char('V') => {
                if kind == VisualKind::Line {
                    self.mode = Mode::normal();
                } else {
                    self.mode = Mode::Visual {
                        kind: VisualKind::Line,
                        anchor,
                        count: None,
                        pending: None,
                    };
                }
            }
            KeyCode::Char('o') => {
                let old_cursor = self.cursor;
                self.cursor = anchor;
                self.desired_col = self.cursor.col;
                self.mode = Mode::Visual {
                    kind,
                    anchor: old_cursor,
                    count: None,
                    pending: None,
                };
            }
            // Motions
            KeyCode::Char('h') | KeyCode::Left => {
                self.apply_visual_motion(kind, anchor, count, Motion::Left);
            }
            KeyCode::Char('l') | KeyCode::Right => {
                self.apply_visual_motion(kind, anchor, count, Motion::Right);
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.apply_visual_motion(kind, anchor, count, Motion::Up);
            }
            KeyCode::Char('j') | KeyCode::Down => {
                self.apply_visual_motion(kind, anchor, count, Motion::Down);
            }
            KeyCode::Char('w') => {
                self.apply_visual_motion(kind, anchor, count, Motion::WordForward);
            }
            KeyCode::Char('b') => {
                self.apply_visual_motion(kind, anchor, count, Motion::WordBackward);
            }
            KeyCode::Char('e') => {
                self.apply_visual_motion(kind, anchor, count, Motion::WordEnd);
            }
            KeyCode::Char('0') | KeyCode::Home => {
                self.apply_visual_motion(kind, anchor, count, Motion::LineStart);
            }
            KeyCode::Char('^') => {
                self.apply_visual_motion(kind, anchor, count, Motion::FirstNonBlank);
            }
            KeyCode::Char('$') | KeyCode::End => {
                self.apply_visual_motion(kind, anchor, count, Motion::LineEnd);
            }
            KeyCode::Char('G') => {
                self.apply_visual_motion(
                    kind,
                    anchor,
                    None,
                    Motion::FileEnd {
                        explicit_line: count,
                    },
                );
            }
            KeyCode::Char('%') => {
                self.apply_visual_motion(kind, anchor, count, Motion::MatchBracket);
            }
            KeyCode::Char('g') => {
                self.mode = Mode::Visual {
                    kind,
                    anchor,
                    count,
                    pending: Some(PendingKey::G),
                };
            }
            KeyCode::Char('f') => {
                self.mode = Mode::Visual {
                    kind,
                    anchor,
                    count,
                    pending: Some(PendingKey::Find(FindKind::Forward)),
                };
            }
            KeyCode::Char('F') => {
                self.mode = Mode::Visual {
                    kind,
                    anchor,
                    count,
                    pending: Some(PendingKey::Find(FindKind::Backward)),
                };
            }
            KeyCode::Char('t') => {
                self.mode = Mode::Visual {
                    kind,
                    anchor,
                    count,
                    pending: Some(PendingKey::Find(FindKind::TillForward)),
                };
            }
            KeyCode::Char('T') => {
                self.mode = Mode::Visual {
                    kind,
                    anchor,
                    count,
                    pending: Some(PendingKey::Find(FindKind::TillBackward)),
                };
            }
            // Visual actions
            KeyCode::Char('d') | KeyCode::Char('x') | KeyCode::Delete => {
                self.apply_visual_operator(kind, anchor, Operator::Delete);
            }
            KeyCode::Char('c') | KeyCode::Char('s') => {
                self.apply_visual_operator(kind, anchor, Operator::Change);
            }
            KeyCode::Char('y') => {
                self.apply_visual_operator(kind, anchor, Operator::Yank);
            }
            KeyCode::Char('>') => {
                self.apply_visual_operator(kind, anchor, Operator::Indent);
            }
            KeyCode::Char('<') => {
                self.apply_visual_operator(kind, anchor, Operator::Dedent);
            }
            _ => {}
        }
    }

    fn apply_visual_motion(
        &mut self,
        kind: VisualKind,
        anchor: Position,
        count: Option<usize>,
        motion: Motion,
    ) {
        if let Some(res) = compute_motion(
            &self.buffer,
            self.cursor,
            self.desired_col,
            count.unwrap_or(1),
            self.viewport_rows,
            motion,
        ) {
            self.cursor = res.target;
            if res.update_desired_col {
                self.desired_col = self.cursor.col;
            }
        }
        self.mode = Mode::Visual {
            kind,
            anchor,
            count: None,
            pending: None,
        };
    }

    fn apply_visual_operator(&mut self, kind: VisualKind, anchor: Position, op: Operator) {
        let (start, end) = if anchor <= self.cursor {
            (anchor, self.cursor)
        } else {
            (self.cursor, anchor)
        };
        self.mode = Mode::normal();

        if kind == VisualKind::Line || matches!(op, Operator::Indent | Operator::Dedent) {
            self.apply_linewise_operator(op, start.row, end.row);
            return;
        }

        // Charwise visual selection (both endpoints inclusive)
        let start_idx = self.buffer.pos_to_char_idx(start);
        let mut end_idx = self.buffer.pos_to_char_idx(end);
        if end_idx < self.buffer.len_chars() && self.buffer.rope().char(end_idx) != '\n' {
            end_idx += 1;
        }

        match op {
            Operator::Yank => {
                let text = self.buffer.slice_char_range(start_idx, end_idx);
                let chars = text.chars().count();
                self.registers.set(text, RegisterKind::Charwise);
                self.cursor = start;
                self.desired_col = start.col;
                self.set_info(format!("{chars} char(s) yanked"));
            }
            Operator::Delete => {
                let deleted = self.buffer.delete_char_range(start_idx, end_idx, self.cursor);
                self.registers.set(deleted, RegisterKind::Charwise);
                self.cursor = self.buffer.char_idx_to_pos(start_idx);
                self.clamp_cursor();
                self.desired_col = self.cursor.col;
            }
            Operator::Change => {
                self.buffer.begin_undo_group(self.cursor);
                let deleted = self.buffer.delete_char_range(start_idx, end_idx, self.cursor);
                self.registers.set(deleted, RegisterKind::Charwise);
                self.cursor = self.buffer.char_idx_to_pos(start_idx);
                self.desired_col = self.cursor.col;
                self.mode = Mode::Insert;
                self.status_message = None;
            }
            Operator::Indent | Operator::Dedent => unreachable!(),
        }
    }

    // -------------------------------------------------------------------------
    // Command Mode (`:`)
    // -------------------------------------------------------------------------

    fn handle_command_key(&mut self, key: KeyEvent, mut input: String) {
        match key.code {
            KeyCode::Esc => {
                self.mode = Mode::normal();
            }
            KeyCode::Backspace => {
                if input.pop().is_none() {
                    self.mode = Mode::normal();
                } else {
                    self.mode = Mode::Command { input };
                }
            }
            KeyCode::Enter => {
                self.mode = Mode::normal();
                self.execute_command(&input);
            }
            KeyCode::Char(ch) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                input.push(ch);
                self.mode = Mode::Command { input };
            }
            _ => {}
        }
    }

    pub fn execute_command(&mut self, raw: &str) {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return;
        }

        // Numeric command: `:<line>` jumps to 1-based line number.
        if let Ok(line_1based) = trimmed.parse::<usize>() {
            let last = self.buffer.line_count().saturating_sub(1);
            let row = line_1based.saturating_sub(1).min(last);
            self.cursor = Position::new(row, first_non_blank_col(&self.buffer, row));
            self.desired_col = self.cursor.col;
            return;
        }

        let mut parts = trimmed.splitn(2, char::is_whitespace);
        let cmd = parts.next().unwrap_or("");
        let arg = parts.next().map(str::trim).filter(|s| !s.is_empty());

        match cmd {
            "w" | "write" => {
                let target = arg.map(PathBuf::from);
                match self.buffer.save(target) {
                    Ok(path) => {
                        self.set_info(format!(
                            "\"{}\" {}L written",
                            path.display(),
                            self.buffer.line_count()
                        ));
                    }
                    Err(e) => self.set_error(format!("Write failed: {e}")),
                }
            }
            "q" | "quit" => {
                if self.buffer.is_dirty() {
                    self.set_error("No write since last change (add ! to override)");
                } else {
                    self.should_quit = true;
                }
            }
            "q!" | "quit!" => {
                self.should_quit = true;
            }
            "wq" | "x" => {
                let target = arg.map(PathBuf::from);
                match self.buffer.save(target) {
                    Ok(_) => self.should_quit = true,
                    Err(e) => self.set_error(format!("Write failed: {e}")),
                }
            }
            "e" | "edit" | "e!" | "edit!" => {
                let force = cmd.ends_with('!');
                if !force && self.buffer.is_dirty() {
                    self.set_error("No write since last change (add ! to override)");
                    return;
                }
                let Some(path_str) = arg else {
                    self.set_error("Usage: :e <filename>");
                    return;
                };
                match Buffer::from_file(path_str) {
                    Ok(buf) => {
                        let lines = buf.line_count();
                        self.buffer = buf;
                        self.show_welcome = false;
                        self.cursor = Position::new(0, 0);
                        self.desired_col = 0;
                        self.scroll_row = 0;
                        self.scroll_col = 0;
                        self.set_info(format!("\"{path_str}\" {lines}L"));
                    }
                    Err(e) => self.set_error(format!("Cannot open \"{path_str}\": {e}")),
                }
            }
            "set" => match self.config.apply_set_option(arg.unwrap_or("")) {
                Ok((msg, changed)) => {
                    if changed {
                        self.auto_save_config(&msg);
                    } else {
                        self.set_info(msg);
                    }
                }
                Err(err) => self.set_error(err),
            },
            "config" => {
                self.execute_config_command(arg);
            }
            "noh" | "nohlsearch" => {
                self.highlight_search = false;
                self.status_message = None;
            }
            "theme" | "colorscheme" | "colo" => {
                self.execute_theme_command(arg);
            }
            "welcome" | "intro" => {
                self.show_welcome = true;
                self.set_info("Welcome to FoxVim!");
            }
            "help" | "h" => {
                self.set_info(
                    "FoxVim: ca=ChooseAll | :theme <name|next|prev|list> | :w :q :wq :set rnu",
                );
            }
            "lua" => {
                self.set_info("Lua scripting (`init.lua` & `:lua`) is scheduled for Stage 2");
            }
            _ => {
                self.set_error(format!("Not an editor command: {trimmed}"));
            }
        }
    }

    // -------------------------------------------------------------------------
    // Search Mode (`/` and `?`)
    // -------------------------------------------------------------------------

    fn handle_search_key(&mut self, key: KeyEvent, direction: SearchDirection, mut input: String) {
        match key.code {
            KeyCode::Esc => {
                self.mode = Mode::normal();
            }
            KeyCode::Backspace => {
                if input.pop().is_none() {
                    self.mode = Mode::normal();
                } else {
                    self.mode = Mode::Search { direction, input };
                }
            }
            KeyCode::Enter => {
                self.mode = Mode::normal();
                if !input.is_empty() {
                    self.last_search = Some((input.clone(), direction));
                    self.highlight_search = true;
                    self.run_search(&input, direction);
                }
            }
            KeyCode::Char(ch) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                input.push(ch);
                self.mode = Mode::Search { direction, input };
            }
            _ => {}
        }
    }

    fn run_search(&mut self, query: &str, direction: SearchDirection) {
        if let Some((pos, wrapped)) =
            self.buffer
                .find_next(self.cursor, query, direction, self.config.ignore_case)
        {
            self.cursor = pos;
            self.desired_col = pos.col;
            if wrapped {
                let msg = match direction {
                    SearchDirection::Forward => "Search hit BOTTOM, continuing at TOP",
                    SearchDirection::Backward => "Search hit TOP, continuing at BOTTOM",
                };
                self.set_info(msg);
            } else {
                self.status_message = None;
            }
        } else {
            self.set_error(format!("Pattern not found: {query}"));
        }
    }

    fn repeat_search(&mut self, reverse: bool) {
        let Some((query, orig_dir)) = self.last_search.clone() else {
            self.set_error("No previous search pattern");
            return;
        };
        let dir = if reverse {
            match orig_dir {
                SearchDirection::Forward => SearchDirection::Backward,
                SearchDirection::Backward => SearchDirection::Forward,
            }
        } else {
            orig_dir
        };
        self.highlight_search = true;
        self.run_search(&query, dir);
    }

    fn execute_theme_command(&mut self, arg: Option<&str>) {
        let Some(name) = arg else {
            self.set_info(format!(
                "Theme: {} — use :theme <name|next|prev|list>",
                self.config.theme.name
            ));
            return;
        };

        match name.trim().to_lowercase().as_str() {
            "list" | "ls" => {
                self.set_info(format!("Themes: {}", Theme::list_names().join(", ")));
            }
            "next" => {
                self.config.theme = self.config.theme.next();
                let name = self.config.theme.name;
                self.auto_save_config(&format!("Theme: {name}"));
            }
            "prev" | "previous" => {
                self.config.theme = self.config.theme.prev();
                let name = self.config.theme.name;
                self.auto_save_config(&format!("Theme: {name}"));
            }
            _ => match Theme::by_name(name) {
                Some(t) => {
                    self.config.theme = t;
                    self.auto_save_config(&format!("Theme switched to: {}", t.name));
                }
                None => {
                    self.set_error(format!(
                        "Unknown theme \"{name}\" — try :theme list"
                    ));
                }
            },
        }
    }

    fn auto_save_config(&mut self, base_msg: &str) {
        if !self.persist_config {
            self.set_info(base_msg);
            return;
        }
        match self.config.save() {
            Ok(_) => self.set_info(format!("{base_msg} (saved)")),
            Err(e) => self.set_error(format!("{base_msg} — failed to save config: {e}")),
        }
    }

    fn execute_config_command(&mut self, arg: Option<&str>) {
        match arg.map(|s| s.trim().to_lowercase()).as_deref() {
            Some("save") => match self.config.save() {
                Ok(path) => self.set_info(format!("Config saved to {}", path.display())),
                Err(e) => self.set_error(format!("Failed to save config: {e}")),
            },
            Some("edit") => {
                if self.buffer.is_dirty() {
                    self.set_error("No write since last change (save current file first)");
                    return;
                }
                let _ = self.config.save();
                let Some(path) = Config::default_path() else {
                    self.set_error("Could not locate config path");
                    return;
                };
                match Buffer::from_file(&path) {
                    Ok(buf) => {
                        self.buffer = buf;
                        self.show_welcome = false;
                        self.cursor = Position::new(0, 0);
                        self.desired_col = 0;
                        self.scroll_row = 0;
                        self.scroll_col = 0;
                        self.set_info(format!("Editing {}", path.display()));
                    }
                    Err(e) => self.set_error(format!("Cannot open config: {e}")),
                }
            }
            _ => match Config::default_path() {
                Some(path) => self.set_info(format!(
                    "Config: {} — use :config save | :config edit",
                    path.display()
                )),
                None => self.set_error("Config path unavailable (HOME unset)"),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn ctrl(ch: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(ch), KeyModifiers::CONTROL)
    }

    fn type_keys(ed: &mut Editor, keys: &str) {
        for ch in keys.chars() {
            ed.handle_key(key(KeyCode::Char(ch)));
        }
    }

    #[test]
    fn choose_all_ca_selects_and_deletes_whole_file() {
        let buf = Buffer::from_str("first line\nsecond line\nthird line");
        let mut ed = Editor::new(buf, 80, 24);

        // Press `ca` -> Choose All
        type_keys(&mut ed, "ca");
        assert_eq!(
            ed.visual_selection_bounds(),
            Some((VisualKind::Line, Position::new(0, 0), Position::new(2, 9)))
        );

        // Press `y` -> yanks entire file and returns to Normal mode
        type_keys(&mut ed, "y");
        assert!(matches!(ed.mode, Mode::Normal { .. }));
        assert_eq!(
            ed.registers.get().unwrap().text,
            "first line\nsecond line\nthird line"
        );

        // Press `ca` then `d` -> deletes entire file!
        type_keys(&mut ed, "cad");
        assert_eq!(ed.buffer.line_count(), 1);
        assert_eq!(ed.buffer.line_string(0), "");

        // Press `u` -> restores entire file!
        type_keys(&mut ed, "u");
        assert_eq!(ed.buffer.line_count(), 3);
        assert_eq!(ed.buffer.line_string(2), "third line");
    }

    #[test]
    fn choose_all_ca_then_c_replaces_entire_file() {
        let buf = Buffer::from_str("old 1\nold 2");
        let mut ed = Editor::new(buf, 80, 24);

        type_keys(&mut ed, "cac");
        assert_eq!(ed.mode, Mode::Insert);
        type_keys(&mut ed, "fresh start");
        ed.handle_key(key(KeyCode::Esc));

        assert_eq!(ed.buffer.line_count(), 1);
        assert_eq!(ed.buffer.line_string(0), "fresh start");
    }

    #[test]
    fn operators_motions_and_undo_redo() {
        let buf = Buffer::from_str("hello world foo\nsecond line\nthird line");
        let mut ed = Editor::new(buf, 80, 24);

        // `dw` deletes "hello "
        type_keys(&mut ed, "dw");
        assert_eq!(ed.buffer.line_string(0), "world foo");

        // `cw` replaces "world" with "FoxVim"
        type_keys(&mut ed, "cwFoxVim");
        ed.handle_key(key(KeyCode::Esc));
        assert_eq!(ed.buffer.line_string(0), "FoxVim foo");

        // `2dd` deletes lines 0 and 1
        type_keys(&mut ed, "2dd");
        assert_eq!(ed.buffer.line_count(), 1);
        assert_eq!(ed.buffer.line_string(0), "third line");

        // `p` pastes the 2 deleted lines below
        type_keys(&mut ed, "p");
        assert_eq!(ed.buffer.line_count(), 3);
        assert_eq!(ed.buffer.line_string(1), "FoxVim foo");
        assert_eq!(ed.buffer.line_string(2), "second line");

        // Undo paste and redo paste
        type_keys(&mut ed, "u");
        assert_eq!(ed.buffer.line_count(), 1);
        ed.handle_key(ctrl('r'));
        assert_eq!(ed.buffer.line_count(), 3);
    }

    #[test]
    fn search_and_ex_commands() {
        let buf = Buffer::from_str("alpha\nbeta\ngamma\nbeta");
        let mut ed = Editor::new(buf, 80, 24);

        // Search `/beta<Enter>`
        type_keys(&mut ed, "/beta");
        ed.handle_key(key(KeyCode::Enter));
        assert_eq!(ed.cursor, Position::new(1, 0));

        // Next match `n`
        type_keys(&mut ed, "n");
        assert_eq!(ed.cursor, Position::new(3, 0));

        // Command `:set rnu`
        type_keys(&mut ed, ":set rnu");
        ed.handle_key(key(KeyCode::Enter));
        assert!(ed.config.relative_number);

        // `:2` jumps to line 2 (index 1)
        type_keys(&mut ed, ":2");
        ed.handle_key(key(KeyCode::Enter));
        assert_eq!(ed.cursor.row, 1);

        // `:q` succeeds because buffer is clean
        type_keys(&mut ed, ":q");
        ed.handle_key(key(KeyCode::Enter));
        assert!(ed.should_quit);
    }

    #[test]
    fn ukrainian_utf8_insert_visual_and_indent() {
        let buf = Buffer::from_str("Привіт світ\nДругий рядок");
        let mut ed = Editor::new(buf, 80, 24);

        // Move to 'с' in "світ" via `w` and select word in Visual Char mode (`ve`) then delete
        type_keys(&mut ed, "wved");
        assert_eq!(ed.buffer.line_string(0), "Привіт ");

        // Append Ukrainian text in Insert mode
        type_keys(&mut ed, "aFoxVim!");
        ed.handle_key(key(KeyCode::Esc));
        assert_eq!(ed.buffer.line_string(0), "Привіт FoxVim!");

        // Indent entire file with `ca>` and dedent back with `ca<`
        type_keys(&mut ed, "ca>");
        assert_eq!(ed.buffer.line_string(0), "    Привіт FoxVim!");
        assert_eq!(ed.buffer.line_string(1), "    Другий рядок");

        type_keys(&mut ed, "ca<");
        assert_eq!(ed.buffer.line_string(0), "Привіт FoxVim!");
        assert_eq!(ed.buffer.line_string(1), "Другий рядок");
    }

    #[test]
    fn find_char_repeat_and_join_lines() {
        let buf = Buffer::from_str("abc, def, ghi\n    next");
        let mut ed = Editor::new(buf, 80, 24);

        // `f,` jumps to first comma (col 3), `;` jumps to second comma (col 8)
        type_keys(&mut ed, "f,");
        assert_eq!(ed.cursor, Position::new(0, 3));
        type_keys(&mut ed, ";");
        assert_eq!(ed.cursor, Position::new(0, 8));

        // `J` joins line 0 and line 1 with a single space
        type_keys(&mut ed, "J");
        assert_eq!(ed.buffer.line_count(), 1);
        assert_eq!(ed.buffer.line_string(0), "abc, def, ghi next");
    }

    #[test]
    fn theme_command_switches_and_cycles_themes() {
        let mut ed = Editor::new(Buffer::from_str("hello"), 80, 24);
        assert_eq!(ed.config.theme.name, "foxvim");

        ed.execute_command("theme everforest hard");
        assert_eq!(ed.config.theme.name, "everforest-hard");

        ed.execute_command("theme catppuccin mocha");
        assert_eq!(ed.config.theme.name, "catppuccin-mocha");

        ed.execute_command("theme gruvbox");
        assert_eq!(ed.config.theme.name, "gruvbox-dark");

        ed.execute_command("theme next");
        assert_eq!(ed.config.theme.name, "gruvbox-hard");

        ed.execute_command("theme prev");
        assert_eq!(ed.config.theme.name, "gruvbox-dark");
    }

    #[test]
    fn welcome_screen_persists_on_theme_switch_and_dismisses_on_insert() {
        let mut ed = Editor::new(Buffer::new(), 80, 24);
        ed.show_welcome = true;

        // Switching themes keeps welcome screen active for live preview
        ed.execute_command("theme catppuccin mocha");
        assert!(ed.show_welcome);

        // Entering Insert mode dismisses welcome screen automatically
        type_keys(&mut ed, "i");
        assert!(!ed.show_welcome);
        assert_eq!(ed.mode, Mode::Insert);
    }
}
