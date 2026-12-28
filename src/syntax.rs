use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Rust,
    Python,
    Zig,
    Cpp,
    Lua,
    Config,
}

impl Language {
    pub const fn label(self) -> &'static str {
        match self {
            Language::Rust => "Rust",
            Language::Python => "Python",
            Language::Zig => "Zig",
            Language::Cpp => "C++",
            Language::Lua => "Lua",
            Language::Config => "Config",
        }
    }

    pub fn from_path(path: &Path) -> Option<Self> {
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");

        // Special extensionless / dotfile config files
        if matches!(
            file_name,
            "Cargo.lock" | "PKGBUILD" | ".SRCINFO" | ".gitignore" | ".env" | ".editorconfig"
        ) || file_name.starts_with(".env.")
        {
            return Some(Language::Config);
        }

        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())?;

        match ext.as_str() {
            "rs" => Some(Language::Rust),
            "py" | "pyi" | "pyw" => Some(Language::Python),
            "zig" | "zon" => Some(Language::Zig),
            "cpp" | "cc" | "cxx" | "c++" | "hpp" | "hh" | "hxx" | "h++" | "h" | "c" => {
                Some(Language::Cpp)
            }
            "lua" => Some(Language::Lua),
            "toml" | "ini" | "cfg" | "conf" | "yaml" | "yml" | "json" | "env" | "properties" => {
                Some(Language::Config)
            }
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Normal,
    Keyword,
    Type,
    String,
    Number,
    Comment,
    Function,
    Macro,
}

/// Tokenizes a single line into one `TokenKind` per `char` (UTF-8 safe, O(line_len)).
pub fn highlight_line(lang: Language, line: &str) -> Vec<TokenKind> {
    let chars: Vec<char> = line.chars().collect();
    if chars.is_empty() {
        return Vec::new();
    }
    if lang == Language::Config {
        return highlight_config_line(&chars);
    }
    highlight_code_line(lang, &chars)
}

fn fill(out: &mut [TokenKind], start: usize, end: usize, kind: TokenKind) {
    let clamped = end.min(out.len());
    for slot in &mut out[start..clamped] {
        *slot = kind;
    }
}

fn is_ident_start(ch: char) -> bool {
    ch.is_alphabetic() || ch == '_'
}

fn is_ident_continue(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

fn scan_quoted(chars: &[char], start: usize, quote: char) -> usize {
    let mut i = start + 1;
    while i < chars.len() {
        if chars[i] == '\\' && i + 1 < chars.len() {
            i += 2;
            continue;
        }
        if chars[i] == quote {
            return i + 1;
        }
        i += 1;
    }
    chars.len()
}

fn scan_number(chars: &[char], start: usize) -> usize {
    let mut i = start;
    if chars[i] == '0'
        && i + 1 < chars.len()
        && matches!(chars[i + 1], 'x' | 'X' | 'b' | 'B' | 'o' | 'O')
    {
        i += 2;
        while i < chars.len() && (chars[i].is_ascii_hexdigit() || chars[i] == '_') {
            i += 1;
        }
        return i;
    }
    while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '_') {
        i += 1;
    }
    if i + 1 < chars.len() && chars[i] == '.' && chars[i + 1].is_ascii_digit() {
        i += 1;
        while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '_') {
            i += 1;
        }
    }
    // Optional type/exponent suffix (e.g., `10usize`, `3.14f64`, `1e5`)
    if i < chars.len() && chars[i].is_ascii_alphabetic() {
        while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
            i += 1;
        }
    }
    i
}

