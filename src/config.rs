//! Local settings. Stored only on this PC, never sent anywhere.
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, path::PathBuf};

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Config {
    pub autostart: bool,
    /// game id -> mod folder chosen by the user
    pub mod_paths: HashMap<String, String>,
    /// single game folders added by hand (offline copies)
    pub extra_game_folders: Vec<String>,
    /// folders that contain many games (scanned one level deep)
    pub scan_roots: Vec<String>,
    pub nexus_api_key: String,
    pub curseforge_api_key: String,
}

impl Config {
    fn path() -> Option<PathBuf> {
        directories::ProjectDirs::from("org", "UniversalModDownloader", "UniversalModDownloader")
            .map(|d| d.config_dir().join("config.json"))
    }

    pub fn load() -> Self {
        Self::path()
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if let Some(p) = Self::path() {
            if let Some(d) = p.parent() {
                let _ = fs::create_dir_all(d);
            }
            if let Ok(s) = serde_json::to_string_pretty(self) {
                let _ = fs::write(p, s);
            }
        }
    }
}
