# Changelog

All notable changes to **FoxVim** will be documented in this file.

## [0.1.0] - 2026-12-26

### Added
- Minimal modal editor core in Rust (`Normal`, `Insert`, `Command`, `Search` modes).
- Rope-backed UTF-8 text buffer (`ropey`) with basic editing (`h/j/k/l`, arrows, `i/a/o`, `x`, `Backspace`, `Delete`, `Enter`, `Tab`).
- Essential Ex commands: `:w`, `:wq`, `:q`, `:q!`, and `:theme`.
- Forward search (`/`) with match highlighting and `n` to jump to the next match.
- 17 built-in TrueColor themes (`foxvim`, `gruvbox-*`, `everforest-*`, `catppuccin-*`, `tokyonight`, `dracula`, `nord`, `kanagawa`) with auto-saved theme preference in `~/.config/foxvim/settings.lua`.
- Adaptive ASCII welcome screen with live theme switching.
- Optimized release build profile (`cargo build --release`).
