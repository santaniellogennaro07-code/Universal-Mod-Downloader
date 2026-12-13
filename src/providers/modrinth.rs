use super::*;
use sha2::{Digest, Sha512};
use std::{
    fs::{self, File},
    io::{Read, Write},
};

pub struct Modrinth;
const API: &str = "https://api.modrinth.com/v2";
const MAX_MOD_BYTES: u64 = 300 * 1024 * 1024;

fn supported(g: &Game) -> bool {
    norm(&g.name).contains("minecraft")
}

fn run(q: &str, limit: usize) -> Res<(Vec<ModEntry>, u64)> {
    let v: Value = agent()
        .get(&format!("{API}/search"))
        .query("query", q)
        .query("index", if q.is_empty() { "downloads" } else { "relevance" })
        .query("limit", &limit.to_string())
        .query("facets", r#"[["project_type:mod"]]"#)
        .call()
        .map_err(err)?
        .into_json()
        .map_err(err)?;
    let total = v["total_hits"].as_u64().unwrap_or(0);
    let list = v["hits"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .map(|h| {
                    let versions: Vec<String> = h["versions"]
                        .as_array()
                        .map(|a| a.iter().map(s).collect())
                        .unwrap_or_default();
                    ModEntry {
                        id: s(&h["project_id"]),
                        name: s(&h["title"]),
                        summary: s(&h["description"]),
                        downloads: h["downloads"].as_u64().unwrap_or(0),
                        version: versions.last().cloned().unwrap_or_default(),
                        versions,
                        file_name: String::new(),
                        url: format!("https://modrinth.com/mod/{}", s(&h["slug"])),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    drop(v);
    Ok((list, total))
}

impl ModProvider for Modrinth {
    fn name(&self) -> &'static str {
        "Modrinth"
    }
    fn mod_count(&self, g: &Game) -> Res<Option<u64>> {
        if !supported(g) {
            return Ok(None);
        }
        run("", 1).map(|(_, t)| Some(t))
    }
    fn popular(&self, g: &Game, limit: usize) -> Res<Vec<ModEntry>> {
        if !supported(g) {
            return Err("Game not on Modrinth".into());
        }
        run("", limit).map(|x| x.0)
    }
    fn search(&self, g: &Game, q: &str, limit: usize) -> Res<Vec<ModEntry>> {
        if !supported(g) {
            return Err("Game not on Modrinth".into());
        }
        run(q, limit).map(|x| x.0)
    }
    fn can_download(&self) -> bool {
        true
    }
    /// Streams the newest primary file to disk in 64 KB chunks with incremental SHA-512 verification.
    fn download(&self, m: &ModEntry, dest: &Path) -> Res<PathBuf> {
        let a = agent();
        let v: Value = a
            .get(&format!("{API}/project/{}/version", m.id))
            .call()
            .map_err(err)?
            .into_json()
            .map_err(err)?;

        let (url, name, expected_sha512) = {
            let ver = v.as_array().and_then(|arr| arr.first()).ok_or("no versions found")?;
            let files = ver["files"].as_array().ok_or("no files found")?;
            let f = files
                .iter()
                .find(|f| f["primary"].as_bool() == Some(true))
                .or(files.first())
                .ok_or("no file found")?;
            let url = f["url"].as_str().ok_or("no file url")?.to_string();
            if !url.starts_with("https://cdn.modrinth.com/") {
                return Err("unexpected download host, stopped".into());
            }
            let name = Path::new(f["filename"].as_str().unwrap_or("mod.jar"))
                .file_name()
                .ok_or("bad file name")?
                .to_owned();
            let sha = f["hashes"]["sha512"].as_str().map(ToOwned::to_owned);
            (url, name, sha)
        };
        drop(v);

        fs::create_dir_all(dest).map_err(err)?;
        let out = dest.join(&name);
        let tmp = dest.join(format!(".{}.part", name.to_string_lossy()));

        let mut reader = a.get(&url).call().map_err(err)?.into_reader().take(MAX_MOD_BYTES);
        let mut hasher = Sha512::new();
        let mut buf = vec![0u8; 64 * 1024];

        let write_result: Res<()> = (|| {
            let mut file = File::create(&tmp).map_err(err)?;
            loop {
                let n = reader.read(&mut buf).map_err(err)?;
                if n == 0 {
                    break;
                }
                hasher.update(&buf[..n]);
                file.write_all(&buf[..n]).map_err(err)?;
            }
            file.flush().map_err(err)?;
            Ok(())
        })();
        drop(buf);

        if let Err(e) = write_result {
            let _ = fs::remove_file(&tmp);
            return Err(e);
        }

        if let Some(expected) = expected_sha512 {
            let got = format!("{:x}", hasher.finalize());
            if !got.eq_ignore_ascii_case(&expected) {
                let _ = fs::remove_file(&tmp);
                return Err("file hash mismatch, file not saved".into());
            }
        }

        if out.exists() {
            let _ = fs::remove_file(&out);
        }
        fs::rename(&tmp, &out).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            err(e)
        })?;
        Ok(out)
    }
}
