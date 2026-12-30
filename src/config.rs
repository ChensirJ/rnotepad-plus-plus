use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    pub font_size: f32,
    pub theme: String,
    pub tab_width: usize,
    pub word_wrap: bool,
    pub keymap: String,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            font_size: 14.0,
            theme: "system".into(),
            tab_width: 4,
            word_wrap: false,
            keymap: "default".into(),
        }
    }
}
impl Config {
    pub fn normalized(mut self) -> Self {
        if !self.font_size.is_finite() || self.font_size < 6.0 {
            self.font_size = 14.0;
        }
        self.tab_width = self.tab_width.clamp(1, 16);
        if !matches!(self.theme.as_str(), "system" | "dark" | "light") {
            self.theme = "dark".into();
        }
        if !matches!(self.keymap.as_str(), "default" | "emacs" | "vim") {
            self.keymap = "default".into();
        }
        self
    }
    pub fn path() -> Option<PathBuf> {
        std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".rnotepad-plus-plus.json"))
    }
    pub fn load() -> Self {
        Self::path()
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .map(Self::normalized)
            .unwrap_or_default()
    }
    pub fn save(&self) -> io::Result<()> {
        if let Some(path) = Self::path() {
            fs::write(path, serde_json::to_vec_pretty(self).unwrap())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Config;

    #[test]
    fn normalizes_persisted_settings() {
        let config = Config {
            font_size: f32::NAN,
            theme: "unknown".into(),
            tab_width: 100,
            word_wrap: true,
            keymap: "unknown".into(),
        }
        .normalized();
        assert_eq!(config.font_size, 14.0);
        assert_eq!(config.theme, "dark");
        assert_eq!(config.tab_width, 16);
        assert!(config.word_wrap);
        assert_eq!(config.keymap, "default");
    }
}
