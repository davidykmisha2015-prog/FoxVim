use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ropey::Rope;

use crate::mode::{Position, SearchDirection};

#[derive(Debug, Clone)]
struct EditOp {
    char_idx: usize,
    deleted: String,
    inserted: String,
}

#[derive(Debug, Clone)]
struct UndoGroup {
    ops: Vec<EditOp>,
    cursor_before: Position,
    cursor_after: Position,
}

/// Text buffer backed by `ropey::Rope`.
///
/// Invariant: The rope never stores a trailing `\n` at EOF. Instead, `trailing_newline`
/// tracks whether the file on disk should end with a newline. That keeps `line_count()`
/// exact (never a phantom empty line at EOF).
#[derive(Debug, Clone)]
pub struct Buffer {
    rope: Rope,
    path: Option<PathBuf>,
    trailing_newline: bool,
    undo_stack: Vec<UndoGroup>,
    redo_stack: Vec<UndoGroup>,
    active_group: Option<UndoGroup>,
    saved_undo_depth: Option<usize>,
}

impl Default for Buffer {
    fn default() -> Self {
        Self::new()
    }
}

impl Buffer {
    pub fn new() -> Self {
        Self {
            rope: Rope::new(),
            path: None,
            trailing_newline: true,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            active_group: None,
            saved_undo_depth: Some(0),
        }
    }

    pub fn from_str(text: &str) -> Self {
        let normalized = text.replace("\r\n", "\n");
        let (body, trailing_newline) = match normalized.strip_suffix('\n') {
            Some(stripped) => (stripped, true),
            None => (normalized.as_str(), text.is_empty()),
        };
        Self {
            rope: Rope::from_str(body),
            path: None,
            trailing_newline,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            active_group: None,
            saved_undo_depth: Some(0),
        }
    }

    pub fn from_file(path: impl AsRef<Path>) -> io::Result<Self> {
        let path_buf = path.as_ref().to_path_buf();
        let mut buf = match fs::read_to_string(&path_buf) {
            Ok(content) => Self::from_str(&content),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Self::new(),
            Err(e) => return Err(e),
        };
        buf.path = Some(path_buf);
        buf.saved_undo_depth = Some(0);
        Ok(buf)
    }

