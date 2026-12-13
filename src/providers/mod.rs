//! Mod providers. To add one: new file, implement `ModProvider`, add it to `all()`.
pub mod curseforge;
pub mod modrinth;
pub mod nexus;

use crate::{config::Config, games::Game};
use serde_json::Value;
use std::{
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
    time::Duration,
};

pub type Res<T> = Result<T, String>;

#[derive(Clone, Debug, Default)]
pub struct ModEntry {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub downloads: u64,
    /// newest version label, if the provider gives one
    pub version: String,
    /// all known versions (e.g. game versions), used by the version filter
    pub versions: Vec<String>,
    pub file_name: String,
    pub url: String,
}

pub trait ModProvider: Send + Sync {
    fn name(&self) -> &'static str;
    /// Number of mods for this game. `Ok(None)` = provider does not have this game.
    fn mod_count(&self, game: &Game) -> Res<Option<u64>>;
    fn popular(&self, game: &Game, limit: usize) -> Res<Vec<ModEntry>>;
    fn search(&self, game: &Game, query: &str, limit: usize) -> Res<Vec<ModEntry>>;
    /// Direct download into `dest`. Default: not allowed, user opens the site.
    fn download(&self, _m: &ModEntry, _dest: &Path) -> Res<PathBuf> {
        Err("Direct download not offered for this provider. Use 'Open page'.".into())
    }
    fn can_download(&self) -> bool {
        false
    }
}

pub fn all(cfg: &Config) -> Vec<Arc<dyn ModProvider>> {
    vec![
        Arc::new(modrinth::Modrinth),
        Arc::new(curseforge::CurseForge::new(cfg.curseforge_api_key.clone())),
        Arc::new(nexus::Nexus::new(cfg.nexus_api_key.clone())),
    ]
}

/// Single shared HTTP client with minimal rustls TLS and bounded idle connections.
pub fn agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| {
        ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(20))
            .max_idle_connections(4)
            .max_idle_connections_per_host(2)
            .user_agent("UniversalModDownloader/0.2.0 (open source; github.com/OWNER/universal-mod-downloader)")
            .build()
    })
}

pub fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

pub fn s(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}

/// lowercase letters+digits only, for loose name matching
pub fn norm(x: &str) -> String {
    x.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}

/// "sodium 1.20.1" -> ("sodium", Some("1.20.1"))
pub fn split_query(q: &str) -> (String, Option<String>) {
    let mut text = vec![];
    let mut ver = None;
    for t in q.split_whitespace() {
        let core = t.strip_prefix('v').unwrap_or(t);
        let is_ver = core.contains('.')
            && core.chars().next().map_or(false, |c| c.is_ascii_digit())
            && core.chars().all(|c| c.is_ascii_digit() || c == '.');
        if is_ver && ver.is_none() {
            ver = Some(core.to_string());
        } else {
            text.push(t);
        }
    }
    (text.join(" "), ver)
}

/// Keep entries that match the version. Entries with no version info are kept.
pub fn filter_version(list: Vec<ModEntry>, ver: Option<&str>) -> Vec<ModEntry> {
    let Some(v) = ver else { return list };
    list.into_iter()
        .filter(|e| {
            let unknown = e.version.is_empty() && e.versions.is_empty() && e.file_name.is_empty();
            unknown
                || e.version.contains(v)
                || e.file_name.contains(v)
                || e.versions.iter().any(|x| x == v || x.starts_with(&format!("{v}.")))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_version_from_text() {
        assert_eq!(split_query("sodium 1.20.1"), ("sodium".into(), Some("1.20.1".into())));
        assert_eq!(split_query("v1.2"), ("".into(), Some("1.2".into())));
        assert_eq!(split_query("jei"), ("jei".into(), None));
        assert_eq!(split_query("mod2 3"), ("mod2 3".into(), None));
    }

    #[test]
    fn version_filter_keeps_unknown_and_matching() {
        let mk = |v: &str, vs: &[&str]| ModEntry {
            version: v.into(),
            versions: vs.iter().map(|x| x.to_string()).collect(),
            ..Default::default()
        };
        let list = vec![
            mk("1.20.1", &[]),
            mk("1.19", &["1.19", "1.18"]),
            mk("", &[]),
            mk("", &["1.20.1", "1.21"]),
        ];
        assert_eq!(filter_version(list, Some("1.20.1")).len(), 3);
    }

    #[test]
    fn norm_is_loose() {
        assert_eq!(norm("The Elder Scrolls V: Skyrim"), "theelderscrollsvskyrim");
    }
}
