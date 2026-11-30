//! Accès en lecture seule aux données locales de Steam (aucune requête réseau).

pub mod appinfo;
pub mod assets;
pub mod library;

pub use assets::{Asset, AssetKind};
pub use library::{AppEntry, Library, default_steam_dir, scan};
