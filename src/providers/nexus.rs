use super::*;
use std::sync::Mutex;

/// Needs a personal API key from nexusmods.com (user puts it in Settings).
/// Downloads are done on the Nexus website (API download links need Premium).
pub struct Nexus {
    key: String,
    games: Mutex<Option<Vec<(String, String, u64)>>>, // (domain, name, mods)
}

impl Nexus {
    pub fn new(key: String) -> Self {
        Self { key, games: Mutex::new(None) }
    }

    fn req(&self, r: ureq::Request) -> Res<ureq::Request> {
        if self.key.trim().is_empty() {
            return Err("API key missing (Settings)".into());
        }
        Ok(r.set("apikey", self.key.trim())
            .set("Application-Name", "UniversalModDownloader")
            .set("Application-Version", "0.2.0")
            .set("Accept", "application/json"))
    }

    fn get(&self, url: &str) -> Res<Value> {
        self.req(agent().get(url))?.call().map_err(err)?.into_json().map_err(err)
    }

    fn game(&self, g: &Game) -> Res<Option<(String, u64)>> {
        let mut cache = self.games.lock().map_err(|_| "lock error".to_string())?;
        if cache.is_none() {
            let v = self.get("https://api.nexusmods.com/v1/games.json")?;
            let list = v
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .map(|x| (s(&x["domain_name"]), s(&x["name"]), x["mods"].as_u64().unwrap_or(0)))
                        .collect()
                })
                .unwrap_or_default();
            drop(v);
            *cache = Some(list);
        }
        let n = norm(&g.name);
        Ok(cache.as_ref().and_then(|l| {
            l.iter()
                .find(|(_, name, _)| {
                    let m = norm(name);
                    m == n || (m.len() >= 5 && n.contains(&m))
                })
                .map(|(d, _, c)| (d.clone(), *c))
        }))
    }

    fn entry(domain: &str, x: &Value) -> ModEntry {
        let id = x["mod_id"].as_u64().unwrap_or(0);
        ModEntry {
            id: id.to_string(),
            name: s(&x["name"]),
            summary: s(&x["summary"]),
            downloads: x["mod_downloads"].as_u64().or(x["downloads"].as_u64()).unwrap_or(0),
            version: s(&x["version"]),
            versions: vec![],
            file_name: String::new(),
            url: format!("https://www.nexusmods.com/{domain}/mods/{id}"),
        }
    }
}

impl ModProvider for Nexus {
    fn name(&self) -> &'static str {
        "Nexus Mods"
    }
    fn mod_count(&self, g: &Game) -> Res<Option<u64>> {
        Ok(self.game(g)?.map(|(_, c)| c))
    }
    fn popular(&self, g: &Game, limit: usize) -> Res<Vec<ModEntry>> {
        let (d, _) = self.game(g)?.ok_or("Game not on Nexus Mods")?;
        let v = self.get(&format!("https://api.nexusmods.com/v1/games/{d}/mods/trending.json"))?;
        let list = v
            .as_array()
            .map(|arr| arr.iter().take(limit).map(|x| Self::entry(&d, x)).collect())
            .unwrap_or_default();
        drop(v);
        Ok(list)
    }
    /// Uses the GraphQL v2 endpoint (best effort, Nexus may change it).
    fn search(&self, g: &Game, q: &str, limit: usize) -> Res<Vec<ModEntry>> {
        let (d, _) = self.game(g)?.ok_or("Game not on Nexus Mods")?;
        let body = serde_json::json!({
            "query": "query($filter: ModsFilter, $count: Int){ mods(filter: $filter, count: $count, sort: [{downloads: {direction: DESC}}]) { nodes { modId name summary downloads version } } }",
            "variables": {
                "count": limit,
                "filter": {
                    "gameDomainName": [{"value": d}],
                    "name": [{"value": q, "op": "WILDCARD"}]
                }
            }
        });
        let v: Value = self
            .req(agent().post("https://api.nexusmods.com/v2/graphql"))?
            .send_json(body)
            .map_err(err)?
            .into_json()
            .map_err(err)?;
        if let Some(e) = v["errors"][0]["message"].as_str() {
            let msg = format!("Nexus search: {e}");
            drop(v);
            return Err(msg);
        }
        let list = v["data"]["mods"]["nodes"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .map(|n| {
                        let id = n["modId"].as_u64().unwrap_or(0);
                        ModEntry {
                            id: id.to_string(),
                            name: s(&n["name"]),
                            summary: s(&n["summary"]),
                            downloads: n["downloads"].as_u64().unwrap_or(0),
                            version: s(&n["version"]),
                            versions: vec![],
                            file_name: String::new(),
                            url: format!("https://www.nexusmods.com/{d}/mods/{id}"),
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        drop(v);
        Ok(list)
    }
}