fn highlight_code_line(lang: Language, chars: &[char]) -> Vec<TokenKind> {
    let n = chars.len();
    let mut out = vec![TokenKind::Normal; n];

    // C++ preprocessor directive at start of line (`#include`, `#define`, `#pragma`, ...)
    if lang == Language::Cpp {
        let first_non_ws = chars.iter().position(|c| !c.is_whitespace()).unwrap_or(n);
        if first_non_ws < n && chars[first_non_ws] == '#' {
            let mut j = first_non_ws + 1;
            while j < n && chars[j].is_whitespace() {
                j += 1;
            }
            while j < n && is_ident_continue(chars[j]) {
                j += 1;
            }
            fill(&mut out, first_non_ws, j, TokenKind::Macro);
            // Highlight `<header>` or `"header"` after `#include`
            let mut k = j;
            while k < n {
                if chars[k] == '/' && k + 1 < n && chars[k + 1] == '/' {
                    fill(&mut out, k, n, TokenKind::Comment);
                    break;
                }
                if chars[k] == '"' {
                    let end = scan_quoted(chars, k, '"');
                    fill(&mut out, k, end, TokenKind::String);
                    k = end;
                } else if chars[k] == '<' {
                    let end = chars[k + 1..]
                        .iter()
                        .position(|&c| c == '>')
                        .map(|p| k + 1 + p + 1)
                        .unwrap_or(n);
                    fill(&mut out, k, end, TokenKind::String);
                    k = end;
                } else {
                    k += 1;
                }
            }
            return out;
        }
    }

    // Rust attribute line (`#[...]` / `#![...]`)
    if lang == Language::Rust {
        let first_non_ws = chars.iter().position(|c| !c.is_whitespace()).unwrap_or(n);
        if first_non_ws + 1 < n
            && chars[first_non_ws] == '#'
            && (chars[first_non_ws + 1] == '['
                || (first_non_ws + 2 < n
                    && chars[first_non_ws + 1] == '!'
                    && chars[first_non_ws + 2] == '['))
        {
            fill(&mut out, first_non_ws, n, TokenKind::Macro);
            return out;
        }
    }

    let mut i = 0;
    while i < n {
        let ch = chars[i];

        // Line comments
        match lang {
            Language::Python if ch == '#' => {
                fill(&mut out, i, n, TokenKind::Comment);
                break;
            }
            Language::Lua if ch == '-' && i + 1 < n && chars[i + 1] == '-' => {
                fill(&mut out, i, n, TokenKind::Comment);
                break;
            }
            Language::Rust | Language::Zig | Language::Cpp
                if ch == '/' && i + 1 < n && chars[i + 1] == '/' =>
            {
                fill(&mut out, i, n, TokenKind::Comment);
                break;
            }
            Language::Rust | Language::Cpp if ch == '/' && i + 1 < n && chars[i + 1] == '*' => {
                let mut end = i + 2;
                while end + 1 < n && !(chars[end] == '*' && chars[end + 1] == '/') {
                    end += 1;
                }
                let stop = if end + 1 < n { end + 2 } else { n };
                fill(&mut out, i, stop, TokenKind::Comment);
                i = stop;
                continue;
            }
            _ => {}
        }

        // Python string prefixes (`f"..."`, `r'...'`, `b"..."`)
        if lang == Language::Python
            && matches!(ch, 'f' | 'r' | 'b' | 'u' | 'F' | 'R' | 'B' | 'U')
            && i + 1 < n
            && (chars[i + 1] == '"' || chars[i + 1] == '\'')
        {
            let quote = chars[i + 1];
            let end = scan_quoted(chars, i + 1, quote);
            fill(&mut out, i, end, TokenKind::String);
            i = end;
            continue;
        }

        // Double-quoted strings
        if ch == '"' {
            let end = scan_quoted(chars, i, '"');
            fill(&mut out, i, end, TokenKind::String);
            i = end;
            continue;
        }

        // Single-quoted strings / char literals / Rust lifetimes
        if ch == '\'' {
            if lang == Language::Rust {
                // Distinguish char literal `'a'` / `'\n'` from lifetime `'a` / `'static`
                if i + 2 < n && chars[i + 1] != '\\' && chars[i + 2] == '\'' {
                    fill(&mut out, i, i + 3, TokenKind::String);
                    i += 3;
                    continue;
                }
                if i + 3 < n && chars[i + 1] == '\\' && chars[i + 3] == '\'' {
                    fill(&mut out, i, i + 4, TokenKind::String);
                    i += 4;
                    continue;
                }
                if i + 1 < n && is_ident_start(chars[i + 1]) {
                    let mut end = i + 2;
                    while end < n && is_ident_continue(chars[end]) {
                        end += 1;
                    }
                    fill(&mut out, i, end, TokenKind::Type);
                    i = end;
                    continue;
                }
                i += 1;
                continue;
            } else {
                let end = scan_quoted(chars, i, '\'');
                fill(&mut out, i, end, TokenKind::String);
                i = end;
                continue;
            }
        }

        // `@decorator` (Python) and `@builtin` (Zig)
        if matches!(lang, Language::Python | Language::Zig)
            && ch == '@'
            && i + 1 < n
            && is_ident_start(chars[i + 1])
        {
            let mut end = i + 2;
            while end < n && (is_ident_continue(chars[end]) || chars[end] == '.') {
                end += 1;
            }
            fill(&mut out, i, end, TokenKind::Macro);
            i = end;
            continue;
        }

        // Numbers
        if ch.is_ascii_digit() {
            let end = scan_number(chars, i);
            fill(&mut out, i, end, TokenKind::Number);
            i = end;
            continue;
        }

        // Identifiers, keywords, types, macros, function calls
        if is_ident_start(ch) {
            let mut end = i + 1;
            while end < n && is_ident_continue(chars[end]) {
                end += 1;
            }
            let word: String = chars[i..end].iter().collect();

            // Rust macro invocation `println!`
            if lang == Language::Rust && end < n && chars[end] == '!' {
                fill(&mut out, i, end + 1, TokenKind::Macro);
                i = end + 1;
                continue;
            }

            let kind = classify_word(lang, &word, end < n && chars[end] == '(');
            fill(&mut out, i, end, kind);
            i = end;
            continue;
        }

        i += 1;
    }

    out
}

