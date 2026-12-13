use crate::{
    autostart,
    config::Config,
    games::{self, Game},
    providers::{self, ModEntry, ModProvider},
    util,
};
use eframe::egui;
use std::{
    path::PathBuf,
    sync::{mpsc, Arc},
    thread,
};

enum Msg {
    Games(Vec<Game>),
    Count(u64, usize, Result<Option<u64>, String>),
    Mods(u64, Result<Vec<ModEntry>, String>),
    Downloaded(Result<PathBuf, String>),
}

#[derive(Clone)]
enum Board {
    Loading,
    Count(u64),
    Unsupported,
    Error(String),
}

pub struct App {
    ctx: egui::Context,
    cfg: Config,
    games: Vec<Game>,
    game_filter: String,
    sel: Option<usize>,
    providers: Vec<Arc<dyn ModProvider>>,
    board: Vec<Board>,
    pending: usize,
    active: Option<usize>,
    query: String,
    results: Vec<ModEntry>,
    results_title: String,
    results_provider: usize,
    busy: bool,
    scanning: bool,
    status: String,
    gen: u64,
    req: u64,
    settings: bool,
    tx: mpsc::Sender<Msg>,
    rx: mpsc::Receiver<Msg>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let cfg = Config::load();
        let (tx, rx) = mpsc::channel();
        let mut a = App {
            ctx: cc.egui_ctx.clone(),
            providers: providers::all(&cfg),
            cfg,
            games: vec![],
            game_filter: String::new(),
            sel: None,
            board: vec![],
            pending: 0,
            active: None,
            query: String::new(),
            results: vec![],
            results_title: String::new(),
            results_provider: 0,
            busy: false,
            scanning: false,
            status: String::new(),
            gen: 0,
            req: 0,
            settings: false,
            tx,
            rx,
        };
        a.rescan();
        a
    }

    fn rescan(&mut self) {
        self.scanning = true;
        self.status = "Scanning for games…".into();
        let cfg = self.cfg.clone();
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        thread::spawn(move || {
            let _ = tx.send(Msg::Games(games::detect(&cfg)));
            ctx.request_repaint();
        });
    }

    fn mod_path(&self) -> Option<PathBuf> {
        let g = self.games.get(self.sel?)?;
        self.cfg.mod_paths.get(&g.id).map(PathBuf::from)
    }

    fn select_game(&mut self, i: usize) {
        self.sel = Some(i);
        self.query.clear();
        self.board.clear();
        self.results.clear();
        self.active = None;
        self.status.clear();
        if self.mod_path().is_some() {
            self.start_board();
        }
    }

    /// Ask every provider how many mods it has for this game (the leaderboard).
    fn start_board(&mut self) {
        let Some(i) = self.sel else { return };
        self.gen += 1;
        self.req += 1;
        self.board = vec![Board::Loading; self.providers.len()];
        self.pending = self.providers.len();
        self.active = None;
        self.results.clear();
        self.results_title.clear();
        self.busy = false;
        let game = self.games[i].clone();
        for (k, p) in self.providers.iter().enumerate() {
            let (p, g, tx, ctx, gen) = (p.clone(), game.clone(), self.tx.clone(), self.ctx.clone(), self.gen);
            thread::spawn(move || {
                let _ = tx.send(Msg::Count(gen, k, p.mod_count(&g)));
                ctx.request_repaint();
            });
        }
    }

    fn best(&self) -> Option<usize> {
        self.board
            .iter()
            .enumerate()
            .filter_map(|(k, b)| if let Board::Count(n) = b { Some((*n, k)) } else { None })
            .max()
            .map(|(_, k)| k)
    }

    fn can_search(&self) -> bool {
        self.sel.is_some() && self.mod_path().is_some() && self.active.is_some()
    }

    /// Empty query = popular mods. Otherwise search; a version like 1.20.1 filters results.
    fn run_query(&mut self) {
        let (Some(k), Some(i)) = (self.active, self.sel) else { return };
        let q = self.query.trim().to_string();
        self.req += 1;
        let req = self.req;
        self.busy = true;
        self.results_provider = k;
        let pname = self.providers[k].name();
        self.results_title =
            if q.is_empty() { format!("Popular on {pname}") } else { format!("Results for “{q}” on {pname}") };
        let (p, g, tx, ctx) = (self.providers[k].clone(), self.games[i].clone(), self.tx.clone(), self.ctx.clone());
        thread::spawn(move || {
            let (text, ver) = providers::split_query(&q);
            let r = if text.is_empty() {
                p.popular(&g, if ver.is_some() { 100 } else { 30 })
            } else {
                p.search(&g, &text, 50)
            }
            .map(|v| providers::filter_version(v, ver.as_deref()));
            let _ = tx.send(Msg::Mods(req, r));
            ctx.request_repaint();
        });
    }

    fn start_download(&mut self, idx: usize) {
        let (Some(dest), Some(e)) = (self.mod_path(), self.results.get(idx).cloned()) else { return };
        let p = self.providers[self.results_provider].clone();
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        self.busy = true;
        self.status = format!("Downloading {}…", e.name);
        thread::spawn(move || {
            let _ = tx.send(Msg::Downloaded(p.download(&e, &dest)));
            ctx.request_repaint();
        });
    }

    fn pump(&mut self) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Games(g) => {
                    self.games = g;
                    self.scanning = false;
                    self.sel = None;
                    self.status = format!("{} games found", self.games.len());
                }
                Msg::Count(gen, k, r) => {
                    if gen != self.gen || k >= self.board.len() {
                        continue;
                    }
                    self.board[k] = match r {
                        Ok(Some(n)) => Board::Count(n),
                        Ok(None) => Board::Unsupported,
                        Err(e) => Board::Error(e),
                    };
                    self.pending = self.pending.saturating_sub(1);
                    if self.pending == 0 && self.active.is_none() {
                        if let Some(best) = self.best() {
                            self.active = Some(best);
                            self.run_query();
                        }
                    }
                }
                Msg::Mods(req, r) => {
                    if req != self.req {
                        continue;
                    }
                    self.busy = false;
                    match r {
                        Ok(v) => {
                            self.status = format!("{} mods", v.len());
                            self.results = v;
                        }
                        Err(e) => {
                            self.results.clear();
                            self.status = format!("Error: {e}");
                        }
                    }
                }
                Msg::Downloaded(r) => {
                    self.busy = false;
                    self.status = match r {
                        Ok(p) => format!("Saved: {}", p.display()),
                        Err(e) => format!("Download failed: {e}"),
                    };
                }
            }
        }
    }

    fn games_view(&mut self, ui: &mut egui::Ui) {
        let (mut pick, mut rescan) = (None, false);
        ui.horizontal(|ui| {
            ui.label("Filter:");
            ui.text_edit_singleline(&mut self.game_filter);
            if ui.button("Rescan").clicked() {
                rescan = true;
            }
        });
        if self.games.is_empty() && !self.scanning {
            ui.label("No games found. Open Settings to add a folder with games.");
        }
        ui.separator();
        let f = self.game_filter.to_lowercase();
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            for (i, g) in self.games.iter().enumerate() {
                if !f.is_empty() && !g.name.to_lowercase().contains(&f) {
                    continue;
                }
                ui.horizontal(|ui| {
                    if ui.button(&g.name).clicked() {
                        pick = Some(i);
                    }
                    ui.weak(g.source);
                    if self.cfg.mod_paths.contains_key(&g.id) {
                        ui.weak("· mod folder saved");
                    }
                });
            }
        });
        if rescan {
            self.rescan();
        }
        if let Some(i) = pick {
            self.select_game(i);
        }
    }

    fn game_view(&mut self, ui: &mut egui::Ui) {
        let Some(i) = self.sel else { return };
        let Some(game) = self.games.get(i).cloned() else { return };
        ui.horizontal(|ui| {
            ui.heading(&game.name);
            ui.weak(game.source);
        });
        ui.weak(format!("Installed in: {}", game.dir.display()));

        // Step 2: mod folder (saved per game)
        let current = self.cfg.mod_paths.get(&game.id).cloned();
        let mut pick = false;
        ui.horizontal(|ui| {
            ui.label("Mod folder:");
            match &current {
                Some(p) => {
                    ui.monospace(p);
                }
                None => {
                    ui.colored_label(egui::Color32::YELLOW, "not set");
                }
            }
            if ui.button(if current.is_some() { "Change…" } else { "Select folder…" }).clicked() {
                pick = true;
            }
        });
        if pick {
            if let Some(p) = util::pick_folder() {
                self.cfg.mod_paths.insert(game.id.clone(), p.to_string_lossy().into_owned());
                self.cfg.save();
                self.start_board();
            }
        }
        if current.is_none() {
            ui.add_space(8.0);
            ui.label("Choose where this game's mods go. The app remembers it for this game.");
            return;
        }
        if self.board.len() != self.providers.len() {
            return;
        }

        // Step 3: provider leaderboard
        ui.separator();
        ui.strong("Providers, most mods first");
        let mut order: Vec<usize> = (0..self.providers.len()).collect();
        order.sort_by_key(|&k| {
            std::cmp::Reverse(match &self.board[k] {
                Board::Count(n) => (2, *n),
                Board::Loading => (1, 0),
                _ => (0, 0),
            })
        });
        let (mut click, mut rank) = (None, 0);
        for &k in &order {
            let name = self.providers[k].name();
            match &self.board[k] {
                Board::Count(n) => {
                    rank += 1;
                    let label = format!("#{rank}  {name} — {} mods", util::fmt_num(*n));
                    if ui.selectable_label(self.active == Some(k), label).clicked() {
                        click = Some(k);
                    }
                }
                Board::Loading => {
                    ui.weak(format!("{name} …"));
                }
                Board::Error(e) => {
                    ui.colored_label(egui::Color32::LIGHT_RED, format!("{name}: {e}"));
                }
                Board::Unsupported => {}
            }
        }
        if let Some(k) = click {
            self.active = Some(k);
            self.query.clear();
            self.run_query();
        }

        // Step 4/5: popular mods or search results
        ui.separator();
        ui.strong(&self.results_title);
        let (mut open, mut dl) = (None, None);
        let can_dl = self.providers.get(self.results_provider).map_or(false, |p| p.can_download());
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            for (n, e) in self.results.iter().enumerate() {
                ui.group(|ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.strong(&e.name);
                        if !e.version.is_empty() {
                            ui.weak(format!("v {}", e.version));
                        }
                        ui.weak(format!("· {} downloads", util::fmt_num(e.downloads)));
                    });
                    if !e.file_name.is_empty() {
                        ui.weak(&e.file_name);
                    }
                    ui.label(&e.summary);
                    ui.horizontal(|ui| {
                        if ui.button("Open page").clicked() {
                            open = Some(e.url.clone());
                        }
                        if can_dl && ui.button("Download to mod folder").clicked() {
                            dl = Some(n);
                        }
                    });
                });
            }
        });
        if let Some(u) = open {
            if u.starts_with("https://") {
                self.ctx.open_url(egui::OpenUrl::new_tab(u));
            }
        }
        if let Some(n) = dl {
            self.start_download(n);
        }
    }

    fn settings_window(&mut self, ctx: &egui::Context) {
        let mut open = self.settings;
        egui::Window::new("Settings").open(&mut open).default_width(480.0).show(ctx, |ui| {
            let mut auto = self.cfg.autostart;
            if ui.checkbox(&mut auto, "Start with Windows").changed() {
                match autostart::set(auto) {
                    Ok(()) => {
                        self.cfg.autostart = auto;
                        self.cfg.save();
                    }
                    Err(e) => self.status = format!("Autostart: {e}"),
                }
            }
            ui.separator();
            ui.strong("API keys (your own, stored only on this PC)");
            ui.horizontal(|ui| {
                ui.label("Nexus Mods");
                ui.add(egui::TextEdit::singleline(&mut self.cfg.nexus_api_key).password(true));
            });
            ui.horizontal(|ui| {
                ui.label("CurseForge");
                ui.add(egui::TextEdit::singleline(&mut self.cfg.curseforge_api_key).password(true));
            });
            if ui.button("Save keys").clicked() {
                self.cfg.save();
                self.providers = providers::all(&self.cfg);
                self.start_board();
            }
            ui.separator();
            ui.strong("Offline games");
            let mut changed = false;
            let mut remove = None;
            for (n, r) in self.cfg.scan_roots.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.monospace(r);
                    if ui.small_button("remove").clicked() {
                        remove = Some(n);
                    }
                });
            }
            if let Some(n) = remove {
                self.cfg.scan_roots.remove(n);
                changed = true;
            }
            ui.horizontal(|ui| {
                if ui.button("Add folder with games…").clicked() {
                    if let Some(p) = util::pick_folder() {
                        self.cfg.scan_roots.push(p.to_string_lossy().into_owned());
                        changed = true;
                    }
                }
                if ui.button("Add one game folder…").clicked() {
                    if let Some(p) = util::pick_folder() {
                        self.cfg.extra_game_folders.push(p.to_string_lossy().into_owned());
                        changed = true;
                    }
                }
            });
            if changed {
                self.cfg.save();
                self.rescan();
            }
            ui.separator();
            ui.weak("No telemetry. Network calls go only to the mod sites, when you use them.");
        });
        self.settings = open;
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
        self.pump();

        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if self.sel.is_some() && ui.button("< Games").clicked() {
                    self.sel = None;
                    self.gen += 1;
                    self.req += 1;
                    self.results.clear();
                    self.busy = false;
                }
                ui.heading("Universal Mod Downloader");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Settings").clicked() {
                        self.settings = !self.settings;
                    }
                    if self.can_search() {
                        let go = ui.button("Search").clicked();
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut self.query)
                                .hint_text("mod name, file or version (1.20.1)")
                                .desired_width(280.0),
                        );
                        if go || (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) {
                            self.run_query();
                        }
                    }
                });
            });
            ui.add_space(4.0);
        });

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if self.busy || self.scanning {
                    ui.spinner();
                }
                ui.label(&self.status);
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            if self.sel.is_none() {
                self.games_view(ui);
            } else {
                self.game_view(ui);
            }
        });

        self.settings_window(ctx);
    }
}
