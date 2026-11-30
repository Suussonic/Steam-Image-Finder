use super::theme::*;
use super::widgets::*;
use crate::app::{Action, Copied, CopyKey, SteamFinder};
use crate::steam::{AppEntry, Asset};
use crate::ui::thumbnails::Thumbnails;
use eframe::egui::{self, FontId, Frame, Margin, Rect, RichText, Sense, pos2, vec2};

const ASSET_ROW_HEIGHT: f32 = 136.0;
const BUTTONS_WIDTH: f32 = 250.0;

impl SteamFinder {
    pub fn detail_top_panel(&self, ui: &mut egui::Ui, index: usize) -> Option<Action> {
        let app = &self.library.apps[index];
        let mut action = None;
        egui::Panel::top("detail_top")
            .frame(Frame::new().fill(PANEL).inner_margin(Margin::symmetric(18, 14)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if back_button(ui).clicked() {
                        action = Some(Action::Back);
                    }
                    ui.label(RichText::new(app.display_name()).heading().strong());
                });
                ui.label(
                    RichText::new(format!(
                        "ID {}   ·   {}   ·   {} fichier(s)   ·   {}",
                        app.id,
                        app.kind.as_deref().unwrap_or("Inconnu"),
                        app.assets.len(),
                        app.dir.display()
                    ))
                    .color(TEXT_WEAK),
                );
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    let key = CopyKey::Folder(index);
                    if copy_button(ui, &key, &self.copied, "Copier le dossier", 150.0).clicked() {
                        action = Some(Action::Copy(key));
                    }
                    if action_button(ui, "Ouvrir le dossier").clicked() {
                        action = Some(Action::Open(index));
                    }
                    if action_button(ui, "Copier l'ID").clicked() {
                        action = Some(Action::CopyId(app.id));
                    }
                });
            });
        action
    }

    pub fn detail_central_panel(&mut self, ui: &mut egui::Ui, index: usize) -> Option<Action> {
        let mut action = None;
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(18, 12)))
            .show(ui, |ui| {
                let Self { library, thumbs, copied, .. } = self;
                let app = &library.apps[index];
                if app.assets.is_empty() {
                    ui.centered_and_justified(|ui| {
                        ui.label(
                            RichText::new("Aucune image pour cet élément").size(16.0).color(TEXT_WEAK),
                        );
                    });
                    return;
                }
                ui.spacing_mut().item_spacing.y = ROW_GAP;
                egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(
                    ui,
                    ASSET_ROW_HEIGHT,
                    app.assets.len(),
                    |ui, range| {
                        for i in range {
                            let width = ui.available_width() - 12.0;
                            if let Some(a) =
                                draw_asset_row(ui, app, &app.assets[i], width, thumbs, copied)
                            {
                                action = Some(a);
                            }
                        }
                    },
                );
            });
        action
    }
}

fn draw_asset_row(
    ui: &mut egui::Ui,
    app: &AppEntry,
    asset: &Asset,
    width: f32,
    thumbs: &mut Thumbnails,
    copied: &Copied,
) -> Option<Action> {
    let (rect, response) = ui.allocate_exact_size(vec2(width, ASSET_ROW_HEIGHT), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return None;
    }
    ui.painter()
        .rect_filled(rect, 10.0, if response.hovered() { CARD_HOVER } else { CARD });

    let slot = Rect::from_min_size(pos2(rect.left() + 12.0, rect.top() + 12.0), vec2(224.0, 112.0));
    draw_preview(ui, slot, Some(asset), thumbs);

    let text_left = slot.right() + 16.0;
    let text_width = rect.right() - BUTTONS_WIDTH - 12.0 - text_left;
    if text_width > 60.0 {
        let file_name = asset.path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let size = std::fs::metadata(&asset.path).map(|m| format_size(m.len())).unwrap_or_default();
        let relative = asset.path.strip_prefix(&app.dir).unwrap_or(&asset.path).display().to_string();
        let mut lines = vec![
            (asset.kind.label().to_string(), FontId::proportional(16.0), TEXT),
            (file_name.clone(), FontId::proportional(13.0), ACCENT),
            (size, FontId::proportional(13.0), TEXT_WEAK),
        ];
        if relative != file_name {
            lines.push((relative, FontId::proportional(12.0), TEXT_WEAK));
        }
        let galleys: Vec<_> = lines
            .into_iter()
            .map(|(text, font, color)| single_line(ui, &text, font, color, text_width))
            .collect();
        let rects = block_rects(text_left, rect.center().y, &galleys, 4.0);
        for (galley, r) in galleys.into_iter().zip(&rects) {
            ui.painter().galley(r.min, galley, TEXT);
        }
    }

    let buttons_rect = Rect::from_min_max(
        pos2(rect.right() - BUTTONS_WIDTH - 12.0, rect.top()),
        pos2(rect.right() - 12.0, rect.bottom()),
    );
    let mut buttons = button_strip(ui, buttons_rect);
    let mut action = None;
    let key = CopyKey::File(asset.path.clone());
    if copy_button(&mut buttons, &key, copied, "Copier", 100.0).clicked() {
        action = Some(Action::Copy(key));
    }
    if action_button(&mut buttons, "Afficher").clicked() {
        action = Some(Action::Reveal(asset.path.clone()));
    }
    action
}
