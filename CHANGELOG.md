# Changelog

All notable changes to **FoxVim** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.6] - 2026-12-27

Minor configuration & ergonomics update adding interactive hover-to-config hints and the short `fvim` launcher alias.

### Added

#### Interactive Hover-to-Config Hints (`:h`)
- `:h` (or `:help`) in Command mode toggles interactive Help mode on/off (with live `EnableMouseCapture` / `DisableMouseCapture` and a `HELP` badge in the status bar).
- While Help mode is active, hovering over the line numbers, mode badge, theme block, status bar, text area, welcome screen, or command bar displays a live `[Config]` hint showing the exact `fox.opt.*` key to edit in `~/.config/foxvim/settings.lua`.
- Mouse wheel scrolling (`ScrollUp` / `ScrollDown`) while Help mode is active.

#### Expanded Configuration (`~/.config/foxvim/settings.lua`)
- Auto-creates an annotated `~/.config/foxvim/settings.lua` on first launch if missing.
- Supported options:
  - `fox.opt.theme` — active colorscheme.
  - `fox.opt.number` — toggle line number gutter.
  - `fox.opt.tab_stop` — spaces per Tab (`1..16`).
  - `fox.opt.welcome` — toggle welcome screen when launched without a file.
  - `fox.opt.hover_hints` — start with `:h` hover hints already enabled (defaults to `false`).

#### Short Launcher Alias (`fvim`)
- Added `fvim` binary (`src/bin/fvim.rs` + shared `src/lib.rs`), installed automatically alongside `foxvim` via `cargo install foxvim` (and symlinked in `PKGBUILD`).

## [0.1.5] - 2026-12-27

### Added
- **`dd`** in Normal mode — delete the current line (stores deleted line for paste with `p`).
- **`ca` (Choose All)** in Normal mode — instantly select the entire file in Visual Line mode (`cad` delete all, `cac` replace all, `cay` yank all).
- **Basic Visual mode**:
  - `v` (character-wise) and `V` (line-wise) selection with theme-aware highlighting and `VISUAL` / `V-LINE` status bar badge.
  - Navigation (`h`/`j`/`k`/`l`, arrow keys) to expand/shrink selection.
  - Selection actions: `d`/`x`/`Delete`/`Backspace` (delete), `c` (delete and enter Insert mode), `y` (yank), plus `p` in Normal mode to paste.
- Pending key indicator (`d`, `c`) in the bottom-right corner and underscore cursor feedback.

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
