use super::theme::*;
use crate::app::{Copied, CopyKey};
use crate::steam::Asset;
use crate::ui::thumbnails::Thumbnails;
use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, FontId, Galley, Id, Layout, Pos2, Rect, RichText,
    Sense, Stroke, UiBuilder, pos2, text::LayoutJob, vec2,
};
use std::sync::Arc;

pub fn format_size(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} Mo", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{} Ko", bytes.div_ceil(1024))
    }
}

pub fn single_line(
    ui: &egui::Ui,
    text: &str,
    font: FontId,
    color: Color32,
    max_width: f32,
) -> Arc<Galley> {
    let mut job = LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap.max_width = max_width.max(0.0);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    ui.painter().layout_job(job)
}

/// Rectangles d'un bloc de lignes de texte, centré verticalement sur `center_y`.
pub fn block_rects(x: f32, center_y: f32, galleys: &[Arc<Galley>], gap: f32) -> Vec<Rect> {
    let total: f32 = galleys.iter().map(|g| g.size().y).sum::<f32>()
        + gap * galleys.len().saturating_sub(1) as f32;
    let mut y = center_y - total / 2.0;
    galleys
        .iter()
        .map(|g| {
            let rect = Rect::from_min_size(pos2(x, y), g.size());
            y += g.size().y + gap;
            rect
        })
        .collect()
}

pub fn chip(ui: &mut egui::Ui, label: &str, selected: bool) -> egui::Response {
    let text = if selected {
        RichText::new(label).color(ON_ACCENT).strong()
    } else {
        RichText::new(label)
    };
    let mut button = egui::Button::new(text).corner_radius(14.0);
    if selected {
        button = button.fill(ACCENT);
    }
    ui.add(button)
}

pub fn action_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(egui::Button::new(label).min_size(vec2(0.0, 32.0)))
}

/// Bouton « Copier » qui vire au vert (« Copié ») avec une coche animée après un clic.
pub fn copy_button(
    ui: &mut egui::Ui,
    key: &CopyKey,
    copied: &Copied,
    label: &str,
    width: f32,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 32.0), Sense::click());
    let active = copied.is_active(key);
    let t = ui.ctx().animate_bool_with_time(Id::unique(("copy", key)), active, 0.25);

    let base = if response.hovered() { ACCENT.lerp_to_gamma(Color32::WHITE, 0.18) } else { ACCENT };
    let painter = ui.painter();
    painter.rect_filled(rect, 7.0, base.lerp_to_gamma(GREEN, t));

    let text = if t > 0.5 { "Copié" } else { label };
    let galley = painter.layout_no_wrap(text.to_owned(), FontId::proportional(14.0), ON_ACCENT);
    let check_w = 12.0;
    let content_w = galley.size().x + (check_w + 6.0) * t;
    let left = rect.center().x - content_w / 2.0;
    let center_y = rect.center().y;
    painter.galley(
        pos2(left + (check_w + 6.0) * t, center_y - galley.size().y / 2.0),
        galley,
        ON_ACCENT,
    );

    if t > 0.0 {
        let origin = pos2(left, center_y - 5.0);
        let points: [Pos2; 3] = [
            origin + vec2(0.0, 5.5),
            origin + vec2(4.0, 9.5),
            origin + vec2(check_w, 1.0),
        ];
        let first = (t * 2.0).min(1.0);
        let second = ((t - 0.5) * 2.0).max(0.0);
        let stroke = Stroke::new(2.2, ON_ACCENT);
        painter.line_segment([points[0], points[0].lerp(points[1], first)], stroke);
        if second > 0.0 {
            painter.line_segment([points[1], points[1].lerp(points[2], second)], stroke);
        }
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// Bouton « retour » : simple flèche dessinée, sans cadre tant qu'il n'est pas survolé.
pub fn back_button(ui: &mut egui::Ui) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(rect, 7.0, CARD_HOVER);
    }
    let color = if response.hovered() { ACCENT } else { TEXT };
    let c = rect.center();
    let stroke = Stroke::new(2.0, color);
    let tip = c + vec2(-7.0, 0.0);
    ui.painter().line_segment([tip, c + vec2(7.0, 0.0)], stroke);
    ui.painter().line_segment([tip, c + vec2(-1.0, -6.0)], stroke);
    ui.painter().line_segment([tip, c + vec2(-1.0, 6.0)], stroke);
    response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text("Retour")
}

pub fn draw_preview(ui: &egui::Ui, slot: Rect, asset: Option<&Asset>, thumbs: &mut Thumbnails) {
    ui.painter().rect_filled(slot, 6.0, SLOT);
    match asset {
        Some(asset) => {
            if let Some((tex, size)) = thumbs.get(&asset.path) {
                let scale = (slot.width() / size.x).min(slot.height() / size.y);
                let shown = Align2::CENTER_CENTER.align_size_within_rect(size * scale, slot);
                egui::Image::new(egui::load::SizedTexture::new(tex, size * scale))
                    .corner_radius(4.0)
                    .paint_at(ui, shown);
            }
        }
        None => {
            ui.painter().text(
                slot.center(),
                Align2::CENTER_CENTER,
                "—",
                FontId::proportional(14.0),
                TEXT_WEAK,
            );
        }
    }
}

pub fn button_strip(ui: &mut egui::Ui, rect: Rect) -> egui::Ui {
    ui.new_child(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::right_to_left(Align::Center)),
    )
}
