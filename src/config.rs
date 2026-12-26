use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::theme::Theme;

/// Runtime configuration for FoxVim.
/// Stored in Lua assignment syntax (`~/.config/foxvim/settings.lua`) so it is
/// immediately persistent today and natively compatible with Stage 2 Lua (`init.lua`).
#[derive(Debug, Clone)]
pub struct Config {
    pub number: bool,
    pub relative_number: bool,
    pub tab_stop: usize,
    pub expand_tab: bool,
    pub auto_indent: bool,
    pub ignore_case: bool,
    pub scroll_off: usize,
    pub theme: Theme,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            number: true,
            relative_number: false,
            tab_stop: 4,
            expand_tab: true,
            auto_indent: true,
            ignore_case: false,
            scroll_off: 3,
            theme: Theme::default(),
        }
    }
}

impl Config {
    /// Returns `~/.config/foxvim/settings.lua` (respecting `XDG_CONFIG_HOME`).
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
        match fs::read_to_string(path) {
            Ok(content) => Self::parse_from_str(&content),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) -> io::Result<PathBuf> {
        let path = Self::default_path().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "Could not determine config directory (HOME / XDG_CONFIG_HOME unset)",
            )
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
            "-- FoxVim settings (auto-saved)\n\
             fox.opt.theme = \"{}\"\n\
             fox.opt.number = {}\n\
             fox.opt.relativenumber = {}\n\
             fox.opt.tabstop = {}\n\
             fox.opt.expandtab = {}\n\
             fox.opt.autoindent = {}\n\
             fox.opt.ignorecase = {}\n\
             fox.opt.scrolloff = {}\n",
            self.theme.name,
            self.number,
            self.relative_number,
            self.tab_stop,
            self.expand_tab,
            self.auto_indent,
            self.ignore_case,
            self.scroll_off,
        )
    }

    pub fn parse_from_str(content: &str) -> Self {
        let mut cfg = Self::default();
        for raw_line in content.lines() {
            // Strip Lua comments `-- ...`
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
            let val = rhs.trim().trim_end_matches(';').trim();
            let unquoted = val
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .or_else(|| val.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
                .unwrap_or(val);

            match key {
                "theme" => {
                    if let Some(t) = Theme::by_name(unquoted) {
                        cfg.theme = t;
                    }
                }
                "number" | "nu" => {
                    if let Ok(b) = unquoted.parse::<bool>() {
                        cfg.number = b;
                    }
                }
                "relativenumber" | "relative_number" | "rnu" => {
                    if let Ok(b) = unquoted.parse::<bool>() {
                        cfg.relative_number = b;
                    }
                }
                "tabstop" | "tab_stop" | "ts" => {
                    if let Ok(n) = unquoted.parse::<usize>() {
                        if (1..=16).contains(&n) {
                            cfg.tab_stop = n;
                        }
                    }
                }
                "expandtab" | "expand_tab" | "et" => {
                    if let Ok(b) = unquoted.parse::<bool>() {
                        cfg.expand_tab = b;
                    }
                }
                "autoindent" | "auto_indent" | "ai" => {
                    if let Ok(b) = unquoted.parse::<bool>() {
                        cfg.auto_indent = b;
                    }
                }
                "ignorecase" | "ignore_case" | "ic" => {
                    if let Ok(b) = unquoted.parse::<bool>() {
                        cfg.ignore_case = b;
                    }
                }
                "scrolloff" | "scroll_off" | "so" => {
                    if let Ok(n) = unquoted.parse::<usize>() {
                        cfg.scroll_off = n;
                    }
                }
                _ => {}
            }
        }
        cfg
    }

    /// Apply a `:set <option>` argument (e.g. `number`, `nonumber`, `rnu`, `ts=2`).
    /// Returns `(message, changed)`.
    pub fn apply_set_option(&mut self, raw: &str) -> Result<(String, bool), String> {
        let opt = raw.trim();
        if opt.is_empty() {
            return Ok((
                format!(
                    "theme={} nu={} rnu={} ts={} et={} ai={} ic={} so={}",
                    self.theme.name,
                    self.number,
                    self.relative_number,
                    self.tab_stop,
                    self.expand_tab,
                    self.auto_indent,
                    self.ignore_case,
                    self.scroll_off
                ),
                false,
            ));
        }

        if let Some((key, val)) = opt.split_once('=') {
            let key = key.trim();
            let val = val.trim();
            return match key {
                "tabstop" | "ts" => {
                    let n: usize = val
                        .parse()
                        .map_err(|_| format!("Invalid number for {key}: {val}"))?;
                    if n == 0 || n > 16 {
                        return Err("tabstop must be between 1 and 16".to_string());
                    }
                    self.tab_stop = n;
                    Ok((format!("tabstop={n}"), true))
                }
                "scrolloff" | "so" => {
                    let n: usize = val
                        .parse()
                        .map_err(|_| format!("Invalid number for {key}: {val}"))?;
                    self.scroll_off = n;
                    Ok((format!("scrolloff={n}"), true))
                }
                _ => Err(format!("Unknown option: {key}")),
            };
        }

        match opt {
            "number" | "nu" => {
                self.number = true;
                Ok(("number".to_string(), true))
            }
            "nonumber" | "nonu" => {
                self.number = false;
                Ok(("nonumber".to_string(), true))
            }
            "relativenumber" | "rnu" => {
                self.relative_number = true;
                Ok(("relativenumber".to_string(), true))
            }
            "norelativenumber" | "nornu" => {
                self.relative_number = false;
                Ok(("norelativenumber".to_string(), true))
            }
            "expandtab" | "et" => {
                self.expand_tab = true;
                Ok(("expandtab".to_string(), true))
            }
            "noexpandtab" | "noet" => {
                self.expand_tab = false;
                Ok(("noexpandtab".to_string(), true))
            }
            "autoindent" | "ai" => {
                self.auto_indent = true;
                Ok(("autoindent".to_string(), true))
            }
            "noautoindent" | "noai" => {
                self.auto_indent = false;
                Ok(("noautoindent".to_string(), true))
            }
            "ignorecase" | "ic" => {
                self.ignore_case = true;
                Ok(("ignorecase".to_string(), true))
            }
            "noignorecase" | "noic" => {
                self.ignore_case = false;
                Ok(("noignorecase".to_string(), true))
            }
            _ => Err(format!("Unknown option: {opt}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_save_and_load_lua_settings() {
        let mut cfg = Config::default();
        cfg.theme = Theme::by_name("everforest-hard").unwrap();
        cfg.relative_number = true;
        cfg.tab_stop = 2;
        cfg.ignore_case = true;
        cfg.scroll_off = 5;

        let serialized = cfg.to_lua_string();
        let parsed = Config::parse_from_str(&serialized);

        assert_eq!(parsed.theme.name, "everforest-hard");
        assert!(parsed.relative_number);
        assert_eq!(parsed.tab_stop, 2);
        assert!(parsed.ignore_case);
        assert_eq!(parsed.scroll_off, 5);
        assert_eq!(parsed.number, cfg.number);
    }

    #[test]
    fn save_to_temp_file_and_reload() {
        let mut path = env::temp_dir();
        path.push(format!("foxvim_test_cfg_{}.lua", std::process::id()));

        let mut cfg = Config::default();
        cfg.theme = Theme::by_name("catppuccin-mocha").unwrap();
        cfg.expand_tab = false;
        cfg.save_to_path(&path).unwrap();

        let loaded = Config::load_from_path(&path);
        assert_eq!(loaded.theme.name, "catppuccin-mocha");
        assert!(!loaded.expand_tab);

        let _ = fs::remove_file(&path);
    }
}
