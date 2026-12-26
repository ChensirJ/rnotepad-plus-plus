use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Session {
    pub paths: Vec<PathBuf>,
}

impl Session {
    pub fn default_path() -> Option<PathBuf> {
        std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(|home| PathBuf::from(home).join(".rnotepad-plus-plus-session.json"))
    }
    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|contents| serde_json::from_str(&contents).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, serde_json::to_vec_pretty(self).unwrap())
    }

    pub fn existing_paths(&self) -> impl Iterator<Item = &PathBuf> {
        self.paths.iter().filter(|path| path.is_file())
    }
}

#[cfg(test)]
mod tests {
    use super::Session;
    use std::fs;

    #[test]
    fn round_trips_and_filters_missing_documents() {
        let root = std::env::temp_dir().join(format!("rnotepad_session_{}", std::process::id()));
        let existing = root.join("existing.txt");
        let session_file = root.join("session.json");
        fs::create_dir_all(&root).unwrap();
        fs::write(&existing, "session").unwrap();
        let session = Session {
            paths: vec![existing.clone(), root.join("missing.txt")],
        };
        session.save(&session_file).unwrap();
        let loaded = Session::load(&session_file);
        assert_eq!(loaded, session);
        assert_eq!(loaded.existing_paths().count(), 1);
        fs::remove_dir_all(root).unwrap();
    }
}
