mod buffer;
mod config;
mod editor;
mod mode;
mod motion;
mod register;
mod theme;
mod ui;

use std::env;
use std::io::{self, BufWriter};
use std::panic;

use crossterm::cursor::SetCursorStyle;
use crossterm::event::{self, Event, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    self, disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};

use crate::buffer::Buffer;
use crate::config::Config;
use crate::editor::Editor;

struct TerminalGuard;

impl TerminalGuard {
    fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let mut stdout = io::stdout();
        let _ = execute!(stdout, SetCursorStyle::DefaultUserShape, LeaveAlternateScreen);
    }
}

fn install_panic_hook() {
    let original = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let _ = disable_raw_mode();
        let mut stdout = io::stdout();
        let _ = execute!(stdout, SetCursorStyle::DefaultUserShape, LeaveAlternateScreen);
        original(info);
    }));
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let (buffer, show_welcome) = match args.get(1) {
        Some(path) => (Buffer::from_file(path)?, false),
        None => (Buffer::new(), true),
    };

    install_panic_hook();
    let _guard = TerminalGuard::enter()?;

    let (cols, rows) = terminal::size()?;
    let mut editor = Editor::new(buffer, cols, rows);
    editor.config = Config::load();
    editor.persist_config = true;
    editor.show_welcome = show_welcome;
    let mut out = BufWriter::new(io::stdout());

    loop {
        ui::render(&editor, &mut out)?;
        if editor.should_quit {
            break;
        }

        match event::read()? {
            Event::Key(key) if key.kind == KeyEventKind::Press => {
                editor.handle_key(key);
            }
            Event::Resize(new_cols, new_rows) => {
                editor.resize(new_cols, new_rows);
            }
            _ => {}
        }
    }

    Ok(())
}
