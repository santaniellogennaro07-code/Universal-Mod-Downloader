use super::*;
use std::sync::Mutex;

/// Needs a personal API key from console.curseforge.com (user puts it in Settings).
pub struct CurseForge {
    key: String,
    games: Mutex<Option<Vec<(u64, String)>>>,
}

impl CurseForge {
    pub fn new(key: String) -> Self {
        Self { key, games: Mutex::new(None) }
    }

    fn get(&self, path: &str, q: &[(&str, String)]) -> Res<Value> {
        if self.key.trim().is_empty() {
            return Err("API key missing (Settings)".into());
        }
        let mut r = agent()
            .get(&format!("https://api.curseforge.com{path}"))
            .set("x-api-key", self.key.trim())
            .set("Accept", "application/json");
        for (k, v) in q {
            r = r.query(k, v);
        }
        r.call().map_err(err)?.into_json().map_err(err)
    }

    fn game_id(&self, g: &Game) -> Res<Option<u64>> {
        let mut cache = self.games.lock().map_err(|_| "lock error".to_string())?;
        if cache.is_none() {
            let v = self.get("/v1/games", &[("pageSize", "50".into())])?;
            let list = v["data"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| Some((x["id"].as_u64()?, s(&x["name"]))))
                        .collect()
                })
                .unwrap_or_default();
            drop(v);
            *cache = Some(list);
        }
        let n = norm(&g.name);
        Ok(cache.as_ref().and_then(|l| {
            l.iter()
                .find(|(_, name)| {
                    let m = norm(name);
                    m == n || (m.len() >= 5 && n.contains(&m))
                })
                .map(|(id, _)| *id)
        }))
    }

    fn run(&self, g: &Game, q: &str, limit: usize) -> Res<(Vec<ModEntry>, u64)> {
        let id = self.game_id(g)?.ok_or("Game not on CurseForge")?;
        let v = self.get(
            "/v1/mods/search",
            &[
                ("gameId", id.to_string()),
                ("searchFilter", q.to_string()),
                ("sortField", "2".into()), // popularity
                ("sortOrder", "desc".into()),
                ("pageSize", limit.to_string()),
            ],
        )?;
        let total = v["pagination"]["totalCount"].as_u64().unwrap_or(0);
        let list = v["data"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .map(|m| {
                        let f = &m["latestFiles"][0];
                        let versions: Vec<String> = m["latestFilesIndexes"]
                            .as_array()
                            .map(|a| {
                                a.iter()
                                    .map(|x| s(&x["gameVersion"]))
                                    .filter(|x| !x.is_empty())
                                    .collect()
                            })
                            .unwrap_or_default();
                        ModEntry {
                            id: m["id"].as_u64().unwrap_or(0).to_string(),
                            name: s(&m["name"]),
                            summary: s(&m["summary"]),
                            downloads: m["downloadCount"].as_f64().unwrap_or(0.0) as u64,
                            version: s(&f["displayName"]),
                            versions,
                            file_name: s(&f["fileName"]),
                            url: s(&m["links"]["websiteUrl"]),
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        drop(v);
        Ok((list, total))
    }
}

impl ModProvider for CurseForge {
    fn name(&self) -> &'static str {
        "CurseForge"
    }
    fn mod_count(&self, g: &Game) -> Res<Option<u64>> {
        match self.game_id(g)? {
            None => Ok(None),
            Some(_) => self.run(g, "", 1).map(|(_, t)| Some(t)),
        }
    }
    fn popular(&self, g: &Game, limit: usize) -> Res<Vec<ModEntry>> {
        self.run(g, "", limit).map(|x| x.0)
    }
    fn search(&self, g: &Game, q: &str, limit: usize) -> Res<Vec<ModEntry>> {
        self.run(g, q, limit).map(|x| x.0)
    }
}
