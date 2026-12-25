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
            theme: "dark".into(),
            tab_width: 4,
            word_wrap: false,
            keymap: "default".into(),
        }
    }
}
impl Config {
    pub fn path() -> Option<PathBuf> {
        std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".rnotepad-plus-plus.json"))
    }
    pub fn load() -> Self {
        Self::path()
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }
    pub fn save(&self) -> io::Result<()> {
        if let Some(path) = Self::path() {
            fs::write(path, serde_json::to_vec_pretty(self).unwrap())?;
        }
        Ok(())
    }
}
