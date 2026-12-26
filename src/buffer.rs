use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ropey::Rope;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Position {
    pub row: usize,
    pub col: usize,
}

impl Position {
    pub const fn new(row: usize, col: usize) -> Self {
        Self { row, col }
    }
}

/// Minimal text buffer backed by `ropey::Rope`.
/// Never stores a trailing `\n` at EOF internally, so `line_count()` is always exact.
#[derive(Debug, Clone)]
pub struct Buffer {
    rope: Rope,
    path: Option<PathBuf>,
    trailing_newline: bool,
    dirty: bool,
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
            dirty: false,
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
            dirty: false,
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
        buf.dirty = false;
        Ok(buf)
    }

    pub fn save(&mut self, override_path: Option<PathBuf>) -> io::Result<PathBuf> {
        let target = match override_path {
            Some(p) => {
                self.path = Some(p.clone());
                p
            }
            None => self
                .path
                .clone()
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "No file name"))?,
        };

        let mut content = self.rope.to_string();
        if self.trailing_newline && !content.is_empty() {
            content.push('\n');
        }
        fs::write(&target, content)?;
        self.dirty = false;
        Ok(target)
    }

    pub fn display_name(&self) -> String {
        match &self.path {
            Some(p) => p.display().to_string(),
            None => "[No Name]".to_string(),
        }
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn len_chars(&self) -> usize {
        self.rope.len_chars()
    }

    pub fn line_count(&self) -> usize {
        self.rope.len_lines().max(1)
    }

    pub fn line_string(&self, row: usize) -> String {
        if row >= self.line_count() {
            return String::new();
        }
        let mut s = self.rope.line(row).to_string();
        if s.ends_with('\n') {
            s.pop();
        }
        s
    }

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

    pub fn max_normal_col(&self, row: usize) -> usize {
        self.line_len(row).saturating_sub(1)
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

    pub fn insert_str(&mut self, pos: Position, text: &str) -> Position {
        let idx = self.pos_to_char_idx(pos);
        self.rope.insert(idx, text);
        self.dirty = true;
        self.char_idx_to_pos(idx + text.chars().count())
    }

    pub fn insert_char(&mut self, pos: Position, ch: char) -> Position {
        let mut buf = [0u8; 4];
        self.insert_str(pos, ch.encode_utf8(&mut buf))
    }

    pub fn delete_char_at(&mut self, char_idx: usize) -> bool {
        if char_idx >= self.rope.len_chars() {
            return false;
        }
        self.rope.remove(char_idx..char_idx + 1);
        self.dirty = true;
        true
    }

    /// Find all occurrences of `query` on `row`, returning `(start_col, match_len_chars)`.
    pub fn find_matches_in_line(&self, row: usize, query: &str) -> Vec<(usize, usize)> {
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
            if line_chars[i..i + qlen] == query_chars[..] {
                matches.push((i, qlen));
                i += qlen;
            } else {
                i += 1;
            }
        }
        matches
    }

    /// Forward search with wrap-around from `from`.
    pub fn find_next_forward(&self, from: Position, query: &str) -> Option<(Position, bool)> {
        if query.is_empty() {
            return None;
        }
        let mut all = Vec::new();
        for row in 0..self.line_count() {
            for (col, _) in self.find_matches_in_line(row, query) {
                all.push(Position::new(row, col));
            }
        }
        if all.is_empty() {
            return None;
        }
        if let Some(&pos) = all.iter().find(|&&p| p > from) {
            Some((pos, false))
        } else {
            Some((all[0], true))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trailing_newline_and_search() {
        let b = Buffer::from_str("hello world\nhello fox\n");
        assert_eq!(b.line_count(), 2);
        assert_eq!(b.line_string(1), "hello fox");
        assert_eq!(
            b.find_next_forward(Position::new(0, 0), "hello"),
            Some((Position::new(1, 0), false))
        );
        assert_eq!(
            b.find_next_forward(Position::new(1, 0), "hello"),
            Some((Position::new(0, 0), true))
        );
    }
}
