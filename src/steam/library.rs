use super::appinfo;
use super::assets::{Asset, AssetKind, scan_assets};
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

pub struct AppEntry {
    pub id: u32,
    pub name: Option<String>,
    pub kind: Option<String>,
    pub dir: PathBuf,
    pub assets: Vec<Asset>,
    pub mask: u8,
    id_text: String,
    name_lower: String,
}

impl AppEntry {
    pub fn display_name(&self) -> String {
        self.name.clone().unwrap_or_else(|| format!("App {}", self.id))
    }

    pub fn asset(&self, kind: AssetKind) -> Option<&Asset> {
        self.assets.iter().find(|a| a.kind == kind)
    }

    pub fn available_kinds(&self) -> impl Iterator<Item = AssetKind> + '_ {
        AssetKind::ALL.into_iter().filter(|k| self.mask & k.bit() != 0)
    }
}

pub struct Library {
    pub apps: Vec<AppEntry>,
    pub types: Vec<(String, usize)>,
    pub warning: Option<String>,
}

impl Library {
    pub fn empty() -> Self {
        Self { apps: Vec::new(), types: Vec::new(), warning: None }
    }

    /// Retourne les indices des résultats triés par pertinence.
    /// `mask` : types d'images requis (0 = pas de filtre), `app_type` : type d'application.
    pub fn search(&self, query: &str, mask: u8, app_type: Option<&str>) -> Vec<usize> {
        let query = query.trim().to_lowercase();
        let tokens: Vec<&str> = query.split_whitespace().collect();
        let mut hits: Vec<(u8, usize)> = self
            .apps
            .iter()
            .enumerate()
            .filter(|(_, app)| mask == 0 || app.mask & mask != 0)
            .filter(|(_, app)| app_type.is_none_or(|t| app.kind.as_deref() == Some(t)))
            .filter_map(|(i, app)| {
                let rank = if query.is_empty() || app.id_text == query {
                    0
                } else if app.name_lower == query {
                    1
                } else if app.name_lower.starts_with(&query) || app.id_text.starts_with(&query) {
                    2
                } else if tokens.iter().all(|t| app.name_lower.contains(t)) {
                    3
                } else if app.id_text.contains(&query) {
                    4
                } else {
                    return None;
                };
                Some((rank, i))
            })
            .collect();
        hits.sort_by_key(|&(rank, i)| (rank, i));
        hits.into_iter().map(|(_, i)| i).collect()
    }
}

pub fn default_steam_dir() -> PathBuf {
    if let Some(arg) = std::env::args_os().nth(1).map(PathBuf::from).filter(|p| p.is_dir()) {
        return arg;
    }
    if let Some(env) = std::env::var_os("STEAM_PATH") {
        return env.into();
    }
    [r"C:\Program Files (x86)\Steam", r"C:\Program Files\Steam"]
        .iter()
        .map(PathBuf::from)
        .find(|p| p.join("appcache").is_dir())
        .unwrap_or_else(|| PathBuf::from(r"C:\Program Files (x86)\Steam"))
}

fn normalize_type(raw: &str) -> String {
    let lower = raw.to_lowercase();
    if lower == "dlc" {
        return "DLC".into();
    }
    let mut chars = lower.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

pub fn scan(steam_dir: &Path) -> Result<Library> {
    let cache_dir = steam_dir.join("appcache").join("librarycache");
    let entries = std::fs::read_dir(&cache_dir)
        .with_context(|| format!("dossier introuvable : {}", cache_dir.display()))?;

    let (metas, warning) = match appinfo::load(&steam_dir.join("appcache").join("appinfo.vdf")) {
        Ok(m) => (m, None),
        Err(e) => (Default::default(), Some(format!("Noms indisponibles : {e:#}"))),
    };

    let mut apps: Vec<AppEntry> = entries
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| {
            let id: u32 = e.file_name().to_str()?.parse().ok()?;
            let meta = metas.get(&id).cloned().unwrap_or_default();
            let dir = e.path();
            let name = meta.name.map(|n| n.trim().to_owned()).filter(|n| !n.is_empty());
            let assets = scan_assets(&dir);
            let mask = assets.iter().fold(0, |m, a| m | a.kind.bit());
            Some(AppEntry {
                id,
                name_lower: name.as_deref().unwrap_or("").to_lowercase(),
                name,
                kind: meta.kind.as_deref().map(normalize_type),
                assets,
                mask,
                dir,
                id_text: id.to_string(),
            })
        })
        .collect();

    // Les apps nommées d'abord (ordre alphabétique), puis les inconnues par ID.
    apps.sort_by(|a, b| {
        (a.name.is_none(), &a.name_lower, a.id).cmp(&(b.name.is_none(), &b.name_lower, b.id))
    });

    let mut types: Vec<(String, usize)> = Vec::new();
    for kind in apps.iter().filter_map(|a| a.kind.as_ref()) {
        match types.iter_mut().find(|(k, _)| k == kind) {
            Some((_, n)) => *n += 1,
            None => types.push((kind.clone(), 1)),
        }
    }
    types.sort_by(|a, b| b.1.cmp(&a.1));
    Ok(Library { apps, types, warning })
}
