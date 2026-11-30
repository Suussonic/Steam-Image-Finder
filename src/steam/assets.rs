use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AssetKind {
    Icon,
    Header,
    Capsule,
    Hero,
    HeroBlur,
    Logo,
}

impl AssetKind {
    pub const ALL: [AssetKind; 6] = [
        AssetKind::Icon,
        AssetKind::Header,
        AssetKind::Capsule,
        AssetKind::Hero,
        AssetKind::HeroBlur,
        AssetKind::Logo,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AssetKind::Icon => "Icône",
            AssetKind::Header => "Header",
            AssetKind::Capsule => "Capsule",
            AssetKind::Hero => "Hero",
            AssetKind::HeroBlur => "Hero flou",
            AssetKind::Logo => "Logo",
        }
    }

    pub fn bit(self) -> u8 {
        1 << self as u8
    }

    /// Largeur de l'emplacement d'aperçu dans la liste (la hauteur est fixe).
    pub fn preview_width(self) -> f32 {
        match self {
            AssetKind::Icon => 58.0,
            AssetKind::Capsule => 42.0,
            AssetKind::Logo => 96.0,
            AssetKind::Header | AssetKind::Hero | AssetKind::HeroBlur => 124.0,
        }
    }

    pub fn classify(path: &Path) -> Option<AssetKind> {
        let ext = path.extension()?.to_str()?.to_ascii_lowercase();
        if ext != "jpg" && ext != "png" {
            return None;
        }
        let stem = path.file_stem()?.to_str()?.to_ascii_lowercase();
        if stem.starts_with("library_hero_blur") {
            Some(AssetKind::HeroBlur)
        } else if stem.starts_with("library_hero") {
            Some(AssetKind::Hero)
        } else if stem.starts_with("library_header") || stem.starts_with("header") {
            Some(AssetKind::Header)
        } else if stem.starts_with("library_600x900") || stem.starts_with("library_capsule") {
            Some(AssetKind::Capsule)
        } else if stem.starts_with("logo") {
            Some(AssetKind::Logo)
        } else if stem.len() == 40 && stem.chars().all(|c| c.is_ascii_hexdigit()) {
            Some(AssetKind::Icon)
        } else {
            None
        }
    }
}

pub struct Asset {
    pub kind: AssetKind,
    pub path: PathBuf,
}

/// Les fichiers sont soit à la racine du dossier, soit dans un sous-dossier nommé par hash.
pub fn scan_assets(dir: &Path) -> Vec<Asset> {
    let mut assets = Vec::new();
    let mut visit = |path: PathBuf| {
        if let Some(kind) = AssetKind::classify(&path) {
            assets.push(Asset { kind, path });
        }
    };
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if let Ok(inner) = std::fs::read_dir(&path) {
                    inner.flatten().for_each(|e| visit(e.path()));
                }
            } else {
                visit(path);
            }
        }
    }
    // Les variantes localisées passent après la version de base.
    assets.sort_by_key(|a| {
        let name = a.path.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
        (a.kind as u8, name.contains("_french"), name)
    });
    assets
}
