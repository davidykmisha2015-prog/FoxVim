# FoxVim

A minimal, fast modal text editor inspired by Vim — written in **Rust**.

## Features

- **Minimal modal editing**: Normal, Insert, Visual (`v` / `V`), Command (`:`), and Search (`/`) modes
- **Rope-backed buffer** (`ropey`) with UTF-8 support
- **Syntax highlighting for 6 languages**: **Python**, **Zig**, **Rust**, **C++**, **Lua**, and **Config files** (`.toml`, `.ini`, `.conf`, `.yaml`, `.json`, `PKGBUILD`, `settings.lua`)
- **19 built-in TrueColor themes** via `:theme` — including **Kanagawa** (`kanagawa-wave`, `kanagawa-dragon`, `kanagawa-lotus`), Gruvbox, Everforest, Catppuccin, TokyoNight, Dracula, Nord
- **Interactive hover-to-config hints (`:h`)**: run `:h` in Command mode to enable hover mode, then point your mouse at any UI element to see the exact `fox.opt.*` setting to edit in `settings.lua`
- **Short alias `fvim`**: launches FoxVim just like `foxvim`
- **Adaptive ASCII welcome screen** with live theme preview

## Installation

### Cargo (crates.io — Linux / macOS / Windows)

```bash
cargo install foxvim
```

### Arch Linux (from PKGBUILD)

```bash
git clone https://github.com/davidykmisha2015-prog/FoxVim.git
cd FoxVim
makepkg -si
```

### Building from Source

```bash
git clone https://github.com/davidykmisha2015-prog/FoxVim.git
cd FoxVim
cargo build --release
mkdir -p ~/.local/bin
cp target/release/foxvim ~/.local/bin/foxvim
```

### Binary
If you can't build from source/makepkg or cargo.Use binary
BINARY IN RELEASE
[Latest Release](https://github.com/davidykmisha2015-prog/FoxVim/releases/latest)

## Usage

```bash
foxvim              # or: fvim
foxvim file.txt     # or: fvim file.txt
```

## Configuration (`~/.config/foxvim/settings.lua`)

FoxVim automatically creates `~/.config/foxvim/settings.lua` on first launch. Type `:h` in Command mode and hover your mouse over any part of the editor to see which option controls it:

```lua
-- FoxVim settings (~/.config/foxvim/settings.lua)
fox.opt.theme = "foxvim"        -- colorscheme (see :theme list)
fox.opt.number = true           -- show line numbers
fox.opt.tab_stop = 4            -- spaces per Tab (1..16)
fox.opt.welcome = true          -- show welcome screen when opened without a file
fox.opt.hover_hints = false     -- start with :h hover config hints enabled
fox.opt.syntax = true           -- enable syntax highlighting (Rust, Python, Zig, C++, Lua, Config)
```

## Controls

| Keys / Command | Action |
| :--- | :--- |
| `h` `j` `k` `l` / Arrows | Move cursor |
| `i` / `a` / `o` | Enter Insert mode |
| `x` | Delete character under cursor |
| `dd` | Delete current line |
| `v` / `V` | Visual (char) / Visual Line mode (`d`/`x` delete, `c` replace, `y` yank) |
| `ca` | **Choose All** — select the entire file in Visual Line mode |
| `p` | Paste last yanked or deleted text/line |
| `Esc` | Return to Normal mode / clear search highlight |
| `/<text>` + `Enter` | Search forward (`n` for next match) |
| `:w [file]` | Save file |
| `:wq [file]` | Save and quit |
| `:q` / `:q!` | Quit / force quit |
| `:h` | Toggle interactive hover-to-config help mode |
| `:theme <name\|next\|prev\|list>` | Switch colorscheme (auto-saved) |

## License

This project is licensed under the **GNU General Public License v3.0 (GPL-3.0)** — see the [LICENSE](LICENSE) file for details.
