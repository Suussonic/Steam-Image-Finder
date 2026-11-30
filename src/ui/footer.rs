use super::theme::*;
use crate::app::SteamFinder;
use eframe::egui::{self, Align, Color32, Frame, Layout, Margin, RichText};

impl SteamFinder {
    pub fn footer_panel(&mut self, ui: &mut egui::Ui) {
        let mut reload = false;
        egui::Panel::bottom("bottom")
            .frame(Frame::new().fill(PANEL).inner_margin(Margin::symmetric(18, 10)))
            .show(ui, |ui| {
                if !self.status.is_empty() {
                    ui.label(RichText::new(&self.status).color(ACCENT));
                } else if self.detail.is_none() {
                    let hint = if self.kind_mask == 0 {
                        "Copier : copie le dossier complet dans le presse-papiers".to_string()
                    } else {
                        format!("Copier : copie uniquement {}", self.mask_label())
                    };
                    ui.label(RichText::new(hint).small().color(TEXT_WEAK));
                }
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Dossier Steam").small().color(TEXT_WEAK));
                    ui.label(RichText::new(self.steam_dir.display().to_string()).small());
                    if ui.small_button("Changer…").clicked()
                        && let Some(dir) = rfd::FileDialog::new()
                            .set_title("Dossier d'installation de Steam")
                            .pick_folder()
                    {
                        self.steam_dir = dir;
                        reload = true;
                    }
                    if ui.small_button("Rescanner").clicked() {
                        reload = true;
                    }
                    if let Some(w) = &self.library.warning {
                        ui.colored_label(Color32::YELLOW, w);
                    }
                    if self.detail.is_none() {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!(
                                    "{} résultats sur {}",
                                    self.results.len(),
                                    self.library.apps.len()
                                ))
                                .small()
                                .color(TEXT_WEAK),
                            );
                        });
                    }
                });
            });
        if reload {
            self.reload();
        }
    }
}
