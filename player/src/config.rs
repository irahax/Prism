//! Small persisted settings file.

use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, path::PathBuf};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Config {
    pub folders: Vec<PathBuf>,
    pub style: usize,
    pub volume: f64,
    pub shuffle: bool,
    pub repeat: u8,
    /// Per-file lyric timing correction in milliseconds.
    pub offsets: HashMap<String, i64>,
}

impl Default for Config {
    fn default() -> Self {
        Self { folders: Vec::new(), style: 0, volume: 0.8, shuffle: false, repeat: 0, offsets: HashMap::new() }
    }
}

fn file() -> PathBuf {
    gtk::glib::user_config_dir().join("prism-player/config.json")
}

impl Config {
    pub fn load() -> Self {
        fs::read(file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    pub fn save(&self) {
        let path = file();
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if let Ok(json) = serde_json::to_vec_pretty(self) {
            let tmp = path.with_extension("tmp");
            if fs::write(&tmp, json).is_ok() {
                let _ = fs::rename(tmp, path);
            }
        }
    }
}
