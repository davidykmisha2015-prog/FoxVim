use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::theme::Theme;

/// Minimal FoxVim config — stores only the active theme in `~/.config/foxvim/settings.lua`.
#[derive(Debug, Clone, Default)]
pub struct Config {
    pub theme: Theme,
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

    pub fn load() -> Self {
        match Self::default_path() {
            Some(path) => Self::load_from_path(&path),
            None => Self::default(),
        }
    }

    pub fn load_from_path(path: &Path) -> Self {
        let Ok(content) = fs::read_to_string(path) else {
            return Self::default();
        };
        let mut cfg = Self::default();
        for raw_line in content.lines() {
            let line = raw_line.split("--").next().unwrap_or("").trim();
            if let Some((lhs, rhs)) = line.split_once('=') {
                let key = lhs
                    .trim()
                    .strip_prefix("fox.opt.")
                    .unwrap_or_else(|| lhs.trim());
                if key == "theme" {
                    let val = rhs.trim().trim_matches('"').trim_matches('\'');
                    if let Some(t) = Theme::by_name(val) {
                        cfg.theme = t;
                    }
                }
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
        let content = format!(
            "-- FoxVim settings (auto-saved)\nfox.opt.theme = \"{}\"\n",
            self.theme.name
        );
        fs::write(path, content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_loads_theme() {
        let mut path = env::temp_dir();
        path.push(format!("foxvim_min_cfg_{}.lua", std::process::id()));

        let cfg = Config {
            theme: Theme::by_name("everforest-hard").unwrap(),
        };
        cfg.save_to_path(&path).unwrap();

        let loaded = Config::load_from_path(&path);
        assert_eq!(loaded.theme.name, "everforest-hard");

        let _ = fs::remove_file(&path);
    }
}
