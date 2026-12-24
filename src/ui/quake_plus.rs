use egui::{Align2, Color32, CornerRadius, FontId, RichText, ScrollArea, Sense, Stroke, Ui, vec2};

use crate::data::AnimationStyle;
use crate::data::constants::QUAKE_PLUS_FEATURES;
use crate::state::AppState;
use crate::theme::alpha;
use crate::ui::icons::{Icon, paint_icon};
use crate::ui::widgets::paint_vertical_gradient;

pub fn render_quake_plus(ui: &mut Ui, state: &AppState) {
    let full = ui.available_rect_before_wrap();
    ui.painter().rect_filled(full, CornerRadius::ZERO, Color32::BLACK);
    let grad_rect = egui::Rect::from_min_size(full.min, vec2(full.width(), 280.0));
    paint_vertical_gradient(ui.painter(), grad_rect, Color32::from_rgb(33, 150, 243), Color32::BLACK);

    let t = ui.input(|i| i.time) as f32;
    let pulse = if state.data.selected_animation == AnimationStyle::Aurora {
        1.0 + 0.03 * (t * 2.2).sin()
    } else {
        1.0
    };
    if state.data.selected_animation == AnimationStyle::Aurora {
        ui.ctx().request_repaint();
    }

    ScrollArea::vertical().id_salt("quake_plus_scroll").show(ui, |ui| {
        let width = ui.available_width();
        let (hero_rect, _) = ui.allocate_exact_size(vec2(width, 290.0), Sense::hover());
        ui.painter().text(
            hero_rect.center(),
            Align2::CENTER_CENTER,
            "QUAKE+",
            FontId::proportional(54.0 * pulse),
            Color32::WHITE,
        );
        ui.painter().text(
            egui::pos2(hero_rect.center().x, hero_rect.center().y + 48.0),
            Align2::CENTER_CENTER,
            "Coming Soon",
            FontId::proportional(20.0),
            Color32::from_rgba_unmultiplied(255, 255, 255, 200),
        );

        let icons = [
            Icon::Cash,
            Icon::Brush,
            Icon::Sparkles,
            Icon::Rocket,
            Icon::Clock,
            Icon::Clock,
            Icon::Clock,
            Icon::Clock,
        ];
        ui.add_space(6.0);
        egui::Frame::new().inner_margin(16.0).show(ui, |ui| {
            let col_w = ((ui.available_width() - 12.0) * 0.5).max(120.0);
            for pair_idx in (0..QUAKE_PLUS_FEATURES.len()).step_by(2) {
                ui.horizontal(|ui| {
                    for offset in 0..2 {
                        if let Some(&(title, desc, rgb, disabled)) = QUAKE_PLUS_FEATURES.get(pair_idx + offset) {
                            let c = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                            let a = if disabled { 145 } else { 255 };
                            egui::Frame::new()
                                .fill(Color32::from_rgba_unmultiplied(255, 255, 255, if disabled { 12 } else { 20 }))
                                .corner_radius(18.0)
                                .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 32)))
                                .inner_margin(14.0)
                                .show(ui, |ui| {
                                    ui.set_width((col_w - 28.0).max(80.0));
                                    ui.vertical(|ui| {
                                        let (ir, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
                                        ui.painter().circle_filled(ir.center(), 22.0, alpha(c, 38));
                                        paint_icon(ui.painter(), icons[pair_idx + offset], ir.center(), 22.0, alpha(c, a));
                                        ui.add_space(10.0);
                                        ui.label(RichText::new(title).size(15.0).strong().color(Color32::from_rgba_unmultiplied(255, 255, 255, a)));
                                        ui.add_space(2.0);
                                        ui.label(RichText::new(desc).size(12.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, if disabled { 110 } else { 165 })));
                                    });
                                });
                            if offset == 0 {
                                ui.add_space(12.0);
                            }
                        }
                    }
                });
                ui.add_space(12.0);
            }
        });
        ui.add_space(110.0);
    });
}
