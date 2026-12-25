use egui::{Align2, Color32, CornerRadius, FontId, Rect, RichText, ScrollArea, Sense, Stroke, Ui, pos2, vec2};

use crate::animations::ids as anim_ids;
use crate::data::constants::MONTHS;
use crate::data::find_product;
use crate::i18n::tr;
use crate::image_loader::{ImageLoader, query_url};
use crate::nutrition::product_details_data;
use crate::platform::HapticEvent;
use crate::state::AppState;
use crate::theme::{Palette, alpha};
use crate::ui::icons::{Icon, paint_icon};
use crate::ui::widgets::{
    bold_font, bold_text, paint_product_shot, paint_vertical_gradient, safe_bottom, safe_top,
};

const ORANGE_PRICE: Color32 = Color32::from_rgb(255, 69, 0);
const GREEN: Color32 = Color32::from_rgb(76, 175, 80);

pub fn render_product_details(
    ui: &mut Ui,
    product_id: &'static str,
    state: &mut AppState,
    loader: &mut ImageLoader,
    palette: &Palette,
) {
    let Some(product) = find_product(product_id) else {
        state.close_overlay();
        return;
    };
    let s = tr(state.data.selected_language);
    let info = product_details_data(product);
    let in_cart = state.is_in_cart(product.id);
    let wishlisted = state.is_wishlisted(product.id);
    let top_in = safe_top(ui);
    let bot_in = safe_bottom(ui);

    // 4 deterministic continuous studio camera shots from the exact same verified w=800 photo:
    // guarantees 100% visual continuity with zero different-product mismatches and zero extra HTTP fetches.
    let primary_url = query_url(product.image_query, false);
    let shots = product.gallery_shots();
    loader.prefetch(&primary_url, 800);

    let full = ui.available_rect_before_wrap();
    ui.painter().rect_filled(full, CornerRadius::ZERO, palette.bg);
    let width = full.width();
    let carousel_h = (full.height() * 0.46).clamp(310.0, 420.0) + top_in;
    let acfg = state.data.aurora_config.clone();

    ScrollArea::vertical().id_salt("prod_details_scroll").show(ui, |ui| {
        // Hero image carousel
        let (hero_rect, hero_resp) = ui.allocate_exact_size(vec2(width, carousel_h), Sense::drag());
        let idx = state.details_image_index % shots.len();
        let prev_idx = state.details_prev_image_index % shots.len();

        // Smooth Aurora crossfade between previous studio shot and current shot
        let fade_t = if state.aurora.is_active(&acfg, anim_ids::GALLERY_HERO_CROSSFADE) {
            state.aurora.step_to(0x6A11_E847, 1.0, 260.0, true)
        } else {
            1.0
        };
        if prev_idx != idx && fade_t < 0.99 {
            paint_product_shot(
                ui,
                loader,
                &primary_url,
                hero_rect,
                0.0,
                255,
                800,
                Color32::from_rgb(38, 38, 38),
                shots[prev_idx],
            );
            paint_product_shot(
                ui,
                loader,
                &primary_url,
                hero_rect,
                0.0,
                (fade_t * 255.0).clamp(0.0, 255.0) as u8,
                800,
                Color32::TRANSPARENT,
                shots[idx],
            );
        } else {
            paint_product_shot(
                ui,
                loader,
                &primary_url,
                hero_rect,
                0.0,
                255,
                800,
                Color32::from_rgb(38, 38, 38),
                shots[idx],
            );
        }

        // Gentle horizontal swipe left/right on hero image to browse all 4 shots
        if hero_resp.drag_stopped() {
            let dx = ui.input(|i| i.pointer.interact_pos().zip(i.pointer.press_origin()).map(|(c, o)| c.x - o.x).unwrap_or(0.0));
            if dx < -42.0 {
                state.haptic(HapticEvent::Tick);
                state.set_details_image_index((idx + 1) % shots.len());
            } else if dx > 42.0 {
                state.haptic(HapticEvent::Tick);
                state.set_details_image_index((idx + shots.len() - 1) % shots.len());
            }
        }

        // Gentle top scrim so status bar icons & back button always read cleanly
        paint_vertical_gradient(
            ui.painter(),
            Rect::from_min_size(hero_rect.min, vec2(width, top_in + 68.0)),
            Color32::from_rgba_unmultiplied(0, 0, 0, 120),
            Color32::TRANSPARENT,
        );
        paint_vertical_gradient(
            ui.painter(),
            Rect::from_min_max(pos2(hero_rect.left(), hero_rect.bottom() - 104.0), hero_rect.max),
            Color32::TRANSPARENT,
            Color32::from_rgba_unmultiplied(0, 0, 0, 108),
        );

        // Tap left/right halves to cycle images
        let left_r = Rect::from_min_max(pos2(hero_rect.left(), hero_rect.top() + top_in + 60.0), pos2(hero_rect.center().x, hero_rect.bottom() - 62.0));
        let right_r = Rect::from_min_max(pos2(hero_rect.center().x, hero_rect.top() + top_in + 60.0), pos2(hero_rect.right(), hero_rect.bottom() - 62.0));
        if ui.interact(left_r, ui.scope_id().with("pd_prev"), Sense::click()).clicked() {
            state.haptic(HapticEvent::Tick);
            state.set_details_image_index((idx + shots.len() - 1) % shots.len());
        }
        if ui.interact(right_r, ui.scope_id().with("pd_next"), Sense::click()).clicked() {
            state.haptic(HapticEvent::Tick);
            state.set_details_image_index((idx + 1) % shots.len());
        }

        // Top bar cleared below status bar inset: dark back circle + white "1/4 • Hero" pill
        let back_r = Rect::from_center_size(pos2(hero_rect.left() + 34.0, hero_rect.top() + top_in + 32.0), vec2(44.0, 44.0));
        let back_resp = ui.interact(back_r, ui.scope_id().with("pd_back"), Sense::click());
        ui.painter().circle_filled(back_r.center(), 20.0, Color32::from_rgba_unmultiplied(0, 0, 0, 130));
        paint_icon(ui.painter(), Icon::Back, back_r.center(), 22.0, Color32::WHITE);
        if back_resp.clicked() {
            state.haptic(HapticEvent::Light);
            state.close_overlay();
            return;
        }

        let lang = state.data.selected_language;
        let shot_label = format!("{}/{} • {}", idx + 1, shots.len(), crate::lang_packs::tx(lang, shots[idx].label));
        let badge_g = ui.painter().layout_no_wrap(shot_label, bold_font(12.0), ORANGE_PRICE);
        let badge_w = (badge_g.size().x + 20.0).max(58.0);
        let badge_r = Rect::from_min_size(pos2(hero_rect.right() - badge_w - 14.0, hero_rect.top() + top_in + 18.0), vec2(badge_w, 28.0));
        ui.painter().rect_filled(badge_r, CornerRadius::same(14), Color32::from_rgba_unmultiplied(255, 255, 255, 234));
        ui.painter().galley(pos2(badge_r.center().x - badge_g.size().x * 0.5, badge_r.center().y - badge_g.size().y * 0.5), badge_g, ORANGE_PRICE);

        // Pill indicator dots (24px active orange #FF4500, 8px inactive white@70%)
        let total_dots_w: f32 = (0..shots.len()).map(|i| if i == idx { 24.0 } else { 8.0 }).sum::<f32>() + (shots.len() - 1) as f32 * 8.0;
        let mut dx = hero_rect.center().x - total_dots_w * 0.5;
        let dy = hero_rect.bottom() - 52.0;
        for i in 0..shots.len() {
            let active = i == idx;
            let dw = if active { 24.0 } else { 8.0 };
            let dr = Rect::from_min_size(pos2(dx, dy), vec2(dw, 8.0));
            ui.painter().rect_filled(
                dr,
                CornerRadius::same(4),
                if active { ORANGE_PRICE } else { Color32::from_rgba_unmultiplied(255, 255, 255, 178) },
            );
            if ui.interact(dr.expand(8.0), ui.scope_id().with(("pd_dot", i)), Sense::click()).clicked() {
                state.haptic(HapticEvent::Tick);
                state.set_details_image_index(i);
            }
            dx += dw + 8.0;
        }

        // Overlapping rounded body sheet (marginTop: -36, borderTopRadius: 30, padding: 20)
        ui.add_space(-36.0);
        egui::Frame::new()
            .fill(palette.surface)
            .corner_radius(CornerRadius { nw: 30, ne: 30, sw: 0, se: 0 })
            .inner_margin(20.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());

                // Cohesive 4-thumbnail studio filmstrip showing all continuous angles side by side
                let strip_gap = 8.0;
                let thumb_w = ((ui.available_width() - strip_gap * 3.0) / 4.0).max(58.0);
                let thumb_h = 58.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = vec2(strip_gap, 0.0);
                    for (i, shot) in shots.iter().enumerate() {
                        let active = i == idx;
                        let (tr, tresp) = ui.allocate_exact_size(vec2(thumb_w, thumb_h), Sense::click());
                        let sc = state.aurora.press_scale(&acfg, anim_ids::PRESS_GALLERY_THUMB, 0x7000 + i as u64, tresp.is_pointer_button_down_on());
                        let draw_r = Rect::from_center_size(tr.center(), tr.size() * sc);
                        paint_product_shot(
                            ui,
                            loader,
                            &primary_url,
                            draw_r,
                            10.0,
                            if active { 255 } else { 210 },
                            400,
                            palette.surface_subtle,
                            *shot,
                        );
                        // Subtle caption scrim on bottom of each thumbnail
                        let cap_r = Rect::from_min_max(pos2(draw_r.left(), draw_r.bottom() - 18.0), draw_r.max);
                        ui.painter().rect_filled(
                            cap_r,
                            CornerRadius { nw: 0, ne: 0, sw: 10, se: 10 },
                            Color32::from_rgba_unmultiplied(0, 0, 0, if active { 165 } else { 118 }),
                        );
                        ui.painter().text(
                            cap_r.center(),
                            Align2::CENTER_CENTER,
                            crate::lang_packs::tx(lang, shot.label),
                            bold_font(9.5),
                            Color32::WHITE,
                        );
                        if active {
                            ui.painter().rect_stroke(
                                draw_r,
                                CornerRadius::same(10),
                                Stroke::new(2.5, palette.accent),
                                egui::StrokeKind::Inside,
                            );
                        } else {
                            ui.painter().rect_stroke(
                                draw_r,
                                CornerRadius::same(10),
                                Stroke::new(1.0, palette.border),
                                egui::StrokeKind::Inside,
                            );
                        }
                        if tresp.clicked() {
                            state.haptic(HapticEvent::Tick);
                            state.set_details_image_index(i);
                        }
                    }
                });
                ui.add_space(12.0);

                // Title 28px bold + Price 24px #FF4500
                ui.label(bold_text(crate::lang_packs::prod_name(lang, product), 26.0, palette.text_strong));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let price_val = product.discounted_price();
                    ui.label(bold_text(format!("₹{price_val}"), 24.0, ORANGE_PRICE));
                    if product.discount_percent() > 0 {
                        ui.add_space(6.0);
                        ui.label(RichText::new(format!("₹{}", product.price)).size(16.0).strikethrough().color(palette.text_muted));
                        ui.label(bold_text(format!("{}% off", product.discount_percent()), 13.0, GREEN));
                    }
                });
                ui.add_space(14.0);

                // Freshness Guarantee banner (#E8F5E9)
                egui::Frame::new()
                    .fill(if palette.is_dark { alpha(GREEN, 38) } else { Color32::from_rgb(232, 245, 233) })
                    .corner_radius(12.0)
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
                            ui.painter().circle_filled(ir.center(), 20.0, if palette.is_dark { alpha(GREEN, 60) } else { Color32::from_rgb(200, 230, 201) });
                            paint_icon(ui.painter(), Icon::Leaf, ir.center(), 22.0, GREEN);
                            ui.vertical(|ui| {
                                ui.label(bold_text(s.freshness_guarantee, 16.0, if palette.is_dark { Color32::from_rgb(165, 214, 167) } else { Color32::from_rgb(46, 125, 50) }));
                                ui.label(
                                    RichText::new(
                                        crate::lang_packs::tx(lang, "{} days until expiry")
                                            .replacen("{}", &product.category.expiry_days().to_string(), 1),
                                    )
                                        .size(13.0)
                                        .color(if palette.is_dark { Color32::from_rgb(200, 230, 201) } else { Color32::from_rgb(56, 142, 60) }),
                                );
                            });
                        });
                    });
                ui.add_space(16.0);

                // Actions row: Add to Cart (flex 1, h:50, r:16) + Share (50x50) + Wishlist (50x50)
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                    let add_w = (ui.available_width() - 120.0).max(120.0);
                    let (ar, aresp) = ui.allocate_exact_size(vec2(add_w, 50.0), Sense::click());
                    ui.painter().rect_filled(ar, CornerRadius::same(16), if in_cart { GREEN } else { palette.accent });
                    let label = if in_cart { s.added } else { s.add_to_cart };
                    let galley = ui.painter().layout_no_wrap(label.to_owned(), bold_font(16.0), Color32::WHITE);
                    let tw = 22.0 + 8.0 + galley.size().x;
                    let sx = ar.center().x - tw * 0.5;
                    paint_icon(ui.painter(), if in_cart { Icon::Check } else { Icon::Cart }, pos2(sx + 11.0, ar.center().y), 22.0, Color32::WHITE);
                    ui.painter().galley(pos2(sx + 30.0, ar.center().y - galley.size().y * 0.5), galley, Color32::WHITE);
                    if aresp.clicked() {
                        state.haptic(HapticEvent::Medium);
                        state.add_or_increment_cart(product);
                        state.close_overlay();
                        return;
                    }

                    let sq_bg = if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 26) } else { Color32::from_rgba_unmultiplied(0, 0, 0, 13) };
                    let (sr, sresp) = ui.allocate_exact_size(vec2(50.0, 50.0), Sense::click());
                    ui.painter().rect_filled(sr, CornerRadius::same(16), sq_bg);
                    ui.painter().rect_stroke(sr, CornerRadius::same(16), Stroke::new(1.0, palette.accent), egui::StrokeKind::Inside);
                    paint_icon(ui.painter(), Icon::Share, sr.center(), 22.0, palette.accent);
                    if sresp.clicked() {
                        state.haptic(HapticEvent::Light);
                        ui.ctx().copy_text(format!("{} ({}) — ₹{}\n{}", product.name, product.volume, product.discounted_price(), product.description));
                        state.show_toast("Copied to Share", "Product details copied to clipboard.", false);
                    }

                    let (wr, wresp) = ui.allocate_exact_size(vec2(50.0, 50.0), Sense::click());
                    ui.painter().rect_filled(wr, CornerRadius::same(16), sq_bg);
                    ui.painter().rect_stroke(wr, CornerRadius::same(16), Stroke::new(1.0, palette.accent), egui::StrokeKind::Inside);
                    paint_icon(ui.painter(), if wishlisted { Icon::Heart } else { Icon::HeartOutline }, wr.center(), 22.0, palette.accent);
                    if wresp.clicked() {
                        state.haptic(HapticEvent::Medium);
                        state.toggle_wishlist(product);
                    }
                });
                ui.add_space(18.0);

                // Description box
                egui::Frame::new()
                    .fill(if palette.is_dark { palette.accent_tint10 } else { palette.soft_bg })
                    .corner_radius(15.0)
                    .inner_margin(15.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(crate::lang_packs::prod_desc(lang, product)).size(15.0).color(palette.text));
                    });
                ui.add_space(16.0);

                // Quality Metrics card (blue@6%)
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(33, 150, 243, 15))
                    .corner_radius(20.0)
                    .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(33, 150, 243, 36)))
                    .inner_margin(18.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(bold_text(s.quality_metrics, 19.0, Color32::from_rgb(33, 150, 243)));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let (ir, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
                                paint_icon(ui.painter(), Icon::Shield, ir.center(), 22.0, Color32::from_rgb(33, 150, 243));
                            });
                        });
                        ui.add_space(12.0);
                        let tile_w = ((ui.available_width() - 16.0) / 3.0).max(76.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
                            for (lbl, val, ic, col, desc) in [
                                (crate::lang_packs::tx(lang, "Freshness"), "98%", Icon::Leaf, GREEN, crate::lang_packs::tx(lang, "Harvested within 24 hours")),
                                (crate::lang_packs::tx(lang, "Quality"), "95%", Icon::Star, Color32::from_rgb(255, 152, 0), crate::lang_packs::tx(lang, "Premium grade selection")),
                                (crate::lang_packs::tx(lang, "Purity"), "99%", Icon::Water, Color32::from_rgb(139, 92, 246), crate::lang_packs::tx(lang, "Zero contaminants")),
                            ] {
                                egui::Frame::new()
                                    .fill(alpha(col, 20))
                                    .corner_radius(15.0)
                                    .inner_margin(10.0)
                                    .show(ui, |ui| {
                                        ui.set_width((tile_w - 20.0).max(56.0));
                                        ui.vertical_centered(|ui| {
                                            let (cr, _) = ui.allocate_exact_size(vec2(52.0, 52.0), Sense::hover());
                                            ui.painter().circle_filled(cr.center(), 26.0, alpha(col, 38));
                                            paint_icon(ui.painter(), ic, cr.center(), 26.0, col);
                                            ui.add_space(6.0);
                                            ui.label(bold_text(val, 16.0, col));
                                            ui.label(RichText::new(lbl).size(12.0).color(palette.text_subtle));
                                            ui.label(RichText::new(desc).size(10.0).italics().color(col));
                                        });
                                    });
                            }
                        });
                    });
                ui.add_space(16.0);

                // Seasonal Availability card (horizontal 56x56 month circles Apr–Sep active)
                themed_card(ui, palette, |ui| {
                    card_header_row(ui, Icon::Calendar, s.seasonal_availability, palette);
                    ScrollArea::horizontal().id_salt("season_months").show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                            for (i, m) in MONTHS.iter().enumerate() {
                                let active = (3..=8).contains(&i);
                                ui.vertical(|ui| {
                                    let (cr, _) = ui.allocate_exact_size(vec2(56.0, 56.0), Sense::hover());
                                    let fill = if active {
                                        palette.accent
                                    } else if palette.is_dark {
                                        Color32::from_rgba_unmultiplied(255, 255, 255, 26)
                                    } else {
                                        Color32::from_rgb(240, 240, 240)
                                    };
                                    ui.painter().circle_filled(cr.center(), 28.0, fill);
                                    ui.painter().text(
                                        cr.center(),
                                        Align2::CENTER_CENTER,
                                        crate::lang_packs::tx(lang, m),
                                        if active { bold_font(14.0) } else { FontId::proportional(14.0) },
                                        if active { Color32::WHITE } else { palette.text_muted },
                                    );
                                    ui.add_space(4.0);
                                    let (dr, _) = ui.allocate_exact_size(vec2(56.0, 8.0), Sense::hover());
                                    if active {
                                        ui.painter().circle_filled(dr.center(), 4.0, palette.accent);
                                    }
                                });
                            }
                        });
                    });
                    ui.add_space(8.0);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new(crate::lang_packs::tx(lang, "Best availability from April to September")).size(13.0).color(palette.text_muted));
                    });
                });
                ui.add_space(16.0);

                // Storage Guide card
                themed_card(ui, palette, |ui| {
                    card_header_row(ui, Icon::Thermometer, s.storage_guide, palette);
                    for (idx, (ic, lbl, val)) in [
                        (Icon::Thermometer, crate::lang_packs::tx(lang, "Storage Temperature"), crate::lang_packs::prod_storage(lang, product)),
                        (Icon::Clock, crate::lang_packs::tx(lang, "Best Consumed Within"), crate::lang_packs::tx(lang, "3 days of purchase")),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        egui::Frame::new()
                            .fill(palette.surface_subtle)
                            .corner_radius(14.0)
                            .inner_margin(14.0)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    let (ir, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
                                    ui.painter().circle_filled(
                                        ir.center(),
                                        20.0,
                                        if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 26) } else { Color32::WHITE },
                                    );
                                    paint_icon(ui.painter(), ic, ir.center(), 22.0, palette.accent);
                                    ui.vertical(|ui| {
                                        ui.label(bold_text(lbl, 14.0, palette.text));
                                        ui.label(RichText::new(val).size(13.0).color(palette.text_muted));
                                    });
                                });
                            });
                        if idx == 0 {
                            ui.add_space(10.0);
                        }
                    }
                });
                ui.add_space(16.0);

                // Product Specifications card (#EFEBE9 light / #2a2a2a dark, 2x3 colored badge grid)
                egui::Frame::new()
                    .fill(if palette.is_dark { Color32::from_rgb(42, 42, 42) } else { Color32::from_rgb(239, 235, 233) })
                    .corner_radius(16.0)
                    .inner_margin(18.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(bold_text(s.product_specs, 18.0, if palette.is_dark { Color32::WHITE } else { Color32::from_rgb(93, 64, 55) }));
                        ui.add_space(12.0);
                        let expiry_str = crate::formatters::iso_date_plus_days(product.category.expiry_days());
                        let specs = [
                            (crate::lang_packs::tx(lang, "Volume"), crate::lang_packs::prod_volume(lang, product), Icon::Cube, Color32::from_rgb(121, 85, 72)),
                            (crate::lang_packs::tx(lang, "Expiry"), expiry_str.as_str(), Icon::Calendar, Color32::from_rgb(255, 87, 34)),
                            (crate::lang_packs::tx(lang, "Origin"), crate::lang_packs::prod_origin(lang, product), Icon::Location, Color32::from_rgb(33, 150, 243)),
                            (crate::lang_packs::tx(lang, "Storage"), crate::lang_packs::prod_storage(lang, product), Icon::Thermometer, GREEN),
                            (crate::lang_packs::tx(lang, "Category"), crate::lang_packs::tx(lang, product.category.label()), Icon::Pricetag, Color32::from_rgb(156, 39, 176)),
                            (crate::lang_packs::tx(lang, "SKU"), product.id, Icon::Barcode, Color32::from_rgb(96, 125, 139)),
                        ];
                        let col_w = ((ui.available_width() - 10.0) * 0.5).max(100.0);
                        for pair in (0..specs.len()).step_by(2) {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                                for off in 0..2 {
                                    if let Some(&(lbl, val, ic, col)) = specs.get(pair + off) {
                                        egui::Frame::new()
                                            .fill(palette.surface)
                                            .corner_radius(12.0)
                                            .stroke(Stroke::new(1.0, alpha(col, 48)))
                                            .inner_margin(12.0)
                                            .show(ui, |ui| {
                                                ui.set_width((col_w - 24.0).max(76.0));
                                                ui.vertical(|ui| {
                                                    egui::Frame::new()
                                                        .fill(alpha(col, 24))
                                                        .corner_radius(8.0)
                                                        .inner_margin(6.0)
                                                        .show(ui, |ui| {
                                                            ui.horizontal(|ui| {
                                                                let (ir, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                                                                paint_icon(ui.painter(), ic, ir.center(), 16.0, col);
                                                                ui.label(bold_text(lbl, 13.0, col));
                                                            });
                                                        });
                                                    ui.add_space(6.0);
                                                    ui.label(RichText::new(val).size(13.5).color(palette.text));
                                                });
                                            });
                                    }
                                }
                            });
                            ui.add_space(10.0);
                        }
                    });
                ui.add_space(16.0);

                // Serial Number copy card
                themed_card(ui, palette, |ui| {
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
                        ui.painter().circle_filled(ir.center(), 20.0, palette.accent_tint20);
                        paint_icon(ui.painter(), Icon::Barcode, ir.center(), 22.0, palette.accent);
                        ui.label(bold_text(s.serial_number, 18.0, palette.text));
                    });
                    ui.add_space(10.0);
                    let resp = egui::Frame::new()
                        .fill(palette.surface_subtle)
                        .corner_radius(12.0)
                        .stroke(Stroke::new(1.0, palette.border))
                        .inner_margin(14.0)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(bold_text(&info.serial, 15.0, palette.text));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let (cr, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
                                    paint_icon(ui.painter(), Icon::Copy, cr.center(), 20.0, palette.accent);
                                });
                            });
                        })
                        .response
                        .interact(Sense::click());
                    if resp.clicked() {
                        state.haptic(HapticEvent::Success);
                        ui.ctx().copy_text(info.serial.clone());
                        state.show_toast("Copied!", "Serial number copied to clipboard", false);
                    }
                });
                ui.add_space(16.0);

                // Nutritional Information
                egui::Frame::new()
                    .fill(palette.surface_elevated)
                    .corner_radius(16.0)
                    .inner_margin(18.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(bold_text(s.nutritional_info, 18.0, palette.text));
                        ui.add_space(12.0);
                        let bars = [
                            (crate::lang_packs::tx(lang, "Calories"), info.nutrition.calories as f32, 200.0, "kcal", Color32::from_rgb(255, 107, 107)),
                            (crate::lang_packs::tx(lang, "Protein"), info.nutrition.protein as f32, 10.0, "g", Color32::from_rgb(78, 205, 196)),
                            (crate::lang_packs::tx(lang, "Carbohydrates"), info.nutrition.carbs as f32, 50.0, "g", Color32::from_rgb(69, 183, 209)),
                            (crate::lang_packs::tx(lang, "Fat"), info.nutrition.fat as f32, 10.0, "g", Color32::from_rgb(150, 206, 180)),
                            (crate::lang_packs::tx(lang, "Fiber"), info.nutrition.fiber as f32, 10.0, "g", Color32::from_rgb(255, 215, 64)),
                        ];
                        for (lbl, val, max_v, unit, col) in bars {
                            ui.horizontal(|ui| {
                                let (lr, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
                                ui.painter().circle_filled(lr.center(), 12.0, alpha(col, 36));
                                ui.painter().text(lr.center(), Align2::CENTER_CENTER, lbl.chars().next().map(|c| c.to_string()).unwrap_or_default(), bold_font(12.0), col);
                                ui.label(RichText::new(lbl).size(14.0).color(if palette.is_dark { Color32::WHITE } else { Color32::from_rgb(85, 85, 85) }));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    egui::Frame::new()
                                        .fill(alpha(col, 36))
                                        .corner_radius(10.0)
                                        .inner_margin(egui::Margin::symmetric(8, 3))
                                        .show(ui, |ui| {
                                            ui.label(bold_text(format!("{val:.0} {unit}"), 13.0, palette.text));
                                        });
                                });
                            });
                            ui.add_space(5.0);
                            let (tr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 12.0), Sense::hover());
                            ui.painter().rect_filled(tr, CornerRadius::same(6), if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 20) } else { Color32::from_rgb(238, 238, 238) });
                            ui.painter().rect_stroke(tr, CornerRadius::same(6), Stroke::new(1.0, if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 51) } else { Color32::from_rgb(204, 204, 204) }), egui::StrokeKind::Inside);
                            let pct = (val / max_v).clamp(0.05, 1.0);
                            let anim_k = state.aurora.reveal(
                                &acfg,
                                anim_ids::CHART_CALORIES_SWEEP,
                                crate::formatters::fnv1a_64(product.id) ^ crate::formatters::fnv1a_64(lbl),
                                300.0,
                            );
                            ui.painter().rect_filled(Rect::from_min_size(tr.min, vec2(tr.width() * pct * anim_k, 12.0)), CornerRadius::same(6), col);
                            ui.add_space(12.0);
                        }
                    });
                ui.add_space(16.0);

                // Chemical Composition
                let chem_colors = [
                    Color32::from_rgb(212, 84, 84),
                    Color32::from_rgb(212, 160, 44),
                    Color32::from_rgb(76, 175, 80),
                    Color32::from_rgb(44, 152, 212),
                ];
                egui::Frame::new()
                    .fill(palette.surface_elevated)
                    .corner_radius(16.0)
                    .inner_margin(18.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(bold_text(s.chemical_comp, 18.0, palette.text));
                        ui.add_space(12.0);
                        for (i, chem) in info.chemicals.iter().enumerate() {
                            let c = chem_colors[i % chem_colors.len()];
                            egui::Frame::new()
                                .fill(palette.surface)
                                .corner_radius(12.0)
                                .inner_margin(14.0)
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        let (ir, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
                                        ui.painter().circle_filled(ir.center(), 20.0, alpha(c, 42));
                                        paint_icon(ui.painter(), Icon::Flask, ir.center(), 20.0, c);
                                        ui.vertical(|ui| {
                                            ui.label(bold_text(crate::lang_packs::tx(lang, chem.0), 15.0, palette.text));
                                            ui.label(RichText::new(crate::lang_packs::tx(lang, chem.1)).size(12.0).color(palette.text_muted));
                                        });
                                    });
                                    ui.add_space(8.0);
                                    let (tr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
                                    ui.painter().rect_filled(tr, CornerRadius::same(3), Color32::from_rgb(240, 240, 240));
                                    let pct = ((i + 1) as f32 * 0.25).min(1.0);
                                    ui.painter().rect_filled(Rect::from_min_size(tr.min, vec2(tr.width() * pct, 6.0)), CornerRadius::same(3), c);
                                    ui.add_space(6.0);
                                    ui.label(RichText::new(crate::lang_packs::tx(lang, chem.2)).size(13.0).italics().color(palette.text_muted));
                                });
                            ui.add_space(10.0);
                        }
                    });
                ui.add_space(16.0);

                // Certifications 2x2 grid
                egui::Frame::new()
                    .fill(palette.surface_elevated)
                    .corner_radius(16.0)
                    .inner_margin(18.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(bold_text(s.certifications, 18.0, palette.text));
                        ui.add_space(12.0);
                        let cert_colors = [
                            Color32::from_rgb(212, 84, 84),
                            Color32::from_rgb(139, 178, 44),
                            Color32::from_rgb(44, 178, 128),
                            Color32::from_rgb(64, 118, 212),
                        ];
                        let col_w = ((ui.available_width() - 10.0) * 0.5).max(110.0);
                        for pair in (0..info.certifications.len()).step_by(2) {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                                for off in 0..2 {
                                    let idx = pair + off;
                                    if let Some(cert) = info.certifications.get(idx) {
                                        let c = cert_colors[idx % cert_colors.len()];
                                        egui::Frame::new()
                                            .fill(if palette.is_dark { Color32::from_rgb(26, 26, 26) } else { Color32::from_rgb(254, 254, 254) })
                                            .corner_radius(16.0)
                                            .stroke(Stroke::new(1.0, palette.border))
                                            .inner_margin(14.0)
                                            .show(ui, |ui| {
                                                ui.set_width((col_w - 28.0).max(80.0));
                                                ui.vertical(|ui| {
                                                    let (ir, _) = ui.allocate_exact_size(vec2(54.0, 54.0), Sense::hover());
                                                    ui.painter().circle_filled(ir.center(), 27.0, alpha(c, 55));
                                                    ui.painter().circle_stroke(ir.center(), 27.0, Stroke::new(2.0, c));
                                                    paint_icon(ui.painter(), Icon::Shield, ir.center(), 26.0, c);
                                                    ui.add_space(8.0);
                                                    ui.label(bold_text(crate::lang_packs::tx(lang, cert.0), 15.0, palette.text));
                                                    ui.label(RichText::new(crate::lang_packs::tx(lang, cert.1)).size(12.0).color(palette.text_subtle));
                                                    ui.add_space(8.0);
                                                    egui::Frame::new()
                                                        .fill(alpha(c, if palette.is_dark { 45 } else { 25 }))
                                                        .corner_radius(8.0)
                                                        .inner_margin(6.0)
                                                        .show(ui, |ui| {
                                                            ui.label(bold_text(format!("Valid: {}", cert.2), 11.0, if palette.is_dark { Color32::WHITE } else { c }));
                                                        });
                                                });
                                            });
                                    }
                                }
                            });
                            ui.add_space(10.0);
                        }
                    });
                ui.add_space(32.0 + bot_in);
            });
    });
}

fn themed_card(ui: &mut Ui, palette: &Palette, body: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 13) } else { Color32::WHITE })
        .corner_radius(20.0)
        .stroke(Stroke::new(1.0, palette.border))
        .inner_margin(18.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            body(ui);
        });
}

fn card_header_row(ui: &mut Ui, ic: Icon, title: &str, palette: &Palette) {
    ui.horizontal(|ui| {
        let (ir, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
        paint_icon(ui.painter(), ic, ir.center(), 22.0, palette.accent);
        ui.label(bold_text(title, 18.0, palette.text));
    });
    ui.add_space(12.0);
}