fn highlight_config_line(chars: &[char]) -> Vec<TokenKind> {
    let n = chars.len();
    let mut out = vec![TokenKind::Normal; n];

    let first_non_ws = chars.iter().position(|c| !c.is_whitespace()).unwrap_or(n);
    if first_non_ws >= n {
        return out;
    }

    // Whole-line comments (`#`, `;`, `--`)
    if chars[first_non_ws] == '#'
        || chars[first_non_ws] == ';'
        || (chars[first_non_ws] == '-'
            && first_non_ws + 1 < n
            && chars[first_non_ws + 1] == '-')
    {
        fill(&mut out, first_non_ws, n, TokenKind::Comment);
        return out;
    }

    // Section header (`[package]`, `[[bin]]`)
    if chars[first_non_ws] == '[' {
        if let Some(close) = chars[first_non_ws..].iter().rposition(|&c| c == ']') {
            fill(&mut out, first_non_ws, first_non_ws + close + 1, TokenKind::Macro);
            if let Some(comment_pos) = chars[first_non_ws + close + 1..]
                .iter()
                .position(|&c| c == '#' || c == ';')
            {
                let start = first_non_ws + close + 1 + comment_pos;
                fill(&mut out, start, n, TokenKind::Comment);
            }
            return out;
        }
    }

    // Detect `key = value` or `key: value` before quotes
    let mut split_idx = None;
    for (idx, &c) in chars.iter().enumerate().skip(first_non_ws) {
        if c == '"' || c == '\'' || c == '#' || c == ';' {
            break;
        }
        if c == '=' || c == ':' {
            split_idx = Some(idx);
            break;
        }
    }

    let mut i = if let Some(sep) = split_idx {
        fill(&mut out, first_non_ws, sep, TokenKind::Keyword);
        sep + 1
    } else {
        first_non_ws
    };

    while i < n {
        let ch = chars[i];
        if ch == '#' || ch == ';' || (ch == '-' && i + 1 < n && chars[i + 1] == '-') {
            fill(&mut out, i, n, TokenKind::Comment);
            break;
        }
        if ch == '"' || ch == '\'' {
            let end = scan_quoted(chars, i, ch);
            // In JSON (`"key": value`), treat quoted key before `:` as Keyword
            let after_ws = chars[end..]
                .iter()
                .position(|c| !c.is_whitespace())
                .map(|p| end + p);
            let kind = if after_ws.is_some_and(|p| chars[p] == ':') {
                TokenKind::Keyword
            } else {
                TokenKind::String
            };
            fill(&mut out, i, end, kind);
            i = end;
            continue;
        }
        if ch.is_ascii_digit() {
            let end = scan_number(chars, i);
            fill(&mut out, i, end, TokenKind::Number);
            i = end;
            continue;
        }
        if is_ident_start(ch) {
            let mut end = i + 1;
            while end < n && (is_ident_continue(chars[end]) || chars[end] == '-') {
                end += 1;
            }
            let word: String = chars[i..end].iter().collect();
            if matches!(
                word.as_str(),
                "true" | "false" | "null" | "yes" | "no" | "on" | "off"
            ) {
                fill(&mut out, i, end, TokenKind::Type);
            }
            i = end;
            continue;
        }
        i += 1;
    }

    out
}

