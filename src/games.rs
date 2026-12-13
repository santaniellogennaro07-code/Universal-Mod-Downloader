//! Game detection (Steam, Epic, GOG, Minecraft, offline folders) and 3-tier cover art pipeline.
use crate::{config::Config, providers};
use image::{codecs::jpeg::JpegEncoder, imageops::FilterType, ColorType};
use std::{
    collections::HashSet,
    fs,
    io::Read,
    path::{Path, PathBuf},
};

pub const COVER_MAX_W: u32 = 240;
pub const COVER_MAX_H: u32 = 360;
const MAX_COVER_DOWNLOAD_BYTES: u64 = 5 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct Game {
    pub id: String,
    pub name: String,
    pub source: &'static str,
    pub dir: PathBuf,
    pub steam_appid: Option<String>,
}

/// Decoded, downscaled RGBA cover ready for one-shot GPU texture upload.
pub struct CoverPixels {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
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

/// 3-tier cover resolution:
/// 1. Disk thumbnail cache (%LOCALAPPDATA%\UniversalModDownloader\cache\covers\<sanitized_id>.jpg)
/// 2. Local launcher artwork caches (Steam librarycache / userdata grid, GOG/Epic/local folder art)
/// 3. Online public Steam Store CDN fallback -> resize <= 240x360 -> cache as compressed JPEG
pub fn resolve_cover(game: &Game) -> Option<CoverPixels> {
    let cache_path = cover_cache_path(&game.id);

    // Tier 1: Already-downscaled disk cache (zero network, instant)
    if cache_path.is_file() {
        if let Ok(raw) = fs::read(&cache_path) {
            let decoded = decode_and_downscale(raw, None);
            if decoded.is_some() {
                return decoded;
            }
        }
    }

    // Tier 2: Local launcher artwork caches (instant offline loading)
    if let Some(local_art) = find_local_cover(game) {
        if let Ok(raw) = fs::read(&local_art) {
            if let Some(px) = decode_and_downscale(raw, Some(&cache_path)) {
                return Some(px);
            }
        }
    }

    // Tier 3: Online public Steam CDN fallback (saved to disk cache for future runs)
    if let Some(raw) = fetch_online_cover(game) {
        if let Some(px) = decode_and_downscale(raw, Some(&cache_path)) {
            return Some(px);
        }
    }

    None
}

/// Decodes raw image bytes, immediately drops the raw buffer, downscales to <= 240x360,
/// optionally writes a compressed JPEG to disk cache, and returns lightweight RGBA pixels.
fn decode_and_downscale(raw_bytes: Vec<u8>, save_to: Option<&Path>) -> Option<CoverPixels> {
    let img = image::load_from_memory(&raw_bytes).ok()?;
    drop(raw_bytes);

    let resized = if img.width() > COVER_MAX_W || img.height() > COVER_MAX_H {
        img.resize_to_fill(COVER_MAX_W, COVER_MAX_H, FilterType::Triangle)
    } else {
        img
    };

    if let Some(path) = save_to {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let rgb = resized.to_rgb8();
        let mut encoded = Vec::with_capacity(24 * 1024);
        if JpegEncoder::new_with_quality(&mut encoded, 82)
            .encode(rgb.as_raw(), rgb.width(), rgb.height(), ColorType::Rgb8)
            .is_ok()
        {
            let _ = fs::write(path, &encoded);
        }
        drop(encoded);
        drop(rgb);
    }

    let rgba_img = resized.to_rgba8();
    drop(resized);

    let width = rgba_img.width() as usize;
    let height = rgba_img.height() as usize;
    let rgba = rgba_img.into_raw();
    Some(CoverPixels { width, height, rgba })
}

fn cover_cache_path(game_id: &str) -> PathBuf {
    Config::covers_cache_dir().join(format!("{}.jpg", sanitized_id(game_id)))
}

fn sanitized_id(id: &str) -> String {
    let mut out = String::with_capacity(id.len().min(48) + 10);
    for ch in id.chars() {
        if out.len() >= 48 {
            break;
        }
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    if out.is_empty() {
        out.push_str("game");
    }
    let hash = (fnv1a_64(id.as_bytes()) & 0xffff_ffff) as u32;
    out.push('_');
    out.push_str(&format!("{hash:08x}"));
    out
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn find_local_cover(game: &Game) -> Option<PathBuf> {
    // 1. Steam local librarycache & custom userdata grid (zero network)
    if let (Some(appid), Some(root)) = (&game.steam_appid, steam_root()) {
        let libcache = root.join("appcache").join("librarycache");
        let candidates = [
            libcache.join(format!("{appid}_library_600x900.jpg")),
            libcache.join(appid).join("library_600x900.jpg"),
            libcache.join(format!("{appid}_library_capsule.jpg")),
            libcache.join(appid).join("library_capsule.jpg"),
            libcache.join(format!("{appid}_library_600x900_2x.jpg")),
            libcache.join(appid).join("library_600x900_2x.jpg"),
        ];
        for p in candidates {
            if p.is_file() {
                return Some(p);
            }
        }
        if let Ok(users) = fs::read_dir(root.join("userdata")) {
            for u in users.flatten() {
                let grid = u.path().join("config").join("grid");
                for ext in ["jpg", "png", "webp"] {
                    let p = grid.join(format!("{appid}p.{ext}"));
                    if p.is_file() {
                        return Some(p);
                    }
                }
            }
        }
    }

    // 2. Game installation directory local artwork (GOG / Epic / Offline)
    for stem in ["cover", "poster", "boxart", "folder"] {
        for ext in ["jpg", "jpeg", "png", "webp"] {
            let p = game.dir.join(format!("{stem}.{ext}"));
            if p.is_file() {
                return Some(p);
            }
        }
    }

    None
}

fn fetch_online_cover(game: &Game) -> Option<Vec<u8>> {
    let appid = match &game.steam_appid {
        Some(id) => id.clone(),
        None => lookup_steam_appid(&game.name)?,
    };

    let urls = [
        format!(
            "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/{appid}/library_600x900.jpg"
        ),
        format!(
            "https://cdn.cloudflare.steamstatic.com/steam/apps/{appid}/library_600x900.jpg"
        ),
    ];

    for url in urls {
        if let Ok(resp) = providers::agent().get(&url).call() {
            let mut buf = Vec::new();
            if resp
                .into_reader()
                .take(MAX_COVER_DOWNLOAD_BYTES)
                .read_to_end(&mut buf)
                .is_ok()
                && buf.len() > 1024
            {
                return Some(buf);
            }
        }
    }
    None
}

fn lookup_steam_appid(game_name: &str) -> Option<String> {
    let encoded = url_encode(game_name);
    let url = format!(
        "https://store.steampowered.com/api/storesearch/?term={encoded}&l=english&cc=US"
    );
    let resp = providers::agent().get(&url).call().ok()?;
    let json: serde_json::Value = resp.into_json().ok()?;
    let target = providers::norm(game_name);

    let appid = json["items"].as_array().and_then(|items| {
        items
            .iter()
            .find(|item| {
                item["name"]
                    .as_str()
                    .map(|n| {
                        let nm = providers::norm(n);
                        nm == target
                            || (nm.len() >= 5 && target.contains(&nm))
                            || (target.len() >= 5 && nm.contains(&target))
                    })
                    .unwrap_or(false)
            })
            .or_else(|| items.first())
            .and_then(|item| item["id"].as_u64())
            .map(|id| id.to_string())
    });

    drop(json);
    appid
}

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push_str("%20"),
            _ => {
                let hex = b"0123456789ABCDEF";
                out.push('%');
                out.push(hex[(b >> 4) as usize] as char);
                out.push(hex[(b & 0x0F) as usize] as char);
            }
        }
    }
    out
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
        steam_appid: None,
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
            if name.starts_with("Steamworks")
                || name.starts_with("Proton")
                || name.starts_with("Steam Linux")
            {
                continue;
            }
            let path = apps.join("common").join(dir);
            if path.is_dir() {
                out.push(Game {
                    id: format!("steam:{appid}"),
                    name,
                    source: "Steam",
                    dir: path,
                    steam_appid: Some(appid),
                });
            }
        }
    }
    out
}

fn epic() -> Vec<Game> {
    let base = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".into());
    let dir = Path::new(&base)
        .join("Epic")
        .join("EpicGamesLauncher")
        .join("Data")
        .join("Manifests");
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
        let app = v["AppName"].as_str().unwrap_or(name).to_string();
        let name = name.to_string();
        let p = PathBuf::from(loc);
        drop(v);
        if p.is_dir() {
            out.push(Game {
                id: format!("epic:{app}"),
                name,
                source: "Epic",
                dir: p,
                steam_appid: None,
            });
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
                out.push(Game {
                    id: format!("gog:{n}"),
                    name,
                    source: "GOG",
                    dir: p,
                    steam_appid: None,
                });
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
        vec![Game {
            id: "minecraft".into(),
            name: "Minecraft".into(),
            source: "Launcher",
            dir: p,
            steam_appid: None,
        }]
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

    #[test]
    fn sanitizes_cover_cache_ids() {
        let s = sanitized_id("local:C:\\Games\\Skyrim: Special Edition");
        assert!(s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'));
        assert!(s.starts_with("local_C__Games_Skyrim"));
    }
}
