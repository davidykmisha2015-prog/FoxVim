# Changelog

All notable changes to **FoxVim** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.9] - 2027-01-01

Minor update adding full **NixOS / Nix Flakes** support (`flake.nix`) and built-in **Nix** syntax highlighting.

### Added

#### NixOS & Nix Flake Support (`flake.nix`)
- Reproducible Nix flake using `rustPlatform.buildRustPackage` + `Cargo.lock` (installs both `foxvim` and `fvim`).
- Outputs for `x86_64-linux`, `aarch64-linux`, `x86_64-darwin`, and `aarch64-darwin`:
  - `packages.default` / `packages.foxvim`
  - `apps.default` / `apps.foxvim` / `apps.fvim` (`nix run github:davidykmisha2015-prog/FoxVim`)
  - `overlays.default` / `overlays.foxvim`
  - `nixosModules.default` (`programs.foxvim.enable`, `programs.foxvim.defaultEditor`, `programs.foxvim.package`)
  - `homeManagerModules.default` (optional declarative `settings.lua` generation via `manageConfig` + `settings.*`)
  - `devShells.default` with `cargo`, `rustc`, `rustfmt`, `clippy`, and `rust-analyzer`

#### Nix Syntax Highlighting (`src/syntax.rs`)
- Added **Nix** (`Language::Nix`) as the 7th built-in language for `.nix` files (`flake.nix`, `configuration.nix`, `default.nix`, `home.nix`, etc.).
- Highlights Nix keywords (`let`, `in`, `with`, `inherit`, `rec`, `if`, `then`, `else`, `assert`, `or`, `true`, `false`, `null`), core bindings (`pkgs`, `lib`, `self`, `inputs`, `config`, `builtins`, `stdenv`, `rustPlatform`, `nixpkgs`), attribute keys & lambda params, builtin/nixpkgs functions, double-quoted `"..."` and indented `''...''` strings with `${...}` interpolation, search paths (`<nixpkgs>`), path literals (`./Cargo.lock`, `/etc/nixos/...`), ellipsis (`...`), numbers, and `#` / `/* ... */` comments.
- Added `flake.lock` to Config file auto-detection.

## [0.1.7] - 2026-12-28

Minor update adding built-in syntax highlighting for 6 languages and the full **Kanagawa** theme family.

### Added

#### Syntax Highlighting (6 Languages)
- Lightweight, zero-dependency, UTF-8-safe tokenizer (`src/syntax.rs`) highlighting keywords, types, strings, numbers, comments, functions, and macros/directives/sections:
  - **Python** (`.py`, `.pyi`, `.pyw`) — keywords, builtins, `@decorators`, prefixed strings (`f"..."`, `r"..."`), `#` comments.
  - **Zig** (`.zig`, `.zon`) — keywords, primitive types, `@builtins` (`@import`, `@as`, ...), `//` comments.
  - **Rust** (`.rs`) — keywords, types, lifetimes (`'a`), macros (`println!`), attributes (`#[...]`), `//` & `/* ... */` comments.
  - **C++** (`.cpp`, `.cc`, `.cxx`, `.hpp`, `.h`, `.c`) — keywords, standard types, preprocessor directives (`#include <...>`), `//` & `/* ... */` comments.
  - **Lua** (`.lua`) — keywords, builtins (`fox`, `opt`, `table`, `string`, ...), `--` comments, strings.
  - **Config files** (`.toml`, `.ini`, `.cfg`, `.conf`, `.yaml`, `.yml`, `.json`, `.env`, `Cargo.lock`, `PKGBUILD`, `.gitignore`) — `[section]` headers, keys, strings, booleans, numbers, `#`/`;` comments.
- Active language indicator in the status bar (e.g. `Rust │ kanagawa-wave │ 12:5`).
- Configurable via `fox.opt.syntax = true` in `~/.config/foxvim/settings.lua` (also surfaced in `:h` hover hints).

#### Kanagawa Theme Family & Syntax Palettes
- Expanded **Kanagawa** into all 3 official variants:
  - `kanagawa-wave` (alias `kanagawa`, `wave`)
  - `kanagawa-dragon` (alias `dragon`)
  - `kanagawa-lotus` (alias `lotus`)
- Added dedicated TrueColor syntax palettes (`syn_keyword`, `syn_type`, `syn_string`, `syn_number`, `syn_comment`, `syn_function`, `syn_macro`) across all **19** built-in themes.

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
