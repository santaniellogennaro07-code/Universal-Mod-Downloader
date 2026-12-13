use crate::{
    autostart,
    config::Config,
    games::{self, CoverPixels, Game},
    i18n::{self, Lang, ScriptFont, Strings},
    providers::{self, ModEntry, ModProvider},
    util,
};
use eframe::egui::{self, Color32, FontId, Rounding, Stroke, Vec2};
use std::{
    borrow::Cow,
    collections::HashMap,
    path::PathBuf,
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc, Arc,
    },
    thread,
};

// High-contrast dark gaming palette
const BG_OBSIDIAN: Color32 = Color32::from_rgb(13, 16, 23);       // #0D1017
const BG_PANEL: Color32 = Color32::from_rgb(22, 27, 38);          // #161B26
const BG_ELEVATED: Color32 = Color32::from_rgb(28, 35, 50);       // #1C2332
const BG_INPUT: Color32 = Color32::from_rgb(10, 13, 20);          // #0A0D14
const BORDER_SUBTLE: Color32 = Color32::from_rgb(37, 45, 61);     // #252D3D
const ACCENT_BLUE: Color32 = Color32::from_rgb(59, 130, 246);     // #3B82F6
const ACCENT_BLUE_HOVER: Color32 = Color32::from_rgb(96, 165, 250); // #60A5FA
const CARD_FOOTER: Color32 = Color32::from_rgb(23, 32, 48);       // #172030
const CARD_FOOTER_HOVER: Color32 = Color32::from_rgb(27, 40, 56); // #1B2838
const TEXT_PRIMARY: Color32 = Color32::from_rgb(241, 245, 249);   // #F1F5F9
const TEXT_MUTED: Color32 = Color32::from_rgb(143, 152, 160);     // #8F98A0
const TEXT_WARN: Color32 = Color32::from_rgb(251, 191, 36);       // #FBBF24
const TEXT_ERR: Color32 = Color32::from_rgb(248, 113, 113);       // #F87171

// Distinct provider accents
const COLOR_NEXUS: Color32 = Color32::from_rgb(218, 142, 53);     // #DA8E35
const COLOR_CURSEFORGE: Color32 = Color32::from_rgb(241, 100, 54); // #F16436
const COLOR_MODRINTH: Color32 = Color32::from_rgb(27, 217, 106);  // #1BD96A

const CARD_W: f32 = 180.0;
const COVER_H: f32 = 270.0; // exact 2:3 vertical Steam poster aspect ratio
const FOOTER_H: f32 = 60.0;
const GRID_GAP: f32 = 16.0;

enum Msg {
    Games(Vec<Game>),
    Cover(u64, String, Option<CoverPixels>),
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

enum CoverState {
    Loading,
    Ready(egui::TextureHandle),
    Missing,
}

pub struct App {
    ctx: egui::Context,
    cfg: Config,
    lang: Lang,
    loaded_font: ScriptFont,
    lang_filter: String,
    games: Vec<Game>,
    covers: HashMap<String, CoverState>,
    cover_gen: Arc<AtomicU64>,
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
    board_gen: u64,
    req_gen: u64,
    settings: bool,
    tx: mpsc::Sender<Msg>,
    rx: mpsc::Receiver<Msg>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply_gaming_theme(&cc.egui_ctx);
        let cfg = Config::load();
        let lang = Lang::from_code(&cfg.language);
        let mut loaded_font = ScriptFont::Default;
        ensure_script_font(&cc.egui_ctx, lang.meta().font, &mut loaded_font);

        let (tx, rx) = mpsc::channel();
        let mut a = App {
            ctx: cc.egui_ctx.clone(),
            providers: providers::all(&cfg),
            cfg,
            lang,
            loaded_font,
            lang_filter: String::new(),
            games: vec![],
            covers: HashMap::new(),
            cover_gen: Arc::new(AtomicU64::new(0)),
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
            board_gen: 0,
            req_gen: 0,
            settings: false,
            tx,
            rx,
        };
        a.rescan();
        a
    }

