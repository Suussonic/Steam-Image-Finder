use crate::platform::{copy_to_clipboard, open_in_explorer, reveal_in_explorer};
use crate::steam::{AssetKind, Library, default_steam_dir, scan};
use crate::ui::thumbnails::Thumbnails;
use eframe::egui;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const COPIED_DURATION: Duration = Duration::from_millis(1800);

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum CopyKey {
    /// Liste : les images filtrées, ou le dossier complet sans filtre.
    App(usize),
    Folder(usize),
    File(PathBuf),
}

pub enum Action {
    Open(usize),
    Reveal(PathBuf),
    Copy(CopyKey),
    CopyId(u32),
    Details(usize),
    Back,
}

#[derive(Default)]
pub struct Copied(HashMap<CopyKey, Instant>);

impl Copied {
    pub fn is_active(&self, key: &CopyKey) -> bool {
        self.0.get(key).is_some_and(|t| t.elapsed() < COPIED_DURATION)
    }
}

pub struct SteamFinder {
    pub steam_dir: PathBuf,
    pub library: Library,
    pub load_error: Option<String>,
    pub query: String,
    pub kind_mask: u8,
    pub app_type: Option<String>,
    pub results: Vec<usize>,
    pub detail: Option<usize>,
    pub status: String,
    pub thumbs: Thumbnails,
    pub copied: Copied,
    pub first_frame: bool,
}

impl SteamFinder {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        crate::ui::theme::apply(&cc.egui_ctx);
        let mut app = Self {
            steam_dir: default_steam_dir(),
            library: Library::empty(),
            load_error: None,
            query: String::new(),
            kind_mask: 0,
            app_type: None,
            results: Vec::new(),
            detail: None,
            status: String::new(),
            thumbs: Thumbnails::new(&cc.egui_ctx),
            copied: Copied::default(),
            first_frame: true,
        };
        app.reload();
        app
    }

    pub fn reload(&mut self) {
        self.thumbs.clear();
        self.detail = None;
        match scan(&self.steam_dir) {
            Ok(lib) => {
                self.library = lib;
                self.load_error = None;
            }
            Err(e) => {
                self.library = Library::empty();
                self.load_error = Some(format!("{e:#}"));
            }
        }
        if self
            .app_type
            .as_ref()
            .is_some_and(|t| !self.library.types.iter().any(|(k, _)| k == t))
        {
            self.app_type = None;
        }
        self.refresh_results();
    }

    pub fn refresh_results(&mut self) {
        self.results = self
            .library
            .search(&self.query, self.kind_mask, self.app_type.as_deref());
    }

    pub fn mask_label(&self) -> String {
        AssetKind::ALL
            .iter()
            .filter(|k| self.kind_mask & k.bit() != 0)
            .map(|k| k.label())
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn copy(&mut self, key: CopyKey, ctx: &egui::Context) {
        let paths: Vec<PathBuf> = match &key {
            CopyKey::App(i) if self.kind_mask != 0 => self.library.apps[*i]
                .assets
                .iter()
                .filter(|a| a.kind.bit() & self.kind_mask != 0)
                .map(|a| a.path.clone())
                .collect(),
            CopyKey::App(i) | CopyKey::Folder(i) => vec![self.library.apps[*i].dir.clone()],
            CopyKey::File(path) => vec![path.clone()],
        };
        if paths.is_empty() {
            self.status = "Aucune image de ce type pour cet élément".into();
            return;
        }
        match copy_to_clipboard(&paths) {
            Ok(()) => {
                self.status = format!(
                    "{} élément(s) dans le presse-papiers : collez-les dans un dossier (Ctrl+V)",
                    paths.len()
                );
                self.copied.0.insert(key, Instant::now());
                ctx.request_repaint_after(COPIED_DURATION + Duration::from_millis(50));
            }
            Err(e) => self.status = format!("Copie impossible : {e}"),
        }
    }

    fn handle(&mut self, action: Action, ctx: &egui::Context) {
        match action {
            Action::Open(i) => {
                let app = &self.library.apps[i];
                let matching = app.assets.iter().find(|a| a.kind.bit() & self.kind_mask != 0);
                let result = match matching {
                    Some(asset) if self.detail.is_none() => reveal_in_explorer(&asset.path),
                    _ => open_in_explorer(&app.dir),
                };
                if let Err(e) = result {
                    self.status = format!("Impossible d'ouvrir l'explorateur : {e}");
                }
            }
            Action::Reveal(path) => {
                if let Err(e) = reveal_in_explorer(&path) {
                    self.status = format!("Impossible d'ouvrir l'explorateur : {e}");
                }
            }
            Action::Copy(key) => self.copy(key, ctx),
            Action::CopyId(id) => {
                ctx.copy_text(id.to_string());
                self.status = format!("ID {id} copié dans le presse-papiers");
            }
            Action::Details(i) => {
                self.detail = Some(i);
                self.status.clear();
            }
            Action::Back => {
                self.detail = None;
                self.status.clear();
            }
        }
    }
}

impl eframe::App for SteamFinder {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.thumbs.poll(&ctx);

        let mut action = None;
        match self.detail {
            Some(index) => {
                if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                    action = Some(Action::Back);
                }
                let top = self.detail_top_panel(ui, index);
                self.footer_panel(ui);
                let central = self.detail_central_panel(ui, index);
                action = central.or(top).or(action);
            }
            None => {
                self.list_top_panel(ui);
                self.footer_panel(ui);
                action = self.list_central_panel(ui);
            }
        }
        if let Some(action) = action {
            self.handle(action, &ctx);
        }
    }
}
