pub mod buffer;
pub mod config;
pub mod editor;
pub mod syntax;
pub mod theme;
pub mod ui;

use std::env;
use std::io::{self, BufWriter};
use std::panic;

use crossterm::cursor::SetCursorStyle;
use crossterm::event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    self, disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};

use crate::buffer::Buffer;
use crate::config::Config;
use crate::editor::Editor;

struct TerminalGuard {
    mouse_enabled: bool,
}

impl TerminalGuard {
    fn enter(enable_mouse: bool) -> io::Result<Self> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;
        if enable_mouse {
            execute!(stdout, EnableMouseCapture)?;
        }
        Ok(Self {
            mouse_enabled: enable_mouse,
        })
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let mut stdout = io::stdout();
        if self.mouse_enabled {
            let _ = execute!(stdout, DisableMouseCapture);
        }
        let _ = execute!(stdout, SetCursorStyle::DefaultUserShape, LeaveAlternateScreen);
    }
}

fn install_panic_hook() {
    let original = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let _ = disable_raw_mode();
        let mut stdout = io::stdout();
        let _ = execute!(
            stdout,
            DisableMouseCapture,
            SetCursorStyle::DefaultUserShape,
            LeaveAlternateScreen
        );
        original(info);
    }));
}

pub fn run() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let config = Config::load_or_create();
    let (buffer, show_welcome) = match args.get(1) {
        Some(path) => (Buffer::from_file(path)?, false),
        None => (Buffer::new(), config.welcome),
    };

    install_panic_hook();
    let mut guard = TerminalGuard::enter(config.hover_hints)?;

    let (cols, rows) = terminal::size()?;
    let mut editor = Editor::new(buffer, cols, rows);
    editor.help_hover_enabled = config.hover_hints;
    editor.config = config;
    editor.persist_config = true;
    editor.show_welcome = show_welcome;
    let mut out = BufWriter::new(io::stdout());

    loop {
        if editor.help_hover_enabled != guard.mouse_enabled {
            let mut stdout = io::stdout();
            if editor.help_hover_enabled {
                execute!(stdout, EnableMouseCapture)?;
            } else {
                execute!(stdout, DisableMouseCapture)?;
            }
            guard.mouse_enabled = editor.help_hover_enabled;
        }

        ui::render(&editor, &mut out)?;
        if editor.should_quit {
            break;
        }

        match event::read()? {
            Event::Key(key) if key.kind == KeyEventKind::Press => {
                editor.handle_key(key);
            }
            Event::Mouse(mouse) => {
                editor.handle_mouse(mouse);
            }
            Event::Resize(new_cols, new_rows) => {
                editor.resize(new_cols, new_rows);
            }
            _ => {}
        }
    }

    Ok(())
}