fn classify_word(lang: Language, word: &str, followed_by_paren: bool) -> TokenKind {
    let is_kw = match lang {
        Language::Rust => matches!(
            word,
            "fn" | "let"
                | "mut"
                | "const"
                | "static"
                | "pub"
                | "struct"
                | "enum"
                | "trait"
                | "impl"
                | "for"
                | "in"
                | "while"
                | "loop"
                | "if"
                | "else"
                | "match"
                | "return"
                | "break"
                | "continue"
                | "use"
                | "mod"
                | "crate"
                | "super"
                | "self"
                | "as"
                | "where"
                | "type"
                | "unsafe"
                | "async"
                | "await"
                | "move"
                | "ref"
                | "dyn"
                | "extern"
                | "true"
                | "false"
        ),
        Language::Python => matches!(
            word,
            "def" | "class"
                | "import"
                | "from"
                | "as"
                | "if"
                | "elif"
                | "else"
                | "for"
                | "while"
                | "return"
                | "yield"
                | "async"
                | "await"
                | "with"
                | "try"
                | "except"
                | "finally"
                | "raise"
                | "pass"
                | "break"
                | "continue"
                | "in"
                | "is"
                | "not"
                | "and"
                | "or"
                | "lambda"
                | "global"
                | "nonlocal"
                | "del"
                | "assert"
                | "match"
                | "case"
                | "True"
                | "False"
                | "None"
        ),
        Language::Zig => matches!(
            word,
            "const" | "var"
                | "fn"
                | "pub"
                | "struct"
                | "enum"
                | "union"
                | "error"
                | "if"
                | "else"
                | "switch"
                | "while"
                | "for"
                | "return"
                | "try"
                | "catch"
                | "defer"
                | "errdefer"
                | "comptime"
                | "inline"
                | "extern"
                | "export"
                | "packed"
                | "orelse"
                | "and"
                | "or"
                | "unreachable"
                | "undefined"
                | "null"
                | "true"
                | "false"
                | "break"
                | "continue"
                | "test"
                | "async"
                | "await"
                | "usingnamespace"
        ),
        Language::Cpp => matches!(
            word,
            "auto" | "break"
                | "case"
                | "catch"
                | "class"
                | "const"
                | "constexpr"
                | "consteval"
                | "continue"
                | "default"
                | "delete"
                | "do"
                | "else"
                | "enum"
                | "explicit"
                | "extern"
                | "false"
                | "for"
                | "friend"
                | "goto"
                | "if"
                | "inline"
                | "mutable"
                | "namespace"
                | "new"
                | "noexcept"
                | "nullptr"
                | "operator"
                | "override"
                | "final"
                | "private"
                | "protected"
                | "public"
                | "return"
                | "sizeof"
                | "static"
                | "struct"
                | "switch"
                | "template"
                | "this"
                | "throw"
                | "true"
                | "try"
                | "typedef"
                | "typename"
                | "union"
                | "using"
                | "virtual"
                | "while"
                | "concept"
                | "requires"
                | "co_await"
                | "co_return"
                | "co_yield"
        ),
        Language::Lua => matches!(
            word,
            "local" | "function"
                | "end"
                | "if"
                | "then"
                | "else"
                | "elseif"
                | "for"
                | "in"
                | "while"
                | "do"
                | "repeat"
                | "until"
                | "return"
                | "break"
                | "and"
                | "or"
                | "not"
                | "nil"
                | "true"
                | "false"
                | "goto"
        ),
        Language::Config => false,
    };
    if is_kw {
        return TokenKind::Keyword;
    }

    let is_type = match lang {
        Language::Rust => {
            matches!(
                word,
                "usize"
                    | "isize"
                    | "u8"
                    | "u16"
                    | "u32"
                    | "u64"
                    | "u128"
                    | "i8"
                    | "i16"
                    | "i32"
                    | "i64"
                    | "i128"
                    | "f32"
                    | "f64"
                    | "bool"
                    | "char"
                    | "str"
                    | "Self"
                    | "String"
                    | "Vec"
                    | "Option"
                    | "Result"
                    | "Box"
                    | "Some"
                    | "None"
                    | "Ok"
                    | "Err"
            ) || word.chars().next().is_some_and(|c| c.is_ascii_uppercase())
        }
        Language::Python => matches!(
            word,
            "int" | "str"
                | "float"
                | "bool"
                | "list"
                | "dict"
                | "set"
                | "tuple"
                | "bytes"
                | "object"
                | "self"
                | "cls"
                | "Exception"
        ),
        Language::Zig => matches!(
            word,
            "u8" | "u16"
                | "u32"
                | "u64"
                | "u128"
                | "usize"
                | "i8"
                | "i16"
                | "i32"
                | "i64"
                | "i128"
                | "isize"
                | "f16"
                | "f32"
                | "f64"
                | "f128"
                | "bool"
                | "void"
                | "anytype"
                | "anyerror"
                | "anyopaque"
                | "noreturn"
                | "type"
        ),
        Language::Cpp => matches!(
            word,
            "void" | "bool"
                | "char"
                | "short"
                | "int"
                | "long"
                | "float"
                | "double"
                | "signed"
                | "unsigned"
                | "size_t"
                | "ptrdiff_t"
                | "uint8_t"
                | "uint16_t"
                | "uint32_t"
                | "uint64_t"
                | "int8_t"
                | "int16_t"
                | "int32_t"
                | "int64_t"
                | "std"
                | "string"
                | "vector"
                | "map"
                | "unique_ptr"
                | "shared_ptr"
        ),
        Language::Lua => matches!(
            word,
            "fox" | "opt" | "table" | "string" | "math" | "io" | "os" | "coroutine" | "package"
        ),
        Language::Config => false,
    };
    if is_type {
        return TokenKind::Type;
    }

    if followed_by_paren {
        return TokenKind::Function;
    }

    TokenKind::Normal
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_all_six_languages() {
        assert_eq!(Language::from_path(Path::new("main.rs")), Some(Language::Rust));
        assert_eq!(Language::from_path(Path::new("app.py")), Some(Language::Python));
        assert_eq!(Language::from_path(Path::new("build.zig")), Some(Language::Zig));
        assert_eq!(Language::from_path(Path::new("engine.cpp")), Some(Language::Cpp));
        assert_eq!(Language::from_path(Path::new("settings.lua")), Some(Language::Lua));
        assert_eq!(Language::from_path(Path::new("Cargo.toml")), Some(Language::Config));
        assert_eq!(Language::from_path(Path::new("PKGBUILD")), Some(Language::Config));
        assert_eq!(Language::from_path(Path::new("notes.txt")), None);
    }

    #[test]
    fn highlights_rust_python_zig_cpp_lua_and_config() {
        let rs = highlight_line(Language::Rust, "fn main() { println!(\"hi\"); } // ok");
        assert_eq!(rs[0], TokenKind::Keyword); // fn
        assert_eq!(rs[3], TokenKind::Function); // main
        assert_eq!(rs[12], TokenKind::Macro); // println!
        assert_eq!(rs[21], TokenKind::String); // "hi"
        assert_eq!(rs[31], TokenKind::Comment); // // ok

        let py = highlight_line(Language::Python, "@cache\ndef foo(x: int): return 42");
        assert_eq!(py[0], TokenKind::Macro);

        let zig = highlight_line(Language::Zig, "const std = @import(\"std\");");
        assert_eq!(zig[0], TokenKind::Keyword);
        assert_eq!(zig[12], TokenKind::Macro);

        let cpp = highlight_line(Language::Cpp, "#include <iostream>");
        assert_eq!(cpp[0], TokenKind::Macro);
        assert_eq!(cpp[9], TokenKind::String);

        let lua = highlight_line(Language::Lua, "fox.opt.theme = \"kanagawa\" -- theme");
        assert_eq!(lua[0], TokenKind::Type); // fox
        assert_eq!(lua[16], TokenKind::String);
        assert_eq!(lua[28], TokenKind::Comment);

        let cfg = highlight_line(Language::Config, "[package]");
        assert_eq!(cfg[0], TokenKind::Macro);

        let kv = highlight_line(Language::Config, "edition = \"2021\" # rust");
        assert_eq!(kv[0], TokenKind::Keyword);
        assert_eq!(kv[10], TokenKind::String);
        assert_eq!(kv[18], TokenKind::Comment);
    }
}
