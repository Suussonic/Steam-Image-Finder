#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod platform;
mod steam;
mod ui;

use app::SteamFinder;
use eframe::egui;

const APP_NAME: &str = "Steam Image Finder";
const ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

fn main() -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([960.0, 700.0])
        .with_min_inner_size([760.0, 420.0])
        .with_title(APP_NAME);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(ICON_PNG) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(APP_NAME, options, Box::new(|cc| Ok(Box::new(SteamFinder::new(cc)))))
}