    fn t(&self) -> &'static Strings {
        self.lang.strings()
    }

    fn set_language(&mut self, lang: Lang) {
        if self.lang == lang {
            return;
        }
        self.lang = lang;
        self.cfg.language = lang.meta().code.to_string();
        self.cfg.save();
        ensure_script_font(&self.ctx, lang.meta().font, &mut self.loaded_font);
        self.ctx.request_repaint();
    }

    fn rescan(&mut self) {
        let t = self.t();
        self.scanning = true;
        self.status = t.scanning_games.into();
        let cfg = self.cfg.clone();
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        thread::spawn(move || {
            let _ = tx.send(Msg::Games(games::detect(&cfg)));
            ctx.request_repaint();
        });
    }

    /// Resolves cover art sequentially on a single background worker so peak RAM stays minimal.
    fn start_cover_loader(&mut self) {
        let gen = self.cover_gen.fetch_add(1, Ordering::SeqCst) + 1;
        self.covers.clear();
        let queue: Vec<Game> = self.games.clone();
        for g in &queue {
            self.covers.insert(g.id.clone(), CoverState::Loading);
        }
        let (tx, ctx, gen_ref) = (self.tx.clone(), self.ctx.clone(), self.cover_gen.clone());
        thread::spawn(move || {
            for game in queue {
                if gen_ref.load(Ordering::Relaxed) != gen {
                    break;
                }
                let px = games::resolve_cover(&game);
                if gen_ref.load(Ordering::Relaxed) != gen {
                    break;
                }
                let _ = tx.send(Msg::Cover(gen, game.id, px));
                ctx.request_repaint();
            }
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
        self.board_gen += 1;
        self.req_gen += 1;
        self.board = vec![Board::Loading; self.providers.len()];
        self.pending = self.providers.len();
        self.active = None;
        self.results.clear();
        self.results_title.clear();
        self.busy = false;
        let game = self.games[i].clone();
        for (k, p) in self.providers.iter().enumerate() {
            let (p, g, tx, ctx, gen) = (
                p.clone(),
                game.clone(),
                self.tx.clone(),
                self.ctx.clone(),
                self.board_gen,
            );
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
        let t = self.t();
        let q = self.query.trim().to_string();
        self.req_gen += 1;
        let req = self.req_gen;
        self.busy = true;
        self.results_provider = k;
        let pname = self.providers[k].name();
        self.results_title = if q.is_empty() {
            format!("{} {pname}", t.popular_on)
        } else {
            format!("{} “{q}” — {pname}", t.results_for)
        };
        let (p, g, tx, ctx) = (
            self.providers[k].clone(),
            self.games[i].clone(),
            self.tx.clone(),
            self.ctx.clone(),
        );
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
        let (Some(dest), Some(e)) = (self.mod_path(), self.results.get(idx).cloned()) else {
            return;
        };
        let t = self.t();
        let p = self.providers[self.results_provider].clone();
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        self.busy = true;
        self.status = format!("{} {}...", t.downloading, e.name);
        thread::spawn(move || {
            let _ = tx.send(Msg::Downloaded(p.download(&e, &dest)));
            ctx.request_repaint();
        });
    }

    fn pump(&mut self) {
        let t = self.t();
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Games(g) => {
                    self.games = g;
                    self.scanning = false;
                    self.sel = None;
                    self.status = format!("{} {}", self.games.len(), t.games_found);
                    self.start_cover_loader();
                }
                Msg::Cover(gen, game_id, pixels) => {
                    if gen != self.cover_gen.load(Ordering::Relaxed) {
                        drop(pixels);
                        continue;
                    }
                    let state = match pixels {
                        Some(px) => {
                            let img = egui::ColorImage::from_rgba_unmultiplied(
                                [px.width, px.height],
                                &px.rgba,
                            );
                            let handle = self.ctx.load_texture(
                                format!("cover:{game_id}"),
                                img,
                                egui::TextureOptions::LINEAR,
                            );
                            drop(px);
                            CoverState::Ready(handle)
                        }
                        None => CoverState::Missing,
                    };
                    self.covers.insert(game_id, state);
                }
                Msg::Count(gen, k, r) => {
                    if gen != self.board_gen || k >= self.board.len() {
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
                    if req != self.req_gen {
                        continue;
                    }
                    self.busy = false;
                    match r {
                        Ok(v) => {
                            self.status = format!("{} {}", v.len(), t.mods);
                            self.results = v;
                        }
                        Err(e) => {
                            self.results.clear();
                            self.status = format!("{}: {e}", t.error);
                        }
                    }
                }
                Msg::Downloaded(r) => {
                    self.busy = false;
                    self.status = match r {
                        Ok(p) => format!("{}: {}", t.saved, p.display()),
                        Err(e) => format!("{}: {e}", t.download_failed),
                    };
                }
            }
        }
    }

    fn games_view(&mut self, ui: &mut egui::Ui) {
        let t = self.t();
        let (mut pick, mut rescan) = (None, false);

        // Library toolbar
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(t.library_title)
                    .size(20.0)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(6.0);
            pill_badge(
                ui,
                &self.games.len().to_string(),
                Color32::from_rgb(30, 41, 59),
                ACCENT_BLUE_HOVER,
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if secondary_button(ui, t.rescan).clicked() {
                    rescan = true;
                }
                ui.add_space(6.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.game_filter)
                        .hint_text(t.filter_games_hint)
                        .desired_width(240.0),
                );
            });
        });

        ui.add_space(10.0);

        if self.games.is_empty() && !self.scanning {
            egui::Frame::none()
                .fill(BG_PANEL)
                .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                .rounding(Rounding::same(12.0))
                .inner_margin(egui::Margin::same(24.0))
                .show(ui, |ui| {
                    ui.label(egui::RichText::new(t.no_games_found).size(14.5).color(TEXT_MUTED));
                });
            if rescan {
                self.rescan();
            }
            return;
        }

        let filter = self.game_filter.to_lowercase();
        let filtered: Vec<usize> = self
            .games
            .iter()
            .enumerate()
            .filter(|(_, g)| filter.is_empty() || g.name.to_lowercase().contains(&filter))
            .map(|(i, _)| i)
            .collect();

        // Steam-style responsive horizontal wrapping cover art grid
        egui::ScrollArea::vertical()
            .id_source("games_grid_scroll")
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                let avail_w = ui.available_width().max(CARD_W);
                let cols = ((avail_w + GRID_GAP) / (CARD_W + GRID_GAP))
                    .floor()
                    .max(1.0) as usize;

                ui.add_space(6.0);
                for row in filtered.chunks(cols) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(GRID_GAP, GRID_GAP);
                        for &idx in row {
                            let game = &self.games[idx];
                            let has_mod_folder = self.cfg.mod_paths.contains_key(&game.id);
                            let tex = match self.covers.get(&game.id) {
                                Some(CoverState::Ready(h)) => Some(h),
                                _ => None,
                            };
                            if draw_steam_game_card(ui, game, tex, has_mod_folder, t).clicked() {
                                pick = Some(idx);
                            }
                        }
                    });
                    ui.add_space(GRID_GAP);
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
        let t = self.t();
        let Some(i) = self.sel else { return };
        let Some(game) = self.games.get(i).cloned() else { return };
        let current = self.cfg.mod_paths.get(&game.id).cloned();
        let mut pick_folder = false;

        // Elevated Game Header Card with mini 2:3 cover thumbnail
        egui::Frame::none()
            .fill(BG_PANEL)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .rounding(Rounding::same(12.0))
            .inner_margin(egui::Margin::same(16.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let thumb_size = Vec2::new(64.0, 96.0);
                    let (thumb_rect, _) = ui.allocate_exact_size(thumb_size, egui::Sense::hover());
                    match self.covers.get(&game.id) {
                        Some(CoverState::Ready(tex)) => {
                            egui::Image::from_texture(egui::load::SizedTexture::new(
                                tex.id(),
                                thumb_size,
                            ))
                            .rounding(Rounding::same(8.0))
                            .paint_at(ui, thumb_rect);
                        }
                        _ => {
                            draw_gradient_poster(
                                ui.painter(),
                                thumb_rect,
                                Rounding::same(8.0),
                                &game,
                                true,
                            );
                        }
                    }
                    ui.painter().rect_stroke(
                        thumb_rect,
                        Rounding::same(8.0),
                        Stroke::new(1.0_f32, BORDER_SUBTLE),
                    );

                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(&game.name)
                                    .size(21.0)
                                    .strong()
                                    .color(TEXT_PRIMARY),
                            );
                            ui.add_space(6.0);
                            pill_badge(
                                ui,
                                game.source,
                                Color32::from_rgb(30, 41, 59),
                                ACCENT_BLUE_HOVER,
                            );
                        });
                        ui.add_space(2.0);
                        ui.label(
                            egui::RichText::new(format!(
                                "{}: {}",
                                t.installed_in,
                                game.dir.display()
                            ))
                            .size(12.0)
                            .color(TEXT_MUTED),
                        );
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!("{}:", t.mod_folder))
                                    .strong()
                                    .color(TEXT_PRIMARY),
                            );
                            match &current {
                                Some(p) => {
                                    ui.label(
                                        egui::RichText::new(p)
                                            .monospace()
                                            .size(12.0)
                                            .color(COLOR_MODRINTH),
                                    );
                                }
                                None => {
                                    ui.label(
                                        egui::RichText::new(t.mod_folder_not_set)
                                            .strong()
                                            .color(TEXT_WARN),
                                    );
                                }
                            }
                            ui.add_space(6.0);
                            let btn_lbl = if current.is_some() {
                                t.change_folder
                            } else {
                                t.select_folder
                            };
                            let clicked = if current.is_some() {
                                secondary_button(ui, btn_lbl).clicked()
                            } else {
                                primary_button(ui, btn_lbl).clicked()
                            };
                            if clicked {
                                pick_folder = true;
                            }
                        });
                    });
                });
            });

        if pick_folder {
            if let Some(p) = util::pick_folder() {
                self.cfg
                    .mod_paths
                    .insert(game.id.clone(), p.to_string_lossy().into_owned());
                self.cfg.save();
                self.start_board();
            }
        }

        if current.is_none() {
            ui.add_space(12.0);
            egui::Frame::none()
                .fill(BG_PANEL)
                .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                .rounding(Rounding::same(10.0))
                .inner_margin(egui::Margin::same(16.0))
                .show(ui, |ui| {
                    ui.label(egui::RichText::new(t.choose_folder_hint).color(TEXT_MUTED));
                });
            return;
        }
        if self.board.len() != self.providers.len() {
            return;
        }

        // Provider Leaderboard Strip
        ui.add_space(12.0);
        ui.label(
            egui::RichText::new(t.providers_header)
                .size(13.0)
                .strong()
                .color(TEXT_MUTED),
        );
        ui.add_space(6.0);

        let mut order: Vec<usize> = (0..self.providers.len()).collect();
        order.sort_by_key(|&k| {
            std::cmp::Reverse(match &self.board[k] {
                Board::Count(n) => (2, *n),
                Board::Loading => (1, 0),
                _ => (0, 0),
            })
        });

        let (mut click_provider, mut rank) = (None, 0usize);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
            for &k in &order {
                let name = self.providers[k].name();
                let accent = provider_color(name);
                match &self.board[k] {
                    Board::Count(n) => {
                        rank += 1;
                        let selected = self.active == Some(k);
                        let fill = if selected {
                            Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 36)
                        } else {
                            BG_PANEL
                        };
                        let stroke_color = if selected { accent } else { BORDER_SUBTLE };
                        let resp = egui::Frame::none()
                            .fill(fill)
                            .stroke(Stroke::new(if selected { 1.5 } else { 1.0_f32 }, stroke_color))
                            .rounding(Rounding::same(10.0))
                            .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(format!("#{rank}"))
                                            .strong()
                                            .color(accent),
                                    );
                                    ui.label(
                                        egui::RichText::new(name).strong().color(TEXT_PRIMARY),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "· {} {}",
                                            util::fmt_num(*n),
                                            t.mods
                                        ))
                                        .size(12.0)
                                        .color(TEXT_MUTED),
                                    );
                                });
                            })
                            .response
                            .interact(egui::Sense::click())
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        if resp.clicked() {
                            click_provider = Some(k);
                        }
                    }
                    Board::Loading => {
                        pill_badge(ui, &format!("{name} ..."), BG_PANEL, TEXT_MUTED);
                    }
                    Board::Error(e) => {
                        pill_badge(
                            ui,
                            &format!("{name}: {e}"),
                            Color32::from_rgb(45, 22, 26),
                            TEXT_ERR,
                        );
                    }
                    Board::Unsupported => {}
                }
            }
        });

        if let Some(k) = click_provider {
            self.active = Some(k);
            self.query.clear();
            self.run_query();
        }

        // Popular Mods / Search Results List
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            let active_accent = self
                .providers
                .get(self.results_provider)
                .map(|p| provider_color(p.name()))
                .unwrap_or(ACCENT_BLUE);
            if !self.results_title.is_empty() {
                ui.label(
                    egui::RichText::new(&self.results_title)
                        .size(16.0)
                        .strong()
                        .color(TEXT_PRIMARY),
                );
                if let Some(p) = self.providers.get(self.results_provider) {
                    pill_badge(
                        ui,
                        p.name(),
                        Color32::from_rgba_unmultiplied(
                            active_accent.r(),
                            active_accent.g(),
                            active_accent.b(),
                            30,
                        ),
                        active_accent,
                    );
                }
            }
        });
        ui.add_space(8.0);

        let (mut open_url, mut dl_idx) = (None, None);
        let can_dl = self
            .providers
            .get(self.results_provider)
            .map_or(false, |p| p.can_download());
        let provider_accent = self
            .providers
            .get(self.results_provider)
            .map(|p| provider_color(p.name()))
            .unwrap_or(ACCENT_BLUE);

        egui::ScrollArea::vertical()
            .id_source("mods_list_scroll")
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                if self.results.is_empty() && !self.busy && !self.results_title.is_empty() {
                    ui.label(egui::RichText::new(t.no_mods_found).color(TEXT_MUTED));
                }
                for (n, e) in self.results.iter().enumerate() {
                    egui::Frame::none()
                        .fill(BG_PANEL)
                        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                        .rounding(Rounding::same(10.0))
                        .inner_margin(egui::Margin::same(14.0))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    egui::RichText::new(&e.name)
                                        .size(15.0)
                                        .strong()
                                        .color(TEXT_PRIMARY),
                                );
                                if !e.version.is_empty() {
                                    pill_badge(
                                        ui,
                                        &format!("v{}", e.version),
                                        BG_ELEVATED,
                                        ACCENT_BLUE_HOVER,
                                    );
                                }
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{} {}",
                                        util::fmt_num(e.downloads),
                                        t.downloads
                                    ))
                                    .size(12.0)
                                    .color(TEXT_MUTED),
                                );
                            });
                            if !e.file_name.is_empty() {
                                ui.label(
                                    egui::RichText::new(&e.file_name)
                                        .monospace()
                                        .size(11.5)
                                        .color(TEXT_MUTED),
                                );
                            }
                            if !e.summary.is_empty() {
                                ui.add_space(4.0);
                                ui.label(
                                    egui::RichText::new(&e.summary)
                                        .size(13.0)
                                        .color(Color32::from_rgb(203, 213, 225)),
                                );
                            }
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                if secondary_button(ui, t.open_page).clicked() {
                                    open_url = Some(e.url.clone());
                                }
                                if can_dl
                                    && accent_button(ui, t.download_mod, provider_accent).clicked()
                                {
                                    dl_idx = Some(n);
                                }
                            });
                        });
                    ui.add_space(8.0);
                }
            });

        if let Some(u) = open_url {
            if u.starts_with("https://") {
                self.ctx.open_url(egui::OpenUrl::new_tab(u));
            }
        }
        if let Some(n) = dl_idx {
            self.start_download(n);
        }
    }

    fn settings_window(&mut self, ctx: &egui::Context) {
        let t = self.t();
        let mut open = self.settings;
        let mut new_lang = None;
        let mut keys_saved = false;
        let mut folders_changed = false;
        let mut clear_cache = false;

        egui::Window::new(t.settings)
            .open(&mut open)
            .default_width(540.0)
            .resizable(true)
            .collapsible(false)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_source("settings_scroll")
                    .max_height(560.0)
                    .show(ui, |ui| {
                        // Autostart
                        let mut auto = self.cfg.autostart;
                        if ui.checkbox(&mut auto, t.start_with_windows).changed() {
                            match autostart::set(auto) {
                                Ok(()) => {
                                    self.cfg.autostart = auto;
                                    self.cfg.save();
                                }
                                Err(e) => self.status = format!("Autostart: {e}"),
                            }
                        }

                        ui.add_space(10.0);
                        ui.separator();
                        ui.add_space(6.0);

                        // Multi-language selector (Top 50 most spoken languages)
                        let current_meta = self.lang.meta();
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(t.language)
                                    .size(14.5)
                                    .strong()
                                    .color(TEXT_PRIMARY),
                            );
                            pill_badge(
                                ui,
                                &format!("{} ({})", current_meta.native, current_meta.code),
                                BG_ELEVATED,
                                ACCENT_BLUE_HOVER,
                            );
                        });
                        ui.add_space(4.0);
                        ui.add(
                            egui::TextEdit::singleline(&mut self.lang_filter)
                                .hint_text(t.search_language)
                                .desired_width(ui.available_width()),
                        );
                        ui.add_space(6.0);

                        let lf = self.lang_filter.to_lowercase();
                        egui::Frame::none()
                            .fill(BG_INPUT)
                            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                            .rounding(Rounding::same(8.0))
                            .inner_margin(egui::Margin::same(6.0))
                            .show(ui, |ui| {
                                egui::ScrollArea::vertical()
                                    .id_source("lang_list_scroll")
                                    .max_height(155.0)
                                    .auto_shrink([false, true])
                                    .show(ui, |ui| {
                                        for meta in i18n::ALL_LANGS {
                                            if !lf.is_empty()
                                                && !meta.english.to_lowercase().contains(&lf)
                                                && !meta.native.to_lowercase().contains(&lf)
                                                && !meta.code.to_lowercase().contains(&lf)
                                            {
                                                continue;
                                            }
                                            let selected = self.lang == meta.lang;
                                            let label = format!(
                                                "{}  —  {} ({})",
                                                meta.native, meta.english, meta.code
                                            );
                                            if ui.selectable_label(selected, label).clicked() {
                                                new_lang = Some(meta.lang);
                                            }
                                        }
                                    });
                            });

                        ui.add_space(10.0);
                        ui.separator();
                        ui.add_space(6.0);

                        // API keys
                        ui.label(
                            egui::RichText::new(t.api_keys_header)
                                .size(14.5)
                                .strong()
                                .color(TEXT_PRIMARY),
                        );
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            pill_badge(
                                ui,
                                "Nexus Mods",
                                Color32::from_rgba_unmultiplied(218, 142, 53, 30),
                                COLOR_NEXUS,
                            );
                            ui.add(
                                egui::TextEdit::singleline(&mut self.cfg.nexus_api_key)
                                    .password(true)
                                    .desired_width(ui.available_width()),
                            );
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            pill_badge(
                                ui,
                                "CurseForge",
                                Color32::from_rgba_unmultiplied(241, 100, 54, 30),
                                COLOR_CURSEFORGE,
                            );
                            ui.add(
                                egui::TextEdit::singleline(&mut self.cfg.curseforge_api_key)
                                    .password(true)
                                    .desired_width(ui.available_width()),
                            );
                        });
                        ui.add_space(6.0);
                        if primary_button(ui, t.save_keys).clicked() {
                            keys_saved = true;
                        }

                        ui.add_space(10.0);
                        ui.separator();
                        ui.add_space(6.0);

                        // Offline & custom game folders
                        ui.label(
                            egui::RichText::new(t.offline_games_header)
                                .size(14.5)
                                .strong()
                                .color(TEXT_PRIMARY),
                        );
                        ui.add_space(4.0);

                        let mut remove_root = None;
                        for (n, r) in self.cfg.scan_roots.iter().enumerate() {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(r).monospace().size(12.0));
                                if ui.small_button(t.remove).clicked() {
                                    remove_root = Some(n);
                                }
                            });
                        }
                        if let Some(n) = remove_root {
                            self.cfg.scan_roots.remove(n);
                            folders_changed = true;
                        }

                        let mut remove_extra = None;
                        for (n, r) in self.cfg.extra_game_folders.iter().enumerate() {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(r).monospace().size(12.0));
                                if ui.small_button(t.remove).clicked() {
                                    remove_extra = Some(n);
                                }
                            });
                        }
                        if let Some(n) = remove_extra {
                            self.cfg.extra_game_folders.remove(n);
                            folders_changed = true;
                        }

                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            if secondary_button(ui, t.add_games_folder).clicked() {
                                if let Some(p) = util::pick_folder() {
                                    self.cfg.scan_roots.push(p.to_string_lossy().into_owned());
                                    folders_changed = true;
                                }
                            }
                            if secondary_button(ui, t.add_single_game).clicked() {
                                if let Some(p) = util::pick_folder() {
                                    self.cfg
                                        .extra_game_folders
                                        .push(p.to_string_lossy().into_owned());
                                    folders_changed = true;
                                }
                            }
                            if secondary_button(ui, t.clear_cache).clicked() {
                                clear_cache = true;
                            }
                        });

                        ui.add_space(10.0);
                        ui.separator();
                        ui.add_space(4.0);
                        ui.label(egui::RichText::new(t.privacy_notice).size(11.5).color(TEXT_MUTED));
                    });
            });

        self.settings = open;

        if let Some(lang) = new_lang {
            self.set_language(lang);
        }
        if keys_saved {
            self.cfg.save();
            self.providers = providers::all(&self.cfg);
            self.start_board();
        }
        if folders_changed {
            self.cfg.save();
            self.rescan();
        }
        if clear_cache {
            let t = self.t();
            match Config::clear_covers_cache() {
                Ok(_) => {
                    self.status = t.cache_cleared.into();
                    self.start_cover_loader();
                }
                Err(e) => self.status = format!("{}: {e}", t.error),
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
        // Strictly reactive rendering: never call ctx.request_repaint() unconditionally.
        self.pump();
        let t = self.t();

        let top_frame = egui::Frame::none()
            .fill(BG_PANEL)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .inner_margin(egui::Margin::symmetric(16.0, 10.0));

        egui::TopBottomPanel::top("top")
            .frame(top_frame)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if self.sel.is_some()
                        && secondary_button(ui, &format!("< {}", t.back_games)).clicked()
                    {
                        self.sel = None;
                        self.board_gen += 1;
                        self.req_gen += 1;
                        self.results.clear();
                        self.busy = false;
                    }
                    ui.label(
                        egui::RichText::new(t.app_title)
                            .size(18.0)
                            .strong()
                            .color(TEXT_PRIMARY),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if secondary_button(ui, t.settings).clicked() {
                            self.settings = !self.settings;
                        }
                        if self.can_search() {
                            ui.add_space(8.0);
                            let go = primary_button(ui, t.search).clicked();
                            let r = ui.add(
                                egui::TextEdit::singleline(&mut self.query)
                                    .hint_text(t.search_hint)
                                    .desired_width(290.0),
                            );
                            if go
                                || (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                            {
                                self.run_query();
                            }
                        }
                    });
                });
            });

        let status_frame = egui::Frame::none()
            .fill(BG_PANEL)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .inner_margin(egui::Margin::symmetric(16.0, 6.0));

        egui::TopBottomPanel::bottom("status")
            .frame(status_frame)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    // Spinner only renders while actively scanning or downloading/querying -> 0% idle CPU.
                    if self.busy || self.scanning {
                        ui.spinner();
                    }
                    ui.label(egui::RichText::new(&self.status).size(12.0).color(TEXT_MUTED));
                });
            });

        let central_frame = egui::Frame::none()
            .fill(BG_OBSIDIAN)
            .inner_margin(egui::Margin::same(18.0));

        egui::CentralPanel::default()
            .frame(central_frame)
            .show(ctx, |ui| {
                if self.sel.is_none() {
                    self.games_view(ui);
                } else {
                    self.game_view(ui);
                }
            });

        self.settings_window(ctx);
    }
}

