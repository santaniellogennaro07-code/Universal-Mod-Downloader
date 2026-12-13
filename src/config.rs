//! Local settings and cover cache paths. Stored only on this PC, never sent anywhere.
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, io, path::PathBuf};

fn default_language() -> String {
    "en".to_string()
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Config {
    pub autostart: bool,
    #[serde(default = "default_language")]
    pub language: String,
    /// game id -> mod folder chosen by the user
    pub mod_paths: HashMap<String, String>,
    /// single game folders added by hand (offline copies)
    pub extra_game_folders: Vec<String>,
    /// folders that contain many games (scanned one level deep)
    pub scan_roots: Vec<String>,
    pub nexus_api_key: String,
    pub curseforge_api_key: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            autostart: false,
            language: default_language(),
            mod_paths: HashMap::new(),
            extra_game_folders: Vec::new(),
            scan_roots: Vec::new(),
            nexus_api_key: String::new(),
            curseforge_api_key: String::new(),
        }
    }
}

impl Config {
    fn path() -> Option<PathBuf> {
        directories::ProjectDirs::from("org", "UniversalModDownloader", "UniversalModDownloader")
            .map(|d| d.config_dir().join("config.json"))
    }

    pub fn covers_cache_dir() -> PathBuf {
        #[cfg(windows)]
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            return PathBuf::from(local)
                .join("UniversalModDownloader")
                .join("cache")
                .join("covers");
        }
        directories::ProjectDirs::from("org", "UniversalModDownloader", "UniversalModDownloader")
            .map(|d| d.cache_dir().join("covers"))
            .unwrap_or_else(|| {
                std::env::temp_dir()
                    .join("UniversalModDownloader")
                    .join("cache")
                    .join("covers")
            })
    }

    pub fn clear_covers_cache() -> io::Result<()> {
        let dir = Self::covers_cache_dir();
        if !dir.exists() {
            return Ok(());
        }
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                let _ = fs::remove_file(&path);
            }
        }
        Ok(())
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
