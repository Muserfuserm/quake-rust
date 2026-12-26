use egui::{Align2, Color32, FontId, RichText, ScrollArea, Sense, Stroke, Ui, pos2, vec2};

use crate::data::AnimationStyle;
use crate::data::constants::QUAKE_PLUS_FEATURES;
use crate::state::AppState;
use crate::theme::alpha;
use crate::ui::icons::{Icon, paint_icon};
use crate::ui::widgets::{bold_font, bold_text, safe_bottom};

pub fn render_quake_plus(ui: &mut Ui, state: &mut AppState) {
    let full = ui.available_rect_before_wrap();

    let acfg = state.data.aurora_config.clone();
    let wave = state.aurora.ambient_wave(&acfg, crate::animations::ids::AMBIENT_PLUS_TITLE, 9.0, 0.0);
    let pulse = if state.data.selected_animation == AnimationStyle::Aurora
        && acfg.is_enabled(crate::animations::ids::AMBIENT_PLUS_TITLE)
    {
        1.0 + (wave - 0.5) * 0.025 * acfg.intensity.motion_scale()
    } else {
        1.0
    };

    ScrollArea::vertical().id_salt("quake_plus_scroll").show(ui, |ui| {
        let width = ui.available_width();
        let hero_h = (full.height() * 0.46).clamp(300.0, 420.0);
        let (hero_rect, _) = ui.allocate_exact_size(vec2(width, hero_h), Sense::hover());

        // Exact RN QuakePlusScreen hero: 64px bold + shadow, "Coming Soon" 24px
        ui.painter().text(
            pos2(hero_rect.center().x + 2.0, hero_rect.center().y - 16.0),
            Align2::CENTER_CENTER,
            "QUAKE+",
            bold_font(64.0 * pulse),
            Color32::from_rgba_unmultiplied(0, 0, 0, 128),
        );
        ui.painter().text(
            pos2(hero_rect.center().x, hero_rect.center().y - 18.0),
            Align2::CENTER_CENTER,
            "QUAKE+",
            bold_font(64.0 * pulse),
            Color32::WHITE,
        );
        ui.painter().text(
            pos2(hero_rect.center().x, hero_rect.center().y + 38.0),
            Align2::CENTER_CENTER,
            crate::lang_packs::tx(state.data.selected_language, "Coming Soon"),
            FontId::proportional(24.0),
            Color32::from_rgba_unmultiplied(255, 255, 255, 204),
        );

        let icons = [
            Icon::Cash,
            Icon::Brush,
            Icon::Sparkles,
            Icon::Bicycle,
            Icon::Clock,
            Icon::Clock,
            Icon::Clock,
            Icon::Clock,
        ];

        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(20, 0))
            .show(ui, |ui| {
                let col_w = ((ui.available_width() - 12.0) * 0.5).max(120.0);
                let lang = state.data.selected_language;
                for pair_idx in (0..QUAKE_PLUS_FEATURES.len()).step_by(2) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = vec2(12.0, 0.0);
                        for offset in 0..2 {
                            if let Some(&(title, desc, rgb, disabled)) = QUAKE_PLUS_FEATURES.get(pair_idx + offset) {
                                let c = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                                let opacity_scale = if disabled { 0.55 } else { 1.0 };
                                let a = (255.0 * opacity_scale) as u8;
                                egui::Frame::new()
                                    .fill(Color32::from_rgba_unmultiplied(255, 255, 255, if disabled { 10 } else { 18 }))
                                    .corner_radius(20.0)
                                    .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 31)))
                                    .inner_margin(18.0)
                                    .show(ui, |ui| {
                                        ui.set_width((col_w - 36.0).max(80.0));
                                        ui.vertical(|ui| {
                                            let (ir, _) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::hover());
                                            ui.painter().circle_filled(ir.center(), 24.0, alpha(c, (34.0 * opacity_scale) as u8));
                                            paint_icon(ui.painter(), icons[pair_idx + offset], ir.center(), 26.0, alpha(c, a));
                                            ui.add_space(12.0);
                                            ui.label(bold_text(crate::lang_packs::tx(lang, title), 16.0, Color32::from_rgba_unmultiplied(255, 255, 255, a)));
                                            ui.add_space(4.0);
                                            ui.label(
                                                RichText::new(crate::lang_packs::tx(lang, desc))
                                                    .size(13.0)
                                                    .color(Color32::from_rgba_unmultiplied(255, 255, 255, (166.0 * opacity_scale) as u8)),
                                            );
                                        });
                                    });
                            }
                        }
                    });
                    ui.add_space(16.0);
                }
            });
        ui.add_space(110.0 + safe_bottom(ui));
    });
}
