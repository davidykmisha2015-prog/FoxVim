use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::theme::Theme;

/// FoxVim configuration stored in Lua syntax at `~/.config/foxvim/settings.lua`.
#[derive(Debug, Clone)]
pub struct Config {
    pub theme: Theme,
    pub number: bool,
    pub tab_stop: usize,
    pub welcome: bool,
    pub hover_hints: bool,
    pub syntax: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme: Theme::default(),
            number: true,
            tab_stop: 4,
            welcome: true,
            hover_hints: false,
            syntax: true,
        }
    }
}

impl Config {
    pub fn default_path() -> Option<PathBuf> {
        if let Some(xdg) = env::var_os("XDG_CONFIG_HOME") {
            if !xdg.is_empty() {
                return Some(PathBuf::from(xdg).join("foxvim").join("settings.lua"));
            }
        }
        env::var_os("HOME")
            .filter(|h| !h.is_empty())
            .map(|home| {
                PathBuf::from(home)
                    .join(".config")
                    .join("foxvim")
                    .join("settings.lua")
            })
    }

    /// Loads config from `~/.config/foxvim/settings.lua`.
    /// If the file does not exist yet, creates a default annotated `settings.lua` so the user
    /// can inspect and edit it right away.
    pub fn load_or_create() -> Self {
        let Some(path) = Self::default_path() else {
            return Self::default();
        };
        if path.exists() {
            Self::load_from_path(&path)
        } else {
            let cfg = Self::default();
            let _ = cfg.save_to_path(&path);
            cfg
        }
    }

    pub fn load_from_path(path: &Path) -> Self {
        let Ok(content) = fs::read_to_string(path) else {
            return Self::default();
        };
        Self::parse_from_str(&content)
    }

    pub fn parse_from_str(content: &str) -> Self {
        let mut cfg = Self::default();
        for raw_line in content.lines() {
            let line = raw_line.split("--").next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let Some((lhs, rhs)) = line.split_once('=') else {
                continue;
            };
            let key = lhs
                .trim()
                .strip_prefix("fox.opt.")
                .unwrap_or_else(|| lhs.trim());
            let val = rhs
                .trim()
                .trim_end_matches(';')
                .trim()
                .trim_matches('"')
                .trim_matches('\'');

            match key {
                "theme" => {
                    if let Some(t) = Theme::by_name(val) {
                        cfg.theme = t;
                    }
                }
                "number" | "nu" => {
                    if let Ok(b) = val.parse::<bool>() {
                        cfg.number = b;
                    }
                }
                "tab_stop" | "tabstop" | "ts" => {
                    if let Ok(n) = val.parse::<usize>() {
                        if (1..=16).contains(&n) {
                            cfg.tab_stop = n;
                        }
                    }
                }
                "welcome" => {
                    if let Ok(b) = val.parse::<bool>() {
                        cfg.welcome = b;
                    }
                }
                "hover_hints" => {
                    if let Ok(b) = val.parse::<bool>() {
                        cfg.hover_hints = b;
                    }
                }
                "syntax" => {
                    if let Ok(b) = val.parse::<bool>() {
                        cfg.syntax = b;
                    }
                }
                _ => {}
            }
        }
        cfg
    }

    pub fn save(&self) -> io::Result<PathBuf> {
        let path = Self::default_path().ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "HOME / XDG_CONFIG_HOME not set")
        })?;
        self.save_to_path(&path)?;
        Ok(path)
    }

    pub fn save_to_path(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, self.to_lua_string())
    }

    pub fn to_lua_string(&self) -> String {
        format!(
            "-- FoxVim settings (~/.config/foxvim/settings.lua)\n\
             fox.opt.theme = \"{}\"        -- colorscheme (see :theme list)\n\
             fox.opt.number = {}           -- show line numbers\n\
             fox.opt.tab_stop = {}         -- spaces per Tab (1..16)\n\
             fox.opt.welcome = {}          -- show welcome screen when opened without a file\n\
             fox.opt.hover_hints = {}      -- start with :h hover config hints enabled\n\
             fox.opt.syntax = {}           -- enable syntax highlighting (Rust, Python, Zig, C++, Lua, Nix, Config)\n",
            self.theme.name,
            self.number,
            self.tab_stop,
            self.welcome,
            self.hover_hints,
            self.syntax
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_loads_all_settings() {
        let mut path = env::temp_dir();
        path.push(format!("foxvim_v016_cfg_{}.lua", std::process::id()));

        let cfg = Config {
            theme: Theme::by_name("everforest-hard").unwrap(),
            number: false,
            tab_stop: 2,
            welcome: false,
            hover_hints: true,
            syntax: false,
        };
        cfg.save_to_path(&path).unwrap();

        let loaded = Config::load_from_path(&path);
        assert_eq!(loaded.theme.name, "everforest-hard");
        assert!(!loaded.number);
        assert_eq!(loaded.tab_stop, 2);
        assert!(!loaded.welcome);
        assert!(loaded.hover_hints);
        assert!(!loaded.syntax);

        let _ = fs::remove_file(&path);
    }
}
