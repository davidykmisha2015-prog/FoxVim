use crate::buffer::Buffer;
use crate::mode::{FindKind, Position};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motion {
    Left,
    Right,
    Up,
    Down,
    WordForward,
    WordBackward,
    WordEnd,
    LineStart,
    FirstNonBlank,
    LineEnd,
    FileStart,
    FileEnd { explicit_line: Option<usize> },
    FindChar { kind: FindKind, ch: char },
    MatchBracket,
    HalfPageDown,
    HalfPageUp,
    PageDown,
    PageUp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionKind {
    CharExclusive,
    CharInclusive,
    Linewise,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotionResult {
    pub target: Position,
    pub kind: MotionKind,
    /// Whether vertical `desired_col` should be updated to `target.col`.
    pub update_desired_col: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CharClass {
    Whitespace,
    Word,
    Punct,
}

fn char_class(ch: char) -> CharClass {
    if ch.is_whitespace() {
        CharClass::Whitespace
    } else if ch.is_alphanumeric() || ch == '_' {
        CharClass::Word
    } else {
        CharClass::Punct
    }
}

pub fn first_non_blank_col(buf: &Buffer, row: usize) -> usize {
    let line = buf.line_string(row);
    let len = line.chars().count();
    if len == 0 {
        return 0;
    }
    line.chars()
        .position(|c| !c.is_whitespace())
        .unwrap_or(0)
}

/// Compute the target position and motion semantics for `motion` repeated `count` times.
pub fn compute_motion(
    buf: &Buffer,
    from: Position,
    desired_col: usize,
    count: usize,
    viewport_rows: usize,
    motion: Motion,
) -> Option<MotionResult> {
    let n = count.max(1);
    let last_row = buf.line_count().saturating_sub(1);

    match motion {
        Motion::Left => {
            let col = from.col.saturating_sub(n);
            Some(MotionResult {
                target: Position::new(from.row, col),
                kind: MotionKind::CharExclusive,
                update_desired_col: true,
            })
        }
        Motion::Right => {
            let max_col = buf.max_normal_col(from.row);
            let col = (from.col + n).min(max_col);
            Some(MotionResult {
                target: Position::new(from.row, col),
                kind: MotionKind::CharExclusive,
                update_desired_col: true,
            })
        }
        Motion::Up => {
            let row = from.row.saturating_sub(n);
            let col = desired_col.min(buf.max_normal_col(row));
            Some(MotionResult {
                target: Position::new(row, col),
                kind: MotionKind::Linewise,
                update_desired_col: false,
            })
        }
        Motion::Down => {
            let row = (from.row + n).min(last_row);
            let col = desired_col.min(buf.max_normal_col(row));
            Some(MotionResult {
                target: Position::new(row, col),
                kind: MotionKind::Linewise,
                update_desired_col: false,
            })
        }
        Motion::LineStart => Some(MotionResult {
            target: Position::new(from.row, 0),
            kind: MotionKind::CharExclusive,
            update_desired_col: true,
        }),
        Motion::FirstNonBlank => Some(MotionResult {
            target: Position::new(from.row, first_non_blank_col(buf, from.row)),
            kind: MotionKind::CharExclusive,
            update_desired_col: true,
        }),
        Motion::LineEnd => {
            let target_row = (from.row + n.saturating_sub(1)).min(last_row);
            let col = buf.max_normal_col(target_row);
            Some(MotionResult {
                target: Position::new(target_row, col),
                kind: MotionKind::CharInclusive,
                update_desired_col: true,
            })
        }
        Motion::FileStart => {
            let row = n.saturating_sub(1).min(last_row);
            let col = first_non_blank_col(buf, row);
            Some(MotionResult {
                target: Position::new(row, col),
                kind: MotionKind::Linewise,
                update_desired_col: true,
            })
        }
        Motion::FileEnd { explicit_line } => {
            let row = match explicit_line {
                Some(line_1based) => line_1based.saturating_sub(1).min(last_row),
                None => last_row,
            };
            let col = first_non_blank_col(buf, row);
            Some(MotionResult {
                target: Position::new(row, col),
                kind: MotionKind::Linewise,
                update_desired_col: true,
            })
        }
        Motion::HalfPageDown => {
            let step = (viewport_rows / 2).max(1) * n;
            let row = (from.row + step).min(last_row);
            let col = first_non_blank_col(buf, row);
            Some(MotionResult {
                target: Position::new(row, col),
                kind: MotionKind::Linewise,
                update_desired_col: true,
            })
        }
        Motion::HalfPageUp => {
            let step = (viewport_rows / 2).max(1) * n;
            let row = from.row.saturating_sub(step);
            let col = first_non_blank_col(buf, row);
            Some(MotionResult {
                target: Position::new(row, col),
                kind: MotionKind::Linewise,
                update_desired_col: true,
            })
        }
        Motion::PageDown => {
            let step = viewport_rows.saturating_sub(2).max(1) * n;
            let row = (from.row + step).min(last_row);
            let col = first_non_blank_col(buf, row);
            Some(MotionResult {
                target: Position::new(row, col),
                kind: MotionKind::Linewise,
                update_desired_col: true,
            })
        }
        Motion::PageUp => {
            let step = viewport_rows.saturating_sub(2).max(1) * n;
            let row = from.row.saturating_sub(step);
            let col = first_non_blank_col(buf, row);
            Some(MotionResult {
                target: Position::new(row, col),
                kind: MotionKind::Linewise,
                update_desired_col: true,
            })
        }
        Motion::WordForward => {
            let mut pos = from;
            for _ in 0..n {
                pos = word_forward_once(buf, pos);
            }
            Some(MotionResult {
                target: pos,
                kind: MotionKind::CharExclusive,
                update_desired_col: true,
            })
        }
        Motion::WordBackward => {
            let mut pos = from;
            for _ in 0..n {
                pos = word_backward_once(buf, pos);
            }
            Some(MotionResult {
                target: pos,
                kind: MotionKind::CharExclusive,
                update_desired_col: true,
            })
        }
        Motion::WordEnd => {
            let mut pos = from;
            for _ in 0..n {
                pos = word_end_once(buf, pos);
            }
            Some(MotionResult {
                target: pos,
                kind: MotionKind::CharInclusive,
                update_desired_col: true,
            })
        }
        Motion::FindChar { kind, ch } => {
            let target_col = find_char_on_line(buf, from, kind, ch, n)?;
            let motion_kind = match kind {
                FindKind::Forward | FindKind::TillForward => MotionKind::CharInclusive,
                FindKind::Backward | FindKind::TillBackward => MotionKind::CharExclusive,
            };
            Some(MotionResult {
                target: Position::new(from.row, target_col),
                kind: motion_kind,
                update_desired_col: true,
            })
        }
        Motion::MatchBracket => {
            let target = find_matching_bracket(buf, from)?;
            Some(MotionResult {
                target,
                kind: MotionKind::CharInclusive,
                update_desired_col: true,
            })
        }
    }
}

fn word_forward_once(buf: &Buffer, from: Position) -> Position {
    let total_lines = buf.line_count();
    let mut row = from.row;
    let mut chars: Vec<char> = buf.line_string(row).chars().collect();
    let mut col = from.col;

    if col < chars.len() {
        let start_class = char_class(chars[col]);
        if start_class != CharClass::Whitespace {
            while col < chars.len() && char_class(chars[col]) == start_class {
                col += 1;
            }
        }
        while col < chars.len() && char_class(chars[col]) == CharClass::Whitespace {
            col += 1;
        }
        if col < chars.len() {
            return Position::new(row, col);
        }
    }

    // Move to next line(s).
    while row + 1 < total_lines {
        row += 1;
        chars = buf.line_string(row).chars().collect();
        if chars.is_empty() {
            return Position::new(row, 0);
        }
        if let Some(c) = chars.iter().position(|ch| !ch.is_whitespace()) {
            return Position::new(row, c);
        }
    }

    Position::new(row, buf.max_normal_col(row))
}

fn word_backward_once(buf: &Buffer, from: Position) -> Position {
    let mut row = from.row;
    let mut chars: Vec<char> = buf.line_string(row).chars().collect();
    let mut col = from.col.min(chars.len());

    // Step left by 1, crossing up to previous line if at col 0.
    loop {
        if col == 0 {
            if row == 0 {
                return Position::new(0, 0);
            }
            row -= 1;
            chars = buf.line_string(row).chars().collect();
            if chars.is_empty() {
                return Position::new(row, 0);
            }
            col = chars.len();
        }

        // Skip whitespace going left.
        while col > 0 && char_class(chars[col - 1]) == CharClass::Whitespace {
            col -= 1;
        }
        if col > 0 {
            let target_class = char_class(chars[col - 1]);
            while col > 0 && char_class(chars[col - 1]) == target_class {
                col -= 1;
            }
            return Position::new(row, col);
        }
    }
}

fn word_end_once(buf: &Buffer, from: Position) -> Position {
    let total_lines = buf.line_count();
    let mut row = from.row;
    let mut chars: Vec<char> = buf.line_string(row).chars().collect();
    let mut col = from.col;

    // Advance one character past current position.
    if col + 1 < chars.len() {
        col += 1;
    } else if row + 1 < total_lines {
        row += 1;
        chars = buf.line_string(row).chars().collect();
        col = 0;
    } else {
        return Position::new(row, buf.max_normal_col(row));
    }

    // Skip whitespace across lines.
    loop {
        while col < chars.len() && char_class(chars[col]) == CharClass::Whitespace {
            col += 1;
        }
        if col < chars.len() {
            let cls = char_class(chars[col]);
            while col + 1 < chars.len() && char_class(chars[col + 1]) == cls {
                col += 1;
            }
            return Position::new(row, col);
        }
        if row + 1 >= total_lines {
            return Position::new(row, buf.max_normal_col(row));
        }
        row += 1;
        chars = buf.line_string(row).chars().collect();
        col = 0;
    }
}

fn find_char_on_line(
    buf: &Buffer,
    from: Position,
    kind: FindKind,
    target: char,
    count: usize,
) -> Option<usize> {
    let chars: Vec<char> = buf.line_string(from.row).chars().collect();
    if chars.is_empty() {
        return None;
    }

    let mut remaining = count.max(1);
    match kind {
        FindKind::Forward => {
            for (idx, &c) in chars.iter().enumerate().skip(from.col + 1) {
                if c == target {
                    remaining -= 1;
                    if remaining == 0 {
                        return Some(idx);
                    }
                }
            }
            None
        }
        FindKind::TillForward => {
            let start = from.col + 1;
            for (idx, &c) in chars.iter().enumerate().skip(start) {
                if c == target {
                    remaining -= 1;
                    if remaining == 0 {
                        return Some(idx.saturating_sub(1));
                    }
                }
            }
            None
        }
        FindKind::Backward => {
            for idx in (0..from.col).rev() {
                if chars[idx] == target {
                    remaining -= 1;
                    if remaining == 0 {
                        return Some(idx);
                    }
                }
            }
            None
        }
        FindKind::TillBackward => {
            for idx in (0..from.col).rev() {
                if chars[idx] == target {
                    remaining -= 1;
                    if remaining == 0 {
                        return Some((idx + 1).min(chars.len().saturating_sub(1)));
                    }
                }
            }
            None
        }
    }
}

fn find_matching_bracket(buf: &Buffer, from: Position) -> Option<Position> {
    let line_chars: Vec<char> = buf.line_string(from.row).chars().collect();
    if line_chars.is_empty() {
        return None;
    }

    // Find bracket at cursor or first bracket to the right on the current line.
    let mut bracket_col = None;
    for (i, &c) in line_chars.iter().enumerate().skip(from.col) {
        if matches!(c, '(' | ')' | '[' | ']' | '{' | '}') {
            bracket_col = Some(i);
            break;
        }
    }
    let col = bracket_col?;
    let open_or_close = line_chars[col];
    let (partner, forward) = match open_or_close {
        '(' => (')', true),
        '[' => (']', true),
        '{' => ('}', true),
        ')' => ('(', false),
        ']' => ('[', false),
        '}' => ('{', false),
        _ => return None,
    };

    let start_idx = buf.pos_to_char_idx(Position::new(from.row, col));
    let total = buf.len_chars();
    let mut depth = 0usize;

    if forward {
        for idx in start_idx..total {
            let ch = buf.rope().char(idx);
            if ch == open_or_close {
                depth += 1;
            } else if ch == partner {
                depth -= 1;
                if depth == 0 {
                    return Some(buf.char_idx_to_pos(idx));
                }
            }
        }
    } else {
        for idx in (0..=start_idx).rev() {
            let ch = buf.rope().char(idx);
            if ch == open_or_close {
                depth += 1;
            } else if ch == partner {
                depth -= 1;
                if depth == 0 {
                    return Some(buf.char_idx_to_pos(idx));
                }
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_motions_and_brackets() {
        let buf = Buffer::from_str("fn main() {\n    let x = (1 + 2);\n}");
        let r = compute_motion(&buf, Position::new(0, 0), 0, 1, 20, Motion::WordForward).unwrap();
        assert_eq!(r.target, Position::new(0, 3)); // "main"

        let r = compute_motion(&buf, Position::new(0, 3), 3, 1, 20, Motion::WordEnd).unwrap();
        assert_eq!(r.target, Position::new(0, 6)); // 'n' of main

        let r = compute_motion(&buf, Position::new(0, 10), 10, 1, 20, Motion::MatchBracket).unwrap();
        assert_eq!(r.target, Position::new(2, 0)); // closing '}'
    }
}
