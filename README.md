# FoxVim

A minimal, fast modal text editor inspired by Vim — written in **Rust**.

## Features

- **Minimal modal editing**: Normal, Insert, Command (`:`), and Search (`/`) modes
- **Rope-backed buffer** (`ropey`) with UTF-8 support
- **17 built-in TrueColor themes** via `:theme` (auto-saved to `~/.config/foxvim/settings.lua`)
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

## Usage

```bash
foxvim
foxvim path/to/file.txt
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
| `:theme <name\|next\|prev\|list>` | Switch colorscheme (auto-saved) |

## License

This project is licensed under the **GNU General Public License v3.0 (GPL-3.0)** — see the [LICENSE](LICENSE) file for details.
