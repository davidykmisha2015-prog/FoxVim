# FoxVim

Сучасний консольний текстовий редактор у стилі Vim, написаний на **Rust** (з планами на конфігурацію та плагіни на **Lua**).

## Запуск та збірка

```bash
# Релізний білд (оптимізований бінарник у target/release/foxvim)
cargo build --release

# Запуск
./target/release/foxvim
./target/release/foxvim path/to/file.txt

# Або через cargo:
cargo run -- path/to/file.txt
```

## Автозбереження налаштувань

FoxVim автоматично зберігає обрану тему (`:theme ...`) та опції (`:set ...`) у `~/.config/foxvim/settings.lua` (у форматі Lua `fox.opt.*`) і підвантажує їх при кожному запуску. Команди: `:config`, `:config save`, `:config edit`.

## Фірмові фічі FoxVim

- **`ca` (Choose All)** у Normal-режимі — миттєво виділяє весь файл у Visual Line режимі (замість `ggVG`). Далі можна натиснути `y` (скопіювати все), `d` (видалити все), `c` (замінити весь файл) або `>` / `<` (відступи).
- **`:theme`** (або `:colorscheme` / `:colo`) — миттєве перемикання вбудованих TrueColor-тем:
  - `foxvim` (стандартна)
  - `gruvbox-dark` (`gruvbox`), `gruvbox-hard`, `gruvbox-soft`, `gruvbox-light`
  - `everforest-hard`, `everforest-medium` (`everforest`), `everforest-soft`, `everforest-light`
  - `catppuccin-mocha` (`catppuccin`), `catppuccin-macchiato`, `catppuccin-frappe`, `catppuccin-latte`
  - `tokyonight`, `dracula`, `nord`, `kanagawa`
  - Підтримується `:theme next`, `:theme prev`, `:theme list` та пробіли замість дефісів (наприклад `:theme everforest hard`, `:theme catppuccin mocha`).

## Основні клавіші (MVP)

- **Навігація**: `h j k l` (та стрілки), `w b e`, `0 ^ $`, `gg`, `G` / `<N>G`, `f/F/t/T` + `;` / `,`, `%`, `Ctrl-d/u/f/b`, префікси кількості (`5j`, `3w`).
- **Редагування**: `i a I A o O`, `x X s r{c} J`, `d/c/y` + motion (`dw`, `cw`, `d$`, `dd`, `yy`, `cc`), `>>` / `<<`, `p` / `P`, `u` / `Ctrl-r`.
- **Visual**: `v` (посимвольний), `V` (порядковий), `ca` (весь файл), `o` (змінити кінець виділення), `d c y > <`.
- **Пошук**: `/` (вперед), `?` (назад), `n` / `N`, `:noh`.
- **Команди (`:`)**: `:w [file]`, `:q`, `:q!`, `:wq`, `:x`, `:e <file>`, `:<номер_рядка>`, `:set number|nonumber|rnu|nornu|ic|noic|ai|noai|et|noet|ts=N`, `:help`.

## Тести

```bash
cargo test
```
