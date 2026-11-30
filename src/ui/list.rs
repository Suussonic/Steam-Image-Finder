use super::theme::*;
use super::widgets::*;
use crate::app::{Action, Copied, CopyKey, SteamFinder};
use crate::steam::{AppEntry, AssetKind};
use crate::ui::thumbnails::Thumbnails;
use eframe::egui::{
    self, CursorIcon, FontFamily, FontId, Frame, Id, Margin, Rect, RichText, Sense, Stroke, pos2,
    vec2,
};

const ROW_HEIGHT: f32 = 76.0;
const PREVIEW_HEIGHT: f32 = 58.0;
const BUTTONS_WIDTH: f32 = 250.0;

type Slots = [(Option<AssetKind>, f32)];

impl SteamFinder {
    pub fn list_top_panel(&mut self, ui: &mut egui::Ui) {
        let mut dirty = false;
        egui::Panel::top("top")
            .frame(Frame::new().fill(PANEL).inner_margin(Margin::symmetric(18, 14)))
            .show(ui, |ui| {
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.query)
                        .hint_text("Rechercher par nom ou par ID…")
                        .font(FontId::new(17.0, FontFamily::Proportional))
                        .margin(Margin::symmetric(12, 9))
                        .desired_width(f32::INFINITY),
                );
                if self.first_frame {
                    response.request_focus();
                    self.first_frame = false;
                }
                dirty |= response.changed();
                ui.add_space(2.0);

                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Images").color(TEXT_WEAK));
                    if chip(ui, "Toutes", self.kind_mask == 0).clicked() {
                        self.kind_mask = 0;
                        dirty = true;
                    }
                    for kind in AssetKind::ALL {
                        let selected = self.kind_mask & kind.bit() != 0;
                        if chip(ui, kind.label(), selected).clicked() {
                            self.kind_mask ^= kind.bit();
                            dirty = true;
                        }
                    }
                    ui.add_space(12.0);
                    ui.label(RichText::new("Type").color(TEXT_WEAK));
                    let current = self.app_type.clone().unwrap_or_else(|| "Tous".into());
                    egui::ComboBox::from_id_salt("app_type")
                        .selected_text(current)
                        .show_ui(ui, |ui| {
                            dirty |= ui.selectable_value(&mut self.app_type, None, "Tous").changed();
                            for (kind, count) in &self.library.types {
                                let label = format!("{kind} ({count})");
                                dirty |= ui
                                    .selectable_value(&mut self.app_type, Some(kind.clone()), label)
                                    .changed();
                            }
                        });
                });
            });
        if dirty {
            self.refresh_results();
        }
    }

    pub fn list_central_panel(&mut self, ui: &mut egui::Ui) -> Option<Action> {
        let mut action = None;
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(18, 12)))
            .show(ui, |ui| {
                if let Some(err) = &self.load_error {
                    ui.colored_label(egui::Color32::LIGHT_RED, err);
                    ui.label("Utilisez « Changer… » pour sélectionner le dossier Steam.");
                    return;
                }
                if self.results.is_empty() {
                    ui.centered_and_justified(|ui| {
                        ui.label(RichText::new("Aucun résultat").size(16.0).color(TEXT_WEAK));
                    });
                    return;
                }

                // Un emplacement d'aperçu par type filtré, sinon un seul (meilleure image dispo).
                let slots: Vec<(Option<AssetKind>, f32)> = if self.kind_mask == 0 {
                    vec![(None, 124.0)]
                } else {
                    AssetKind::ALL
                        .into_iter()
                        .filter(|k| self.kind_mask & k.bit() != 0)
                        .map(|k| (Some(k), k.preview_width()))
                        .collect()
                };

                let Self { library, results, thumbs, copied, .. } = self;
                ui.spacing_mut().item_spacing.y = ROW_GAP;
                egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(
                    ui,
                    ROW_HEIGHT,
                    results.len(),
                    |ui, range| {
                        for row in range {
                            let index = results[row];
                            let width = ui.available_width() - 12.0;
                            let app = &library.apps[index];
                            if let Some(a) = draw_row(ui, app, index, width, &slots, thumbs, copied) {
                                action = Some(a);
                            }
                        }
                    },
                );
            });
        action
    }
}

fn draw_row(
    ui: &mut egui::Ui,
    app: &AppEntry,
    index: usize,
    width: f32,
    slots: &Slots,
    thumbs: &mut Thumbnails,
    copied: &Copied,
) -> Option<Action> {
    let (rect, response) = ui.allocate_exact_size(vec2(width, ROW_HEIGHT), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return None;
    }
    ui.painter()
        .rect_filled(rect, 10.0, if response.hovered() { CARD_HOVER } else { CARD });

    let mut x = rect.left() + 12.0;
    for &(kind, slot_width) in slots {
        let slot = Rect::from_min_size(
            pos2(x, rect.center().y - PREVIEW_HEIGHT / 2.0),
            vec2(slot_width, PREVIEW_HEIGHT),
        );
        let asset = match kind {
            Some(k) => app.asset(k),
            None => [AssetKind::Header, AssetKind::Capsule, AssetKind::Hero, AssetKind::Icon, AssetKind::Logo]
                .into_iter()
                .find_map(|k| app.asset(k)),
        };
        draw_preview(ui, slot, asset, thumbs);
        x += slot_width + 8.0;
    }

    let mut action = None;
    let text_left = x + 6.0;
    let text_width = rect.right() - BUTTONS_WIDTH - 12.0 - text_left;
    if text_width > 60.0 {
        let title = app.display_name();
        let info = format!("ID {}   ·   {}", app.id, app.kind.as_deref().unwrap_or("Inconnu"));
        let kinds = app.available_kinds().map(|k| k.label()).collect::<Vec<_>>().join("  ·  ");
        let kinds = if kinds.is_empty() { "Aucune image".to_string() } else { kinds };

        let title_font = FontId::proportional(16.0);
        let mut galleys = [
            single_line(ui, &title, title_font.clone(), TEXT, text_width),
            single_line(ui, &info, FontId::proportional(13.0), TEXT_WEAK, text_width),
            single_line(ui, &kinds, FontId::proportional(12.0), ACCENT, text_width),
        ];
        let rects = block_rects(text_left, rect.center().y, &galleys, 3.0);

        let title_response = ui
            .interact(rects[0], Id::unique(("title", index)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        let hovered = title_response.hovered();
        if hovered {
            galleys[0] = single_line(ui, &title, title_font, ACCENT, text_width);
            let y = rects[0].bottom() - 1.0;
            ui.painter().line_segment(
                [pos2(rects[0].left(), y), pos2(rects[0].left() + galleys[0].size().x, y)],
                Stroke::new(1.0, ACCENT),
            );
        }
        for (galley, r) in galleys.into_iter().zip(&rects) {
            ui.painter().galley(r.min, galley, TEXT);
        }
        if title_response.clicked() {
            action = Some(Action::Details(index));
        }
    }

    let buttons_rect = Rect::from_min_max(
        pos2(rect.right() - BUTTONS_WIDTH - 12.0, rect.top()),
        pos2(rect.right() - 12.0, rect.bottom()),
    );
    let mut buttons = button_strip(ui, buttons_rect);
    let key = CopyKey::App(index);
    if copy_button(&mut buttons, &key, copied, "Copier", 100.0).clicked() {
        action = Some(Action::Copy(key));
    }
    if action_button(&mut buttons, "Ouvrir").clicked() {
        action = Some(Action::Open(index));
    }
    if action_button(&mut buttons, "ID").on_hover_text("Copier l'ID").clicked() {
        action = Some(Action::CopyId(app.id));
    }
    action
}
