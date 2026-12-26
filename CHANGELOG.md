# Changelog

All notable changes to **FoxVim** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-26

Initial minimal release of **FoxVim** — a lightweight, fast modal text editor written in Rust.

### Added

#### Core Editor & Buffer
- Minimal 4-mode workflow: **Normal**, **Insert**, **Command (`:`)**, and **Search (`/`)**.
- Rope-backed text buffer (`ropey`) with UTF-8 / Unicode width support and accurate trailing-newline handling.
- File opening, saving, and dirty-state tracking (`[+]`) with unsaved-changes quit protection.
- Safe terminal lifecycle (`TerminalGuard` + panic hook) that always restores raw mode and alternate screen on exit.

#### Editing & Navigation
- Normal mode navigation (`h`, `j`, `k`, `l`, arrow keys), Insert entry (`i`, `a`, `o`), and character deletion (`x` / `Delete`).
- Insert mode editing with UTF-8 input, `Enter`, `Tab` (4 spaces), `Backspace`/`Delete` across line boundaries, arrow navigation, and `Esc` to return to Normal mode.
- Forward search (`/<query>`) with wrap-around, live match highlighting, `n` for next match, and `Esc` to clear highlights.

#### Commands (`:`)
- `:w [file]` — save buffer to disk.
- `:wq [file]` — save and quit.
- `:q` / `:q!` — quit (with unsaved-changes guard) / force quit.
- `:theme <name|next|prev|list>` — switch between built-in colorschemes.

#### UI, Themes & Persistence
- Flicker-free buffered terminal renderer (`crossterm`) with line numbers, scrolling, status bar, and mode-aware cursor shapes.
- **17 built-in TrueColor themes**:
  - `foxvim`
  - `gruvbox-dark`, `gruvbox-hard`, `gruvbox-soft`, `gruvbox-light`
  - `everforest-hard`, `everforest-medium`, `everforest-soft`, `everforest-light`
  - `catppuccin-mocha`, `catppuccin-macchiato`, `catppuccin-frappe`, `catppuccin-latte`
  - `tokyonight`, `dracula`, `nord`, `kanagawa`
- Automatic theme persistence in `~/.config/foxvim/settings.lua` (respecting `$XDG_CONFIG_HOME`).
- Adaptive welcome screen with Braille fox artwork, `FoxVim` ASCII banner, quick hints, and live theme preview.
- Optimized release build profile (`opt-level = 3`, `lto = "thin"`, `strip = true`) producing a ~650 KB native binary.