fn apply_gaming_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    style.spacing.window_margin = egui::Margin::same(16.0);

    let mut v = egui::Visuals::dark();
    v.panel_fill = BG_OBSIDIAN;
    v.window_fill = BG_PANEL;
    v.window_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    v.window_rounding = Rounding::same(12.0);
    v.extreme_bg_color = BG_INPUT;
    v.faint_bg_color = BG_PANEL;
    v.selection.bg_fill = ACCENT_BLUE;
    v.selection.stroke = Stroke::new(1.0_f32, ACCENT_BLUE_HOVER);

    v.widgets.noninteractive.bg_fill = BG_PANEL;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    v.widgets.noninteractive.rounding = Rounding::same(8.0);

    v.widgets.inactive.bg_fill = BG_ELEVATED;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    v.widgets.inactive.rounding = Rounding::same(8.0);

    v.widgets.hovered.bg_fill = Color32::from_rgb(38, 49, 70);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT_BLUE_HOVER);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.hovered.rounding = Rounding::same(8.0);

    v.widgets.active.bg_fill = ACCENT_BLUE;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT_BLUE_HOVER);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.active.rounding = Rounding::same(8.0);

    style.visuals = v;
    ctx.set_style(style);
}

/// Steam-style 2:3 vertical game poster card with hover lift, border glow, and dark slate footer.
fn draw_steam_game_card(
    ui: &mut egui::Ui,
    game: &Game,
    tex: Option<&egui::TextureHandle>,
    has_mod_folder: bool,
    t: &Strings,
) -> egui::Response {
    let total_size = Vec2::new(CARD_W, COVER_H + FOOTER_H);
    let (alloc_rect, resp) = ui.allocate_exact_size(total_size, egui::Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);

    // Smooth 120ms hover animation; stops repainting completely once settled (0% idle CPU).
    let hover_t = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.12);
    let lift = -4.0 * hover_t;
    let card_rect = alloc_rect.translate(Vec2::new(0.0, lift));

    let cover_rect = egui::Rect::from_min_size(card_rect.min, Vec2::new(CARD_W, COVER_H));
    let footer_rect = egui::Rect::from_min_size(
        egui::pos2(card_rect.min.x, card_rect.min.y + COVER_H),
        Vec2::new(CARD_W, FOOTER_H),
    );

    let top_rounding = Rounding { nw: 8.0, ne: 8.0, sw: 0.0, se: 0.0 };
    let bot_rounding = Rounding { nw: 0.0, ne: 0.0, sw: 8.0, se: 8.0 };
    let full_rounding = Rounding::same(8.0);
    let painter = ui.painter();

    // Subtle outer glow on hover
    if hover_t > 0.01 {
        let glow_alpha = (hover_t * 75.0) as u8;
        painter.rect_stroke(
            card_rect.expand(2.0),
            Rounding::same(10.0),
            Stroke::new(3.0_f32, Color32::from_rgba_unmultiplied(59, 130, 246, glow_alpha)),
        );
    }

    // Top section: full-bleed 2:3 cover image or stylized gradient poster
    if let Some(handle) = tex {
        egui::Image::from_texture(egui::load::SizedTexture::new(
            handle.id(),
            cover_rect.size(),
        ))
        .rounding(top_rounding)
        .paint_at(ui, cover_rect);
    } else {
        draw_gradient_poster(painter, cover_rect, top_rounding, game, false);
    }

    // Top-right launcher pill overlay on cover art
    let badge_w = (game.source.chars().count() as f32 * 6.5 + 14.0).clamp(44.0, 82.0);
    let badge_rect = egui::Rect::from_min_size(
        egui::pos2(cover_rect.max.x - badge_w - 8.0, cover_rect.min.y + 8.0),
        Vec2::new(badge_w, 20.0),
    );
    painter.rect_filled(
        badge_rect,
        Rounding::same(6.0),
        Color32::from_rgba_unmultiplied(13, 16, 23, 200),
    );
    painter.text(
        badge_rect.center(),
        egui::Align2::CENTER_CENTER,
        game.source,
        FontId::proportional(10.5),
        TEXT_PRIMARY,
    );

    // Bottom info footer (#172030 -> #1B2838 on hover)
    let footer_bg = if resp.hovered() {
        CARD_FOOTER_HOVER
    } else {
        CARD_FOOTER
    };
    painter.rect_filled(footer_rect, bot_rounding, footer_bg);

    // Crisp divider between artwork and footer
    painter.line_segment(
        [
            egui::pos2(footer_rect.min.x, footer_rect.min.y),
            egui::pos2(footer_rect.max.x, footer_rect.min.y),
        ],
        Stroke::new(1.0_f32, Color32::from_rgb(30, 44, 64)),
    );

    // Game title (crisp light text, UTF-8 safe truncation)
    let title = truncate_chars(&game.name, 20);
    painter.text(
        egui::pos2(footer_rect.min.x + 10.0, footer_rect.min.y + 11.0),
        egui::Align2::LEFT_TOP,
        title.as_ref(),
        FontId::proportional(13.5),
        TEXT_PRIMARY,
    );

    // Secondary subtitle: status dot + configured mod folder status / platform
    let dot_color = if has_mod_folder {
        COLOR_MODRINTH
    } else {
        TEXT_MUTED
    };
    let sub_text = if has_mod_folder {
        t.mod_folder_ready
    } else {
        t.mod_folder_not_set
    };
    let sub_y = footer_rect.min.y + 37.0;
    painter.circle_filled(egui::pos2(footer_rect.min.x + 14.0, sub_y + 6.0), 3.5, dot_color);
    painter.text(
        egui::pos2(footer_rect.min.x + 23.0, sub_y),
        egui::Align2::LEFT_TOP,
        truncate_chars(sub_text, 20).as_ref(),
        FontId::proportional(11.5),
        TEXT_MUTED,
    );

    // Card outer border
    let border_color = if resp.hovered() {
        ACCENT_BLUE_HOVER
    } else {
        BORDER_SUBTLE
    };
    painter.rect_stroke(
        card_rect,
        full_rounding,
        Stroke::new(if resp.hovered() { 1.5 } else { 1.0_f32 }, border_color),
    );

    resp
}