    pub fn save(&mut self, override_path: Option<PathBuf>) -> io::Result<PathBuf> {
        let target = match override_path {
            Some(p) => {
                self.path = Some(p.clone());
                p
            }
            None => self.path.clone().ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidInput, "No file name")
            })?,
        };

        let mut content = self.rope.to_string();
        if self.trailing_newline && !content.is_empty() {
            content.push('\n');
        }
        fs::write(&target, content)?;
        self.saved_undo_depth = Some(self.undo_stack.len());
        Ok(target)
    }

    pub fn display_name(&self) -> String {
        match &self.path {
            Some(p) => p.display().to_string(),
            None => "[No Name]".to_string(),
        }
    }

    pub fn is_dirty(&self) -> bool {
        if self
            .active_group
            .as_ref()
            .is_some_and(|g| !g.ops.is_empty())
        {
            return true;
        }
        self.saved_undo_depth != Some(self.undo_stack.len())
    }

    pub fn rope(&self) -> &Rope {
        &self.rope
    }

    pub fn len_chars(&self) -> usize {
        self.rope.len_chars()
    }

    pub fn line_count(&self) -> usize {
        self.rope.len_lines().max(1)
    }

    /// Returns the text of `row` without any trailing `\n`.
    pub fn line_string(&self, row: usize) -> String {
        if row >= self.line_count() {
            return String::new();
        }
        let slice = self.rope.line(row);
        let mut s = slice.to_string();
        if s.ends_with('\n') {
            s.pop();
        }
        s
    }

    /// Number of `char`s on `row` excluding trailing `\n`.
    pub fn line_len(&self, row: usize) -> usize {
        if row >= self.line_count() {
            return 0;
        }
        let slice = self.rope.line(row);
        let len = slice.len_chars();
        if len > 0 && slice.char(len - 1) == '\n' {
            len - 1
        } else {
            len
        }
    }

    pub fn char_at(&self, pos: Position) -> Option<char> {
        if pos.row >= self.line_count() || pos.col >= self.line_len(pos.row) {
            return None;
        }
        let idx = self.pos_to_char_idx(pos);
        Some(self.rope.char(idx))
    }

    pub fn pos_to_char_idx(&self, pos: Position) -> usize {
        let row = pos.row.min(self.line_count().saturating_sub(1));
        let col = pos.col.min(self.line_len(row));
        self.rope.line_to_char(row) + col
    }

    pub fn char_idx_to_pos(&self, char_idx: usize) -> Position {
        let idx = char_idx.min(self.rope.len_chars());
        let row = self.rope.char_to_line(idx);
        let col = idx.saturating_sub(self.rope.line_to_char(row));
        Position::new(row, col)
    }

    /// Maximum valid column in Normal/Visual mode for `row`.
    pub fn max_normal_col(&self, row: usize) -> usize {
        self.line_len(row).saturating_sub(1)
    }

    /// Leading whitespace of `row` (used for `autoindent`).
    pub fn line_indent(&self, row: usize) -> String {
        self.line_string(row)
            .chars()
            .take_while(|c| *c == ' ' || *c == '\t')
            .collect()
    }

    // -------------------------------------------------------------------------
    // Undo / Redo group management
    // -------------------------------------------------------------------------

    pub fn begin_undo_group(&mut self, cursor: Position) {
        if self.active_group.is_none() {
            self.active_group = Some(UndoGroup {
                ops: Vec::new(),
                cursor_before: cursor,
                cursor_after: cursor,
            });
        }
    }

    pub fn end_undo_group(&mut self, cursor: Position) {
        if let Some(mut group) = self.active_group.take() {
            if !group.ops.is_empty() {
                group.cursor_after = cursor;
                self.push_undo_group(group);
            }
        }
    }

    fn push_undo_group(&mut self, group: UndoGroup) {
        if let Some(saved) = self.saved_undo_depth {
            if self.undo_stack.len() < saved {
                self.saved_undo_depth = None;
            }
        }
        self.redo_stack.clear();
        self.undo_stack.push(group);
    }

    fn apply_edit(&mut self, char_idx: usize, delete_len: usize, insert_text: &str, cursor: Position) {
        let start = char_idx.min(self.rope.len_chars());
        let end = (start + delete_len).min(self.rope.len_chars());
        let deleted = if start < end {
            let s = self.rope.slice(start..end).to_string();
            self.rope.remove(start..end);
            s
        } else {
            String::new()
        };

        if !insert_text.is_empty() {
            self.rope.insert(start, insert_text);
        }

        if deleted.is_empty() && insert_text.is_empty() {
            return;
        }

        let op = EditOp {
            char_idx: start,
            deleted,
            inserted: insert_text.to_string(),
        };

        if let Some(group) = &mut self.active_group {
            group.ops.push(op);
            group.cursor_after = cursor;
        } else {
            self.push_undo_group(UndoGroup {
                ops: vec![op],
                cursor_before: cursor,
                cursor_after: cursor,
            });
        }
    }

    pub fn undo(&mut self) -> Option<Position> {
        // Close any lingering open group first.
        if let Some(group) = self.active_group.take() {
            if !group.ops.is_empty() {
                self.push_undo_group(group);
            }
        }

        let group = self.undo_stack.pop()?;
        for op in group.ops.iter().rev() {
            let ins_len = op.inserted.chars().count();
            if ins_len > 0 {
                let end = (op.char_idx + ins_len).min(self.rope.len_chars());
                self.rope.remove(op.char_idx..end);
            }
            if !op.deleted.is_empty() {
                let idx = op.char_idx.min(self.rope.len_chars());
                self.rope.insert(idx, &op.deleted);
            }
        }
        let cursor = group.cursor_before;
        self.redo_stack.push(group);
        Some(cursor)
    }

    pub fn redo(&mut self) -> Option<Position> {
        let group = self.redo_stack.pop()?;
        for op in &group.ops {
            let del_len = op.deleted.chars().count();
            if del_len > 0 {
                let end = (op.char_idx + del_len).min(self.rope.len_chars());
                self.rope.remove(op.char_idx..end);
            }
            if !op.inserted.is_empty() {
                let idx = op.char_idx.min(self.rope.len_chars());
                self.rope.insert(idx, &op.inserted);
            }
        }
        let cursor = group.cursor_after;
        self.undo_stack.push(group);
        Some(cursor)
    }

    // -------------------------------------------------------------------------
    // Editing primitives
    // -------------------------------------------------------------------------

    pub fn insert_str(&mut self, pos: Position, text: &str) -> Position {
        let idx = self.pos_to_char_idx(pos);
        self.apply_edit(idx, 0, text, pos);
        self.char_idx_to_pos(idx + text.chars().count())
    }

    pub fn insert_char(&mut self, pos: Position, ch: char) -> Position {
        let mut buf = [0u8; 4];
        self.insert_str(pos, ch.encode_utf8(&mut buf))
    }

    /// Delete `[start_idx..end_idx)` in char indices and return the deleted text.
    pub fn delete_char_range(&mut self, start_idx: usize, end_idx: usize, cursor: Position) -> String {
        let start = start_idx.min(self.rope.len_chars());
        let end = end_idx.min(self.rope.len_chars());
        if start >= end {
            return String::new();
        }
        let deleted = self.rope.slice(start..end).to_string();
        self.apply_edit(start, end - start, "", cursor);
        deleted
    }

    pub fn slice_char_range(&self, start_idx: usize, end_idx: usize) -> String {
        let start = start_idx.min(self.rope.len_chars());
        let end = end_idx.min(self.rope.len_chars());
        if start >= end {
            return String::new();
        }
        self.rope.slice(start..end).to_string()
    }

    /// Replace a single character at `pos`.
    pub fn replace_char(&mut self, pos: Position, ch: char) -> bool {
        if pos.row >= self.line_count() || pos.col >= self.line_len(pos.row) {
            return false;
        }
        let idx = self.pos_to_char_idx(pos);
        let mut buf = [0u8; 4];
        self.apply_edit(idx, 1, ch.encode_utf8(&mut buf), pos);
        true
    }

    /// Extract inclusive line range `start_row..=end_row` joined with `\n` (no trailing `\n`).
    pub fn get_lines_text(&self, start_row: usize, end_row: usize) -> String {
        let last = self.line_count().saturating_sub(1);
        let s = start_row.min(last);
        let e = end_row.min(last);
        if s > e {
            return String::new();
        }
        (s..=e)
            .map(|r| self.line_string(r))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Delete inclusive line range `start_row..=end_row` and return deleted lines joined by `\n`.
    pub fn delete_lines(&mut self, start_row: usize, end_row: usize, cursor: Position) -> String {
        let total = self.line_count();
        let s = start_row.min(total.saturating_sub(1));
        let e = end_row.min(total.saturating_sub(1));
        if s > e {
            return String::new();
        }
        let text = self.get_lines_text(s, e);

        if s == 0 && e == total - 1 {
            // Deleting the entire buffer.
            let len = self.rope.len_chars();
            self.apply_edit(0, len, "", cursor);
        } else if e == total - 1 {
            // Deleting trailing lines: also remove the `\n` right before line `s`.
            let start_idx = self.rope.line_to_char(s).saturating_sub(1);
            let len = self.rope.len_chars() - start_idx;
            self.apply_edit(start_idx, len, "", cursor);
        } else {
            // Deleting non-trailing lines: remove through start of line `e + 1`.
            let start_idx = self.rope.line_to_char(s);
            let end_idx = self.rope.line_to_char(e + 1);
            self.apply_edit(start_idx, end_idx - start_idx, "", cursor);
        }

        text
    }

    /// Insert `text` as new line(s) below `row`, returning the start row of the inserted text.
    pub fn insert_lines_below(&mut self, row: usize, text: &str, cursor: Position) -> usize {
        let target_row = row.min(self.line_count().saturating_sub(1));
        let insert_idx = self.rope.line_to_char(target_row) + self.line_len(target_row);
        let payload = format!("\n{text}");
        self.apply_edit(insert_idx, 0, &payload, cursor);
        target_row + 1
    }

    /// Insert `text` as new line(s) above `row`, returning the start row of the inserted text.
    pub fn insert_lines_above(&mut self, row: usize, text: &str, cursor: Position) -> usize {
        let target_row = row.min(self.line_count().saturating_sub(1));
        let insert_idx = self.rope.line_to_char(target_row);
        let payload = format!("{text}\n");
        self.apply_edit(insert_idx, 0, &payload, cursor);
        target_row
    }

    // -------------------------------------------------------------------------
    // Search helpers (UTF-8 / Unicode safe)
    // -------------------------------------------------------------------------

    /// Find all occurrences of `query` on `row`, returning `(start_col, match_len_chars)`.
    pub fn find_matches_in_line(
        &self,
        row: usize,
        query: &str,
        ignore_case: bool,
    ) -> Vec<(usize, usize)> {
        if query.is_empty() || row >= self.line_count() {
            return Vec::new();
        }
        let line_chars: Vec<char> = self.line_string(row).chars().collect();
        let query_chars: Vec<char> = query.chars().collect();
        let qlen = query_chars.len();
        if qlen == 0 || line_chars.len() < qlen {
            return Vec::new();
        }

        let mut matches = Vec::new();
        let mut i = 0;
        while i + qlen <= line_chars.len() {
            let found = if ignore_case {
                line_chars[i..i + qlen]
                    .iter()
                    .zip(query_chars.iter())
                    .all(|(a, b)| a.to_lowercase().eq(b.to_lowercase()))
            } else {
                line_chars[i..i + qlen] == query_chars[..]
            };

            if found {
                matches.push((i, qlen));
                i += qlen;
            } else {
                i += 1;
            }
        }
        matches
    }

    /// Find the next occurrence of `query` starting strictly after/before `from`, with wrap-around.
    pub fn find_next(
        &self,
        from: Position,
        query: &str,
        direction: SearchDirection,
        ignore_case: bool,
    ) -> Option<(Position, bool)> {
        if query.is_empty() {
            return None;
        }
        let total = self.line_count();
        let mut all_matches = Vec::new();
        for row in 0..total {
            for (col, _) in self.find_matches_in_line(row, query, ignore_case) {
                all_matches.push(Position::new(row, col));
            }
        }
        if all_matches.is_empty() {
            return None;
        }

        match direction {
            SearchDirection::Forward => {
                if let Some(&pos) = all_matches.iter().find(|&&p| p > from) {
                    Some((pos, false))
                } else {
                    Some((all_matches[0], true))
                }
            }
            SearchDirection::Backward => {
                if let Some(&pos) = all_matches.iter().rev().find(|&&p| p < from) {
                    Some((pos, false))
                } else {
                    Some((*all_matches.last().unwrap(), true))
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rope_trailing_newline_invariant() {
        let b = Buffer::from_str("hello\nworld\n");
        assert_eq!(b.line_count(), 2);
        assert_eq!(b.line_string(0), "hello");
        assert_eq!(b.line_string(1), "world");

        let empty = Buffer::from_str("");
        assert_eq!(empty.line_count(), 1);
        assert_eq!(empty.line_string(0), "");
    }

    #[test]
    fn undo_redo_grouped_and_dirty_flag() {
        let mut b = Buffer::from_str("hello");
        assert!(!b.is_dirty());

        b.begin_undo_group(Position::new(0, 5));
        let p = b.insert_str(Position::new(0, 5), " ");
        let p = b.insert_str(p, "FoxVim");
        b.end_undo_group(p);

        assert_eq!(b.line_string(0), "hello FoxVim");
        assert!(b.is_dirty());

        let restored = b.undo().unwrap();
        assert_eq!(restored, Position::new(0, 5));
        assert_eq!(b.line_string(0), "hello");
        assert!(!b.is_dirty());

        let redone = b.redo().unwrap();
        assert_eq!(redone, Position::new(0, 12));
        assert_eq!(b.line_string(0), "hello FoxVim");
        assert!(b.is_dirty());
    }

    #[test]
    fn unicode_ukrainian_search_case_insensitive() {
        let b = Buffer::from_str("Привіт, FoxVim!\nпривіт світ");
        let m1 = b.find_matches_in_line(0, "привіт", true);
        assert_eq!(m1, vec![(0, 6)]);
        let next = b
            .find_next(Position::new(0, 0), "ПРИВІТ", SearchDirection::Forward, true)
            .unwrap();
        assert_eq!(next, (Position::new(1, 0), false));
    }
}
