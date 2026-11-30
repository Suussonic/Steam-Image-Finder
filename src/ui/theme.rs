use eframe::egui::{self, Color32, FontFamily, FontId, Stroke, TextStyle, vec2};
use std::sync::Arc;

pub const BG: Color32 = Color32::from_rgb(23, 26, 33);
pub const PANEL: Color32 = Color32::from_rgb(30, 34, 43);
pub const CARD: Color32 = Color32::from_rgb(36, 41, 52);
pub const CARD_HOVER: Color32 = Color32::from_rgb(43, 50, 64);
pub const SLOT: Color32 = Color32::from_rgb(20, 23, 29);
pub const TEXT: Color32 = Color32::from_rgb(222, 227, 235);
pub const TEXT_WEAK: Color32 = Color32::from_rgb(132, 142, 158);
pub const ACCENT: Color32 = Color32::from_rgb(102, 192, 244);
pub const GREEN: Color32 = Color32::from_rgb(76, 201, 115);
pub const ON_ACCENT: Color32 = Color32::from_rgb(12, 20, 30);

pub const ROW_GAP: f32 = 6.0;

/// Segoe UI place ses glyphes trop bas dans la boîte de ligne d'egui : on les remonte.
const SEGOE_Y_OFFSET: f32 = -0.09;

pub fn apply(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
        let data = egui::FontData::from_owned(bytes).tweak(egui::FontTweak {
            y_offset_factor: SEGOE_Y_OFFSET,
            ..Default::default()
        });
        fonts.font_data.insert("segoe".into(), Arc::new(data));
        if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
            family.insert(0, "segoe".into());
        }
    }
    ctx.set_fonts(fonts);

    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG;
    visuals.window_fill = PANEL;
    visuals.extreme_bg_color = SLOT;
    visuals.selection.bg_fill = ACCENT.gamma_multiply(0.45);
    visuals.selection.stroke = Stroke::new(1.0, ACCENT);
    visuals.widgets.noninteractive.fg_stroke.color = TEXT;
    let radius = egui::CornerRadius::same(7);
    for (w, fill) in [
        (&mut visuals.widgets.inactive, Color32::from_rgb(50, 58, 74)),
        (&mut visuals.widgets.hovered, Color32::from_rgb(64, 75, 96)),
        (&mut visuals.widgets.active, Color32::from_rgb(78, 91, 116)),
    ] {
        w.corner_radius = radius;
        w.weak_bg_fill = fill;
        w.bg_fill = fill;
        w.bg_stroke = Stroke::NONE;
        w.fg_stroke.color = TEXT;
    }
    ctx.set_visuals(visuals);

    ctx.global_style_mut(|style| {
        style.text_styles = [
            (TextStyle::Heading, FontId::new(19.0, FontFamily::Proportional)),
            (TextStyle::Body, FontId::new(14.5, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(14.0, FontFamily::Proportional)),
            (TextStyle::Small, FontId::new(12.0, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(13.5, FontFamily::Monospace)),
        ]
        .into();
        style.spacing.item_spacing = vec2(8.0, ROW_GAP);
        style.spacing.button_padding = vec2(12.0, 6.0);
    });
}