/// Deterministic dark-gaming gradient poster with stylized game initials when artwork is unavailable.
fn draw_gradient_poster(
    painter: &egui::Painter,
    rect: egui::Rect,
    rounding: Rounding,
    game: &Game,
    compact: bool,
) {
    const PALETTES: &[(Color32, Color32)] = &[
        (Color32::from_rgb(28, 46, 86), Color32::from_rgb(15, 23, 42)),
        (Color32::from_rgb(56, 32, 84), Color32::from_rgb(20, 18, 38)),
        (Color32::from_rgb(22, 68, 72), Color32::from_rgb(13, 26, 36)),
        (Color32::from_rgb(78, 34, 48), Color32::from_rgb(26, 16, 26)),
        (Color32::from_rgb(68, 52, 24), Color32::from_rgb(24, 21, 18)),
        (Color32::from_rgb(26, 58, 78), Color32::from_rgb(14, 22, 34)),
    ];
    let hash = game.id.bytes().fold(0usize, |acc, b| acc.wrapping_mul(31).wrapping_add(b as usize));
    let (top_c, bot_c) = PALETTES[hash % PALETTES.len()];

    painter.rect_filled(rect, rounding, top_c);

    // Stepped vertical darkening bands in lower 65% (avoids top-corner clipping artifacts)
    let steps = 5;
    let start_y = rect.min.y + rect.height() * 0.35;
    let band_h = (rect.max.y - start_y) / steps as f32;
    for s in 0..steps {
        let frac = (s + 1) as f32 / steps as f32;
        let alpha = (frac * 185.0) as u8;
        let band = egui::Rect::from_min_max(
            egui::pos2(rect.min.x, start_y + s as f32 * band_h),
            egui::pos2(rect.max.x, start_y + (s + 1) as f32 * band_h + 0.5),
        );
        painter.rect_filled(
            band,
            Rounding::ZERO,
            Color32::from_rgba_unmultiplied(bot_c.r(), bot_c.g(), bot_c.b(), alpha),
        );
    }

    // Stylized emblem circle + game initials
    let center = rect.center();
    let radius = if compact { 20.0 } else { 38.0 };
    painter.circle_filled(
        center,
        radius,
        Color32::from_rgba_unmultiplied(255, 255, 255, 16),
    );
    painter.circle_stroke(
        center,
        radius,
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 36)),
    );

    let initials = game_initials(&game.name);
    painter.text(
        center,
        egui::Align2::CENTER_CENTER,
        initials,
        FontId::proportional(if compact { 15.0 } else { 28.0 }),
        Color32::from_rgba_unmultiplied(241, 245, 249, 225),
    );
}

