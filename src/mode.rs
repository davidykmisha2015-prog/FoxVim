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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operator {
    Delete,
    Change,
    Yank,
    Indent,
    Dedent,
}

impl Operator {
    pub const fn display_char(self) -> char {
        match self {
            Operator::Delete => 'd',
            Operator::Change => 'c',
            Operator::Yank => 'y',
            Operator::Indent => '>',
            Operator::Dedent => '<',
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindKind {
    Forward,      // f
    Backward,     // F
    TillForward,  // t
    TillBackward, // T
}

impl FindKind {
    pub const fn display_char(self) -> char {
        match self {
            FindKind::Forward => 'f',
            FindKind::Backward => 'F',
            FindKind::TillForward => 't',
            FindKind::TillBackward => 'T',
        }
    }

    pub const fn invert(self) -> Self {
        match self {
            FindKind::Forward => FindKind::Backward,
            FindKind::Backward => FindKind::Forward,
            FindKind::TillForward => FindKind::TillBackward,
            FindKind::TillBackward => FindKind::TillForward,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingKey {
    G,
    Find(FindKind),
    Replace,
}

impl PendingKey {
    pub const fn display_char(self) -> char {
        match self {
            PendingKey::G => 'g',
            PendingKey::Find(kind) => kind.display_char(),
            PendingKey::Replace => 'r',
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisualKind {
    Char,
    Line,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchDirection {
    Forward,
    Backward,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    Normal {
        count: Option<usize>,
        operator: Option<Operator>,
        pending: Option<PendingKey>,
    },
    Insert,
    Visual {
        kind: VisualKind,
        anchor: Position,
        count: Option<usize>,
        pending: Option<PendingKey>,
    },
    Command {
        input: String,
    },
    Search {
        direction: SearchDirection,
        input: String,
    },
}

impl Mode {
    pub const fn normal() -> Self {
        Mode::Normal {
            count: None,
            operator: None,
            pending: None,
        }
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
            Mode::Command { .. } => "COMMAND",
            Mode::Search { .. } => "SEARCH",
        }
    }

    /// Formats the partial command sequence shown in the bottom-right corner (`showcmd`).
    pub fn pending_display(&self) -> String {
        match self {
            Mode::Normal {
                count,
                operator,
                pending,
            } => {
                let mut s = String::new();
                if let Some(c) = count {
                    s.push_str(&c.to_string());
                }
                if let Some(op) = operator {
                    s.push(op.display_char());
                }
                if let Some(p) = pending {
                    s.push(p.display_char());
                }
                s
            }
            Mode::Visual { count, pending, .. } => {
                let mut s = String::new();
                if let Some(c) = count {
                    s.push_str(&c.to_string());
                }
                if let Some(p) = pending {
                    s.push(p.display_char());
                }
                s
            }
            _ => String::new(),
        }
    }
}
