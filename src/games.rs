//! Game detection: Steam, Epic, GOG, Minecraft + offline folders chosen by the user.
use crate::config::Config;
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug)]
pub struct Game {
    pub id: String,
    pub name: String,
    pub source: &'static str,
    pub dir: PathBuf,
}

pub fn detect(cfg: &Config) -> Vec<Game> {
    let mut v = Vec::new();
    v.extend(steam());
    v.extend(epic());
    v.extend(gog());
    v.extend(minecraft());
    for f in &cfg.extra_game_folders {
        let p = PathBuf::from(f);
        if p.is_dir() {
            v.push(local_game(&p));
        }
    }
    for r in &cfg.scan_roots {
        scan_root(Path::new(r), &mut v);
    }
    let mut seen = HashSet::new();
    v.retain(|g| seen.insert(g.id.clone()));
    v.sort_by_key(|g| g.name.to_lowercase());
    v
}

fn local_game(p: &Path) -> Game {
    let name = p
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| p.display().to_string());
    Game {
        id: format!("local:{}", p.to_string_lossy().to_lowercase()),
        name,
        source: "Offline",
        dir: p.to_path_buf(),
    }
}

fn scan_root(root: &Path, out: &mut Vec<Game>) {
    let Ok(rd) = fs::read_dir(root) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if !p.is_dir() {
            continue;
        }
        let has_exe = fs::read_dir(&p)
            .map(|d| {
                d.flatten()
                    .any(|f| f.path().extension().map_or(false, |x| x.eq_ignore_ascii_case("exe")))
            })
            .unwrap_or(false);
        if has_exe {
            out.push(local_game(&p));
        }
    }
}

/// Reads `"key"   "value"` from Valve KeyValues text.
fn vdf_value(txt: &str, key: &str) -> Option<String> {
    for line in txt.lines() {
        let t: Vec<&str> = line.split('"').collect();
        if t.len() >= 4 && t[1].eq_ignore_ascii_case(key) {
            return Some(t[3].replace("\\\\", "\\"));
        }
    }
    None
}

#[cfg(windows)]
fn steam_root() -> Option<PathBuf> {
    use winreg::{enums::*, RegKey};
    if let Ok(k) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Software\Valve\Steam") {
        if let Ok(p) = k.get_value::<String, _>("SteamPath") {
            return Some(PathBuf::from(p));
        }
    }
    Some(PathBuf::from(r"C:\Program Files (x86)\Steam"))
}
#[cfg(not(windows))]
fn steam_root() -> Option<PathBuf> {
    None
}

fn steam_libraries() -> Vec<PathBuf> {
    let Some(root) = steam_root() else { return vec![] };
    let mut libs = vec![root.clone()];
    if let Ok(txt) = fs::read_to_string(root.join("steamapps").join("libraryfolders.vdf")) {
        for line in txt.lines() {
            let t: Vec<&str> = line.split('"').collect();
            if t.len() >= 4 && t[1] == "path" {
                libs.push(PathBuf::from(t[3].replace("\\\\", "\\")));
            }
        }
    }
    libs.sort();
    libs.dedup();
    libs
}

fn steam() -> Vec<Game> {
    let mut out = vec![];
    for lib in steam_libraries() {
        let apps = lib.join("steamapps");
        let Ok(rd) = fs::read_dir(&apps) else { continue };
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            if !(n.starts_with("appmanifest_") && n.ends_with(".acf")) {
                continue;
            }
            let Ok(txt) = fs::read_to_string(e.path()) else { continue };
            let (Some(appid), Some(name), Some(dir)) = (
                vdf_value(&txt, "appid"),
                vdf_value(&txt, "name"),
                vdf_value(&txt, "installdir"),
            ) else {
                continue;
            };
            if name.starts_with("Steamworks") || name.starts_with("Proton") || name.starts_with("Steam Linux") {
                continue;
            }
            let path = apps.join("common").join(dir);
            if path.is_dir() {
                out.push(Game { id: format!("steam:{appid}"), name, source: "Steam", dir: path });
            }
        }
    }
    out
}

fn epic() -> Vec<Game> {
    let base = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".into());
    let dir = Path::new(&base).join("Epic").join("EpicGamesLauncher").join("Data").join("Manifests");
    let Ok(rd) = fs::read_dir(dir) else { return vec![] };
    let mut out = vec![];
    for e in rd.flatten() {
        if e.path().extension().map_or(true, |x| x != "item") {
            continue;
        }
        let Ok(txt) = fs::read_to_string(e.path()) else { continue };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) else { continue };
        let (Some(name), Some(loc)) = (v["DisplayName"].as_str(), v["InstallLocation"].as_str()) else {
            continue;
        };
        let app = v["AppName"].as_str().unwrap_or(name);
        let p = PathBuf::from(loc);
        if p.is_dir() {
            out.push(Game { id: format!("epic:{app}"), name: name.to_string(), source: "Epic", dir: p });
        }
    }
    out
}

#[cfg(windows)]
fn gog() -> Vec<Game> {
    use winreg::{enums::*, RegKey};
    let Ok(k) = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(r"SOFTWARE\WOW6432Node\GOG.com\Games") else {
        return vec![];
    };
    let mut out = vec![];
    for n in k.enum_keys().flatten() {
        let Ok(s) = k.open_subkey(&n) else { continue };
        let name: Result<String, _> = s.get_value("gameName");
        let path: Result<String, _> = s.get_value("path");
        if let (Ok(name), Ok(path)) = (name, path) {
            let p = PathBuf::from(path);
            if p.is_dir() {
                out.push(Game { id: format!("gog:{n}"), name, source: "GOG", dir: p });
            }
        }
    }
    out
}
#[cfg(not(windows))]
fn gog() -> Vec<Game> {
    vec![]
}

fn minecraft() -> Vec<Game> {
    let Ok(appdata) = std::env::var("APPDATA") else { return vec![] };
    let p = Path::new(&appdata).join(".minecraft");
    if p.is_dir() {
        vec![Game { id: "minecraft".into(), name: "Minecraft".into(), source: "Launcher", dir: p }]
    } else {
        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_steam_manifest_values() {
        let acf = "\"AppState\"\n{\n\t\"appid\"\t\t\"220\"\n\t\"name\"\t\t\"Half-Life 2\"\n\t\"installdir\"\t\t\"Half-Life 2\"\n}\n";
        assert_eq!(vdf_value(acf, "appid").as_deref(), Some("220"));
        assert_eq!(vdf_value(acf, "name").as_deref(), Some("Half-Life 2"));
        assert_eq!(vdf_value(acf, "missing"), None);
    }
}
