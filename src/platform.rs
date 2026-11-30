//! Intégration Windows : Explorateur et presse-papiers de fichiers.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn open_in_explorer(path: &Path) -> std::io::Result<()> {
    Command::new("explorer").arg(path).spawn().map(|_| ())
}

/// Ouvre l'explorateur avec le fichier sélectionné.
pub fn reveal_in_explorer(path: &Path) -> std::io::Result<()> {
    Command::new("explorer")
        .raw_arg(format!("/select,\"{}\"", path.display()))
        .spawn()
        .map(|_| ())
}

/// Place des fichiers/dossiers dans le presse-papiers : on peut ensuite les coller dans l'Explorateur.
pub fn copy_to_clipboard(paths: &[PathBuf]) -> Result<(), String> {
    let list: Vec<String> = paths.iter().map(|p| p.display().to_string()).collect();
    let _clipboard = clipboard_win::Clipboard::new_attempts(10).map_err(|e| e.to_string())?;
    clipboard_win::raw::empty().map_err(|e| e.to_string())?;
    clipboard_win::raw::set_file_list(&list).map_err(|e| e.to_string())
}