fn game_initials(name: &str) -> String {
    let mut out = String::new();
    for word in name.split_whitespace() {
        if let Some(ch) = word.chars().find(|c| c.is_alphanumeric()) {
            for up in ch.to_uppercase() {
                out.push(up);
            }
            if out.chars().count() >= 3 {
                break;
            }
        }
    }
    if out.is_empty() {
        "GM".to_string()
    } else {
        out
    }
}

fn truncate_chars(s: &str, max_chars: usize) -> Cow<'_, str> {
    if s.chars().count() <= max_chars {
        Cow::Borrowed(s)
    } else {
        let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        Cow::Owned(out)
    }
}

fn provider_color(name: &str) -> Color32 {
    match name {
        "Nexus Mods" => COLOR_NEXUS,
        "CurseForge" => COLOR_CURSEFORGE,
        "Modrinth" => COLOR_MODRINTH,
        _ => ACCENT_BLUE,
    }
}

fn pill_badge(ui: &mut egui::Ui, text: &str, bg: Color32, fg: Color32) {
    egui::Frame::none()
        .fill(bg)
        .rounding(Rounding::same(6.0))
        .inner_margin(egui::Margin::symmetric(8.0, 3.0))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(11.5).strong().color(fg));
        });
}

fn primary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(egui::RichText::new(label).strong().color(Color32::WHITE))
            .fill(ACCENT_BLUE)
            .stroke(Stroke::new(1.0_f32, ACCENT_BLUE_HOVER))
            .rounding(Rounding::same(8.0)),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn secondary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(egui::RichText::new(label).color(TEXT_PRIMARY))
            .fill(BG_ELEVATED)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .rounding(Rounding::same(8.0)),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn accent_button(ui: &mut egui::Ui, label: &str, accent: Color32) -> egui::Response {
    ui.add(
        egui::Button::new(egui::RichText::new(label).strong().color(BG_OBSIDIAN))
            .fill(accent)
            .stroke(Stroke::new(1.0_f32, accent))
            .rounding(Rounding::same(8.0)),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Loads a lightweight Windows system fallback font ONLY when a non-Latin/Cyrillic language is active,
/// keeping idle RAM low for default users while rendering CJK/Arabic/Indic/Thai/etc. scripts cleanly.
#[cfg(windows)]
fn ensure_script_font(ctx: &egui::Context, target: ScriptFont, current: &mut ScriptFont) {
    if *current == target {
        return;
    }
    let mut fonts = egui::FontDefinitions::default();
    let candidates: &[&str] = match target {
        ScriptFont::Default => &[],
        ScriptFont::CjkSc => &["msyh.ttc", "simhei.ttf"],
        ScriptFont::CjkTc => &["msjh.ttc", "mingliu.ttc"],
        ScriptFont::Japanese => &["YuGothM.ttc", "meiryo.ttc", "msgothic.ttc"],
        ScriptFont::Korean => &["malgun.ttf"],
        ScriptFont::Arabic => &["segoeui.ttf", "tahoma.ttf", "arial.ttf"],
        ScriptFont::Devanagari => &["Nirmala.ttf", "mangal.ttf"],
        ScriptFont::Bengali
        | ScriptFont::Telugu
        | ScriptFont::Tamil
        | ScriptFont::Kannada
        | ScriptFont::Gujarati
        | ScriptFont::Gurmukhi
        | ScriptFont::Malayalam => &["Nirmala.ttf"],
        ScriptFont::Thai => &["leelawui.ttf", "tahoma.ttf"],
        ScriptFont::Ethiopic => &["ebrima.ttf"],
        ScriptFont::Myanmar => &["mmrtext.ttf"],
    };

    if let Ok(windir) = std::env::var("WINDIR") {
        let dir = PathBuf::from(windir).join("Fonts");
        for file in candidates {
            let p = dir.join(file);
            if let Ok(bytes) = std::fs::read(&p) {
                fonts
                    .font_data
                    .insert("sys_script".to_owned(), egui::FontData::from_owned(bytes));
                fonts
                    .families
                    .entry(egui::FontFamily::Proportional)
                    .or_default()
                    .push("sys_script".to_owned());
                break;
            }
        }
    }

    ctx.set_fonts(fonts);
    *current = target;
}

#[cfg(not(windows))]
fn ensure_script_font(_ctx: &egui::Context, target: ScriptFont, current: &mut ScriptFont) {
    *current = target;
}
