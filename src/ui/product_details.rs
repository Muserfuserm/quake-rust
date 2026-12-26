use egui::{Align2, Color32, CornerRadius, FontId, Rect, RichText, ScrollArea, Sense, Stroke, Ui, pos2, vec2};

use crate::animations::ids as anim_ids;
use crate::data::constants::MONTHS;
use crate::data::{complementary_products, distinct_gallery_urls, find_product};
use crate::formatters::{fnv1a_64, format_inr, format_unit_inr};
use crate::i18n::tr;
use crate::image_loader::{ImageLoader, query_url};
use crate::nutrition::{NutritionBasis, product_details_data};
use crate::platform::HapticEvent;
use crate::state::{AppState, Overlay};
use crate::theme::{Palette, alpha};
use crate::ui::icons::{Icon, paint_icon};
use crate::ui::widgets::{
    bold_font, bold_text, paint_cached_image, paint_fssai_symbol, paint_glow_border,
    paint_hero_image, paint_shimmer_sweep, paint_vertical_gradient, safe_bottom, safe_top,
    toggle_switch_animated,
};

const ORANGE_PRICE: Color32 = Color32::from_rgb(255, 69, 0);
const GREEN: Color32 = Color32::from_rgb(76, 175, 80);
const AMBER: Color32 = Color32::from_rgb(245, 158, 11);
const BLUE: Color32 = Color32::from_rgb(33, 150, 243);
const VIOLET: Color32 = Color32::from_rgb(139, 92, 246);
const SHOT_LABELS: [&str; 4] = ["Overview", "Angle 2", "Angle 3", "Angle 4"];
const SUB_FREQS: [&str; 3] = ["Weekly", "Bi-weekly", "Monthly"];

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
    let lang = state.data.selected_language;
    let info = product_details_data(product);
    let wishlisted = state.is_wishlisted(product.id);
    let top_in = safe_top(ui);
    let bot_in = safe_bottom(ui);
    let acfg = state.data.aurora_config.clone();

    // 4 genuinely DISTINCT verified real photos from the exact same food archetype (zero zoomed crops of photo #1!)
    let gallery_urls = distinct_gallery_urls(product);
    for u in gallery_urls {
        loader.prefetch(u, 800);
    }

    // Active pack variant & pricing
    let v_idx = state.details_variant_idx.min(info.variants.len().saturating_sub(1));
    let active_var = &info.variants[v_idx];
    let base_mrp = ((product.price as f32) * active_var.price_multiplier).round().max(1.0) as u32;
    let base_disc = ((product.discounted_price() as f32) * active_var.price_multiplier).round().max(1.0) as u32;
    let effective_unit_price = if state.details_subscribe {
        ((base_disc as f32) * 0.90).round().max(1.0) as u32
    } else {
        base_disc
    };
    let line_total = effective_unit_price.saturating_mul(state.details_qty.max(1));
    let unit_sale_price = effective_unit_price as f32 / active_var.qty.max(1.0);
    let sub_label = state.details_subscribe.then_some(SUB_FREQS[state.details_subscribe_freq % SUB_FREQS.len()]);
    let in_cart_variant = state.data.cart.iter().any(|i| i.product_id == product.id);

    let full = ui.available_rect_before_wrap();
    ui.painter().rect_filled(full, CornerRadius::ZERO, palette.bg);
    let width = full.width();
    let carousel_h = (full.height() * 0.44).clamp(300.0, 410.0) + top_in;

    let mut scroll_area = ScrollArea::vertical().id_salt("prod_details_scroll");
    if let Some(target_y) = state.details_pending_scroll_y.take() {
        scroll_area = scroll_area.vertical_scroll_offset(target_y.max(0.0));
    }

    let scroll_out = scroll_area.show(ui, |ui| {
        // Hero image carousel with horizontal slide + crossfade + subtle Ken Burns drift in Aurora
        let (hero_rect, hero_resp) = ui.allocate_exact_size(vec2(width, carousel_h), Sense::drag());
        let idx = state.details_image_index % gallery_urls.len();
        let prev_idx = state.details_prev_image_index % gallery_urls.len();

        let (kb_zoom, kb_fx, kb_fy) = state.aurora.ken_burns(&acfg, anim_ids::GALLERY_KEN_BURNS);
        let fade_t = if state.aurora.is_active(&acfg, anim_ids::GALLERY_HERO_CROSSFADE) {
            state.aurora.step_to(0x6A11_E847, 1.0, 320.0, true)
        } else {
            1.0
        };
        if prev_idx != idx && fade_t < 0.99 {
            let dir = if (idx + 4 - prev_idx) % 4 <= 2 { 1.0 } else { -1.0 };
            let eased = 1.0 - (1.0 - fade_t).powi(3);
            paint_hero_image(
                ui,
                loader,
                gallery_urls[prev_idx],
                hero_rect,
                ((1.0 - eased * 0.6) * 255.0) as u8,
                800,
                Color32::from_rgb(30, 30, 30),
                1.0,
                0.5,
                0.5,
                -dir * eased * width * 0.35,
            );
            paint_hero_image(
                ui,
                loader,
                gallery_urls[idx],
                hero_rect,
                (eased * 255.0).clamp(0.0, 255.0) as u8,
                800,
                Color32::TRANSPARENT,
                kb_zoom,
                kb_fx,
                kb_fy,
                dir * (1.0 - eased) * width * 0.35,
            );
        } else {
            paint_hero_image(
                ui,
                loader,
                gallery_urls[idx],
                hero_rect,
                255,
                800,
                Color32::from_rgb(30, 30, 30),
                kb_zoom,
                kb_fx,
                kb_fy,
                0.0,
            );
        }

        // Subtle gallery specular sheen sweep in Aurora
        if state.aurora.is_active(&acfg, anim_ids::GALLERY_SHIMMER) {
            if let Some(ph) = state.aurora.shimmer_phase(&acfg, anim_ids::GALLERY_SHIMMER, 5.5) {
                paint_shimmer_sweep(ui.painter(), hero_rect, 0.0, ph, 0.25 * acfg.intensity.motion_scale());
            }
        }

        // Swipe left/right to flip between the 4 distinct real photos
        if hero_resp.drag_stopped() {
            let dx = ui.input(|i| {
                i.pointer
                    .interact_pos()
                    .zip(i.pointer.press_origin())
                    .map(|(c, o)| c.x - o.x)
                    .unwrap_or(0.0)
            });
            if dx < -42.0 {
                state.haptic(HapticEvent::Tick);
                state.set_details_image_index((idx + 1) % 4);
            } else if dx > 42.0 {
                state.haptic(HapticEvent::Tick);
                state.set_details_image_index((idx + 3) % 4);
            }
        }

        // Top & bottom scrims so overlays always stay readable
        paint_vertical_gradient(
            ui.painter(),
            Rect::from_min_size(hero_rect.min, vec2(width, top_in + 68.0)),
            Color32::from_rgba_unmultiplied(0, 0, 0, 128),
            Color32::TRANSPARENT,
        );
        paint_vertical_gradient(
            ui.painter(),
            Rect::from_min_max(pos2(hero_rect.left(), hero_rect.bottom() - 104.0), hero_rect.max),
            Color32::TRANSPARENT,
            Color32::from_rgba_unmultiplied(0, 0, 0, 118),
        );

        // Tap left/right halves to cycle images
        let left_r = Rect::from_min_max(
            pos2(hero_rect.left(), hero_rect.top() + top_in + 60.0),
            pos2(hero_rect.center().x, hero_rect.bottom() - 62.0),
        );
        let right_r = Rect::from_min_max(
            pos2(hero_rect.center().x, hero_rect.top() + top_in + 60.0),
            pos2(hero_rect.right(), hero_rect.bottom() - 62.0),
        );
        if ui.interact(left_r, ui.scope_id().with("pd_prev"), Sense::click()).clicked() {
            state.haptic(HapticEvent::Tick);
            state.set_details_image_index((idx + 3) % 4);
        }
        if ui.interact(right_r, ui.scope_id().with("pd_next"), Sense::click()).clicked() {
            state.haptic(HapticEvent::Tick);
            state.set_details_image_index((idx + 1) % 4);
        }

        // Pill indicator dots
        let total_dots_w: f32 = (0..4).map(|i| if i == idx { 24.0 } else { 8.0 }).sum::<f32>() + 3.0 * 8.0;
        let mut dx = hero_rect.center().x - total_dots_w * 0.5;
        let dy = hero_rect.bottom() - 52.0;
        for i in 0..4 {
            let active = i == idx;
            let dw = if active { 24.0 } else { 8.0 };
            let dr = Rect::from_min_size(pos2(dx, dy), vec2(dw, 8.0));
            ui.painter().rect_filled(
                dr,
                CornerRadius::same(4),
                if active {
                    ORANGE_PRICE
                } else {
                    Color32::from_rgba_unmultiplied(255, 255, 255, 185)
                },
            );
            if ui.interact(dr.expand(8.0), ui.scope_id().with(("pd_dot", i)), Sense::click()).clicked() {
                state.haptic(HapticEvent::Tick);
                state.set_details_image_index(i);
            }
            dx += dw + 8.0;
        }

        // Overlapping rounded body sheet
        ui.add_space(-36.0);
        egui::Frame::new()
            .fill(palette.surface)
            .corner_radius(CornerRadius { nw: 30, ne: 30, sw: 0, se: 0 })
            .inner_margin(20.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());

                // 1. 4-thumbnail REAL photo filmstrip (each thumbnail is its own distinct photo!)
                let strip_gap = 8.0;
                let thumb_w = ((ui.available_width() - strip_gap * 3.0) / 4.0).max(58.0);
                let thumb_h = 62.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = vec2(strip_gap, 0.0);
                    for (i, url) in gallery_urls.iter().enumerate() {
                        let active = i == idx;
                        let (tr, tresp) = ui.allocate_exact_size(vec2(thumb_w, thumb_h), Sense::click());
                        let sc = state.aurora.press_scale(
                            &acfg,
                            anim_ids::PRESS_GALLERY_THUMB,
                            0x7000 + i as u64,
                            tresp.is_pointer_button_down_on(),
                        );
                        let draw_r = Rect::from_center_size(tr.center(), tr.size() * sc);
                        paint_cached_image(
                            ui,
                            loader,
                            url,
                            draw_r,
                            10.0,
                            if active { 255 } else { 215 },
                            320,
                            palette.surface_subtle,
                        );
                        let cap_r = Rect::from_min_max(pos2(draw_r.left(), draw_r.bottom() - 18.0), draw_r.max);
                        ui.painter().rect_filled(
                            cap_r,
                            CornerRadius { nw: 0, ne: 0, sw: 10, se: 10 },
                            Color32::from_rgba_unmultiplied(0, 0, 0, if active { 170 } else { 120 }),
                        );
                        ui.painter().text(
                            cap_r.center(),
                            Align2::CENTER_CENTER,
                            SHOT_LABELS[i],
                            bold_font(9.5),
                            Color32::WHITE,
                        );
                        if active {
                            if state.aurora.is_active(&acfg, anim_ids::GLOW_THUMB_RING) {
                                let w = state.aurora.ambient_wave(&acfg, anim_ids::GLOW_THUMB_RING, 2.4, 0.0);
                                paint_glow_border(ui.painter(), draw_r, 10.0, palette.accent, w);
                            }
                            ui.painter().rect_stroke(draw_r, CornerRadius::same(10), Stroke::new(2.5, palette.accent), egui::StrokeKind::Inside);
                        } else {
                            ui.painter().rect_stroke(draw_r, CornerRadius::same(10), Stroke::new(1.0, palette.border), egui::StrokeKind::Inside);
                        }
                        if tresp.clicked() {
                            state.haptic(HapticEvent::Tick);
                            state.set_details_image_index(i);
                        }
                    }
                });
                ui.add_space(14.0);

                // 2. Title + FSSAI Veg / Non-Veg Symbol
                ui.horizontal(|ui| {
                    paint_fssai_symbol(ui, info.is_veg, 18.0);
                    ui.label(
                        bold_text(
                            if info.is_veg { "Vegetarian" } else { "Non-Vegetarian" },
                            11.5,
                            if info.is_veg { Color32::from_rgb(22, 163, 74) } else { Color32::from_rgb(146, 64, 14) },
                        ),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(product.origin).size(12.0).color(palette.text_muted));
                    });
                });
                ui.add_space(6.0);
                ui.label(bold_text(crate::lang_packs::prod_name(lang, product), 25.0, palette.text_strong));
                ui.add_space(6.0);

                // 3. MRP & Tax Disclosure + Unit Sale Price (Legal Metrology rules)
                ui.horizontal_wrapped(|ui| {
                    ui.label(bold_text(format!("MRP {}", format_inr(effective_unit_price)), 24.0, ORANGE_PRICE));
                    if effective_unit_price < base_mrp {
                        ui.label(
                            RichText::new(format_inr(base_mrp))
                                .size(15.0)
                                .strikethrough()
                                .color(palette.text_muted),
                        );
                        let off_pct = ((base_mrp - effective_unit_price) as f32 / base_mrp as f32 * 100.0).round() as u32;
                        ui.label(bold_text(format!("{off_pct}% off"), 13.0, GREEN));
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("(Inclusive of all taxes)").size(11.5).color(palette.text_muted));
                    ui.label(RichText::new("•").size(11.5).color(palette.text_muted));
                    ui.label(bold_text(format!("Unit Price: {}", format_unit_inr(unit_sale_price, active_var.unit)), 12.0, palette.accent));
                });
                ui.add_space(12.0);

                // 4. Freshness Guarantee (REAL unique expiry & harvest timing per product!)
                egui::Frame::new()
                    .fill(if palette.is_dark { alpha(GREEN, 38) } else { Color32::from_rgb(232, 245, 233) })
                    .corner_radius(12.0)
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
                            ui.painter().circle_filled(
                                ir.center(),
                                20.0,
                                if palette.is_dark { alpha(GREEN, 60) } else { Color32::from_rgb(200, 230, 201) },
                            );
                            paint_icon(ui.painter(), Icon::Leaf, ir.center(), 22.0, GREEN);
                            ui.vertical(|ui| {
                                ui.label(bold_text(
                                    s.freshness_guarantee,
                                    15.5,
                                    if palette.is_dark { Color32::from_rgb(165, 214, 167) } else { Color32::from_rgb(46, 125, 50) },
                                ));
                                ui.label(
                                    RichText::new(&info.freshness_summary)
                                        .size(12.5)
                                        .color(if palette.is_dark { Color32::from_rgb(200, 230, 201) } else { Color32::from_rgb(56, 142, 60) }),
                                );
                            });
                        });
                    });
                ui.add_space(14.0);

                // 5. Pack Size / Variant Selector + Quantity Stepper
                themed_card(ui, palette, |ui| {
                    ui.label(bold_text("Select Pack Size", 14.5, palette.text_strong));
                    ui.add_space(8.0);
                    let vn = info.variants.len().max(1);
                    let vgap = 8.0;
                    let vw = ((ui.available_width() - vgap * (vn.saturating_sub(1)) as f32) / vn as f32).max(66.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = vec2(vgap, 0.0);
                        for (vi, var) in info.variants.iter().enumerate() {
                            let active = vi == v_idx;
                            let v_price = ((product.discounted_price() as f32) * var.price_multiplier).round().max(1.0) as u32;
                            let chip_bg = if active {
                                palette.accent_tint15
                            } else {
                                palette.surface_subtle
                            };
                            let (vr, vresp) = ui.allocate_exact_size(vec2(vw, 48.0), Sense::click());
                            let sc = state.aurora.press_scale(&acfg, anim_ids::PRESS_VARIANT, 0x8100 + vi as u64, vresp.is_pointer_button_down_on());
                            let dr = Rect::from_center_size(vr.center(), vr.size() * sc);
                            ui.painter().rect_filled(dr, CornerRadius::same(12), chip_bg);
                            ui.painter().rect_stroke(
                                dr,
                                CornerRadius::same(12),
                                Stroke::new(if active { 2.0 } else { 1.0 }, if active { palette.accent } else { palette.border }),
                                egui::StrokeKind::Inside,
                            );
                            ui.painter().text(pos2(dr.center().x, dr.top() + 16.0), Align2::CENTER_CENTER, &var.label, bold_font(12.5), if active { palette.accent } else { palette.text_strong });
                            ui.painter().text(pos2(dr.center().x, dr.top() + 34.0), Align2::CENTER_CENTER, format_inr(v_price), FontId::proportional(10.5), palette.text_muted);
                            if vresp.clicked() {
                                state.haptic(HapticEvent::Selection);
                                state.details_variant_idx = vi;
                                state.aurora.restart(0xBA51_5000);
                            }
                        }
                    });
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        ui.label(bold_text("Quantity", 14.0, palette.text_strong));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let (pr, presp) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::click());
                            let psc = state.aurora.press_scale(&acfg, anim_ids::PRESS_QTY, 0x8201, presp.is_pointer_button_down_on());
                            ui.painter().circle_filled(pr.center(), 17.0 * psc, palette.accent);
                            paint_icon(ui.painter(), Icon::Plus, pr.center(), 16.0, Color32::WHITE);
                            if presp.clicked() {
                                state.haptic(HapticEvent::Tick);
                                state.details_qty = (state.details_qty + 1).min(20);
                            }

                            ui.add_space(8.0);
                            ui.label(bold_text(state.details_qty.to_string(), 17.0, palette.text_strong));
                            ui.add_space(8.0);

                            let (mr, mresp) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::click());
                            let msc = state.aurora.press_scale(&acfg, anim_ids::PRESS_QTY, 0x8202, mresp.is_pointer_button_down_on());
                            ui.painter().circle_filled(mr.center(), 17.0 * msc, palette.surface_subtle);
                            ui.painter().circle_stroke(mr.center(), 17.0 * msc, Stroke::new(1.0, palette.border));
                            paint_icon(ui.painter(), Icon::Minus, mr.center(), 16.0, palette.text);
                            if mresp.clicked() {
                                state.haptic(HapticEvent::Tick);
                                state.details_qty = state.details_qty.saturating_sub(1).max(1);
                            }
                        });
                    });
                });
                ui.add_space(12.0);

                // 6. Subscribe & Save 10% / Reorder Option
                egui::Frame::new()
                    .fill(if state.details_subscribe {
                        alpha(VIOLET, if palette.is_dark { 42 } else { 22 })
                    } else {
                        palette.surface_subtle
                    })
                    .corner_radius(16.0)
                    .stroke(Stroke::new(1.0, if state.details_subscribe { VIOLET } else { palette.border }))
                    .inner_margin(14.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::hover());
                            ui.painter().circle_filled(ir.center(), 14.0, alpha(VIOLET, 40));
                            paint_icon(ui.painter(), Icon::RefreshCircle, ir.center(), 17.0, VIOLET);
                            ui.vertical(|ui| {
                                ui.label(bold_text("Subscribe & Save 10%", 14.0, palette.text_strong));
                                ui.label(RichText::new("Auto-reorder at your rhythm • Cancel anytime").size(11.5).color(palette.text_muted));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let sw_t = state.aurora.switch_pos(&acfg, anim_ids::TOGGLE_KNOB_SLIDE, 0x50B1, state.details_subscribe);
                                if toggle_switch_animated(
                                    ui,
                                    sw_t,
                                    VIOLET,
                                    if palette.is_dark { Color32::from_rgb(56, 56, 62) } else { Color32::from_rgb(214, 218, 224) },
                                    true,
                                )
                                .clicked()
                                {
                                    state.haptic(HapticEvent::Selection);
                                    state.details_subscribe = !state.details_subscribe;
                                }
                            });
                        });
                        if state.details_subscribe {
                            ui.add_space(10.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
                                let fw = ((ui.available_width() - 16.0) / 3.0).max(70.0);
                                for (fi, freq) in SUB_FREQS.iter().enumerate() {
                                    let sel = state.details_subscribe_freq == fi;
                                    let (fr, fresp) = ui.allocate_exact_size(vec2(fw, 32.0), Sense::click());
                                    ui.painter().rect_filled(fr, CornerRadius::same(10), if sel { VIOLET } else { palette.surface });
                                    ui.painter().text(fr.center(), Align2::CENTER_CENTER, *freq, bold_font(12.0), if sel { Color32::WHITE } else { palette.text });
                                    if fresp.clicked() {
                                        state.haptic(HapticEvent::Tick);
                                        state.details_subscribe_freq = fi;
                                    }
                                }
                            });
                        }
                    });
                ui.add_space(14.0);

                // 7. Primary Actions Row: Add to Cart (with live total + Aurora shimmer & glow) + Share + Wishlist
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                    let add_w = (ui.available_width() - 120.0).max(120.0);
                    let (ar, aresp) = ui.allocate_exact_size(vec2(add_w, 52.0), Sense::click());
                    let btn_sc = state.aurora.press_scale(&acfg, anim_ids::PRESS_CART_CIRCLE, 0xADD1, aresp.is_pointer_button_down_on());
                    let draw_ar = Rect::from_center_size(ar.center(), ar.size() * btn_sc);
                    let cta_col = if state.details_subscribe { VIOLET } else if in_cart_variant { GREEN } else { palette.accent };
                    if state.aurora.is_active(&acfg, anim_ids::GLOW_CTA) {
                        let gw = state.aurora.ambient_wave(&acfg, anim_ids::GLOW_CTA, 2.6, 0.0);
                        paint_glow_border(ui.painter(), draw_ar, 16.0, cta_col, gw * acfg.intensity.motion_scale().min(1.4));
                    }
                    ui.painter().rect_filled(draw_ar, CornerRadius::same(16), cta_col);
                    if state.aurora.is_active(&acfg, anim_ids::SHIMMER_ADD_CART) {
                        if let Some(ph) = state.aurora.shimmer_phase(&acfg, anim_ids::SHIMMER_ADD_CART, 2.8) {
                            paint_shimmer_sweep(ui.painter(), draw_ar, 16.0, ph, 0.85 * acfg.intensity.motion_scale());
                        }
                    }
                    let verb = if state.details_subscribe { "Subscribe" } else { s.add_to_cart };
                    let cta_txt = format!("{verb} • {}", format_inr(line_total));
                    let galley = ui.painter().layout_no_wrap(cta_txt, bold_font(15.0), Color32::WHITE);
                    let tw = 20.0 + 8.0 + galley.size().x;
                    let sx = draw_ar.center().x - tw * 0.5;
                    paint_icon(ui.painter(), if state.details_subscribe { Icon::RefreshCircle } else { Icon::Cart }, pos2(sx + 10.0, draw_ar.center().y), 20.0, Color32::WHITE);
                    ui.painter().galley(pos2(sx + 28.0, draw_ar.center().y - galley.size().y * 0.5), galley, Color32::WHITE);
                    if aresp.clicked() {
                        state.haptic(HapticEvent::Medium);
                        state.add_variant_to_cart(product, &active_var.label, effective_unit_price, state.details_qty, sub_label);
                    }

                    let sq_bg = if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 26) } else { Color32::from_rgba_unmultiplied(0, 0, 0, 13) };
                    let (sr, sresp) = ui.allocate_exact_size(vec2(52.0, 52.0), Sense::click());
                    ui.painter().rect_filled(sr, CornerRadius::same(16), sq_bg);
                    ui.painter().rect_stroke(sr, CornerRadius::same(16), Stroke::new(1.0, palette.accent), egui::StrokeKind::Inside);
                    paint_icon(ui.painter(), Icon::Share, sr.center(), 22.0, palette.accent);
                    if sresp.clicked() {
                        state.haptic(HapticEvent::Light);
                        ui.ctx().copy_text(format!("{} ({}) — {}\n{}", product.name, active_var.label, format_inr(effective_unit_price), product.description));
                        state.show_toast("Copied to Share", "Product details copied to clipboard.", false);
                    }

                    let (wr, wresp) = ui.allocate_exact_size(vec2(52.0, 52.0), Sense::click());
                    ui.painter().rect_filled(wr, CornerRadius::same(16), sq_bg);
                    ui.painter().rect_stroke(wr, CornerRadius::same(16), Stroke::new(1.0, palette.accent), egui::StrokeKind::Inside);
                    paint_icon(ui.painter(), if wishlisted { Icon::Heart } else { Icon::HeartOutline }, wr.center(), 22.0, palette.accent);
                    if wresp.clicked() {
                        state.haptic(HapticEvent::Medium);
                        state.toggle_wishlist(product);
                    }
                });
                ui.add_space(10.0);

                // 8. Return & Refund Policy near Add to Cart
                egui::Frame::new()
                    .fill(if palette.is_dark { alpha(AMBER, 28) } else { Color32::from_rgb(255, 248, 225) })
                    .corner_radius(12.0)
                    .stroke(Stroke::new(1.0, alpha(AMBER, 90)))
                    .inner_margin(10.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
                            paint_icon(ui.painter(), Icon::Shield, ir.center(), 18.0, AMBER);
                            ui.add(egui::Label::new(RichText::new(info.return_policy).size(11.5).color(palette.text)).wrap());
                        });
                    });
                ui.add_space(16.0);

                // 9. Description box
                egui::Frame::new()
                    .fill(if palette.is_dark { palette.accent_tint10 } else { palette.soft_bg })
                    .corner_radius(15.0)
                    .inner_margin(15.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(crate::lang_packs::prod_desc(lang, product)).size(14.5).color(palette.text));
                    });
                ui.add_space(16.0);

                // 10. Serving & Pairing Guide ("How to Enjoy")
                themed_card(ui, palette, |ui| {
                    card_header_row(ui, Icon::Sparkles, "How to Enjoy • Serving & Pairing", palette);
                    ui.label(bold_text(info.serving_guide.temp, 13.5, palette.accent));
                    ui.add_space(4.0);
                    ui.label(RichText::new(info.serving_guide.tip).size(12.5).color(palette.text_muted));
                    ui.add_space(10.0);
                    ui.label(bold_text("Classic Pairings", 12.0, palette.text_strong));
                    ui.add_space(6.0);
                    let avail_w = ui.available_width();
                    let pill_h = 26.0;
                    let gap = 7.0;
                    let mut rows: Vec<Vec<(String, f32)>> = vec![Vec::new()];
                    let mut row_w = 0.0f32;
                    for pair in info.serving_guide.pairings {
                        let g = ui.painter().layout_no_wrap(pair.to_owned(), bold_font(11.5), palette.accent);
                        let pw = (g.size().x + 20.0).min(avail_w);
                        if !rows.last().unwrap().is_empty() && row_w + gap + pw > avail_w {
                            rows.push(Vec::new());
                            row_w = 0.0;
                        }
                        if !rows.last().unwrap().is_empty() {
                            row_w += gap;
                        }
                        rows.last_mut().unwrap().push((pair.to_owned(), pw));
                        row_w += pw;
                    }
                    for row in rows {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = vec2(gap, 0.0);
                            for (txt, pw) in row {
                                let (pr, _) = ui.allocate_exact_size(vec2(pw, pill_h), Sense::hover());
                                ui.painter().rect_filled(pr, CornerRadius::same(13), palette.accent_tint10);
                                ui.painter().text(pr.center(), Align2::CENTER_CENTER, txt, bold_font(11.5), palette.accent);
                            }
                        });
                        ui.add_space(6.0);
                    }
                });
                ui.add_space(16.0);

                // 11. Quality Metrics (3 UNIQUE domain-specific metrics per food family!)
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(33, 150, 243, 15))
                    .corner_radius(20.0)
                    .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(33, 150, 243, 42)))
                    .inner_margin(18.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(bold_text(s.quality_metrics, 18.5, BLUE));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let (ir, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
                                paint_icon(ui.painter(), Icon::Shield, ir.center(), 22.0, BLUE);
                            });
                        });
                        ui.add_space(12.0);
                        let tile_w = ((ui.available_width() - 16.0) / 3.0).max(76.0);
                        let cols = [GREEN, AMBER, VIOLET];
                        let icons = [Icon::Leaf, Icon::Star, Icon::Water];
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
                            for (mi, qm) in info.quality_metrics.iter().enumerate() {
                                let col = cols[mi];
                                egui::Frame::new()
                                    .fill(alpha(col, 20))
                                    .corner_radius(15.0)
                                    .inner_margin(10.0)
                                    .show(ui, |ui| {
                                        ui.set_width((tile_w - 20.0).max(56.0));
                                        ui.vertical_centered(|ui| {
                                            let (cr, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
                                            ui.painter().circle_filled(cr.center(), 22.0, alpha(col, 40));
                                            paint_icon(ui.painter(), icons[mi], cr.center(), 22.0, col);
                                            ui.add_space(6.0);
                                            ui.label(bold_text(&qm.value, 14.5, col));
                                            ui.label(bold_text(qm.label, 11.0, palette.text_strong));
                                            let (br, _) = ui.allocate_exact_size(vec2(ui.available_width().max(40.0), 5.0), Sense::hover());
                                            ui.painter().rect_filled(br, CornerRadius::same(3), Color32::from_rgba_unmultiplied(128, 128, 128, 45));
                                            let k = state.aurora.reveal(&acfg, anim_ids::CHART_CALORIES_SWEEP, fnv1a_64(product.id) ^ (0x9900 + mi as u64), 380.0);
                                            ui.painter().rect_filled(Rect::from_min_size(br.min, vec2(br.width() * qm.pct * k, 5.0)), CornerRadius::same(3), col);
                                            ui.add_space(3.0);
                                            ui.label(RichText::new(qm.desc).size(9.5).italics().color(palette.text_muted));
                                        });
                                    });
                            }
                        });
                    });
                ui.add_space(16.0);

                // 12. Seasonal Availability (UNIQUE per food family!)
                themed_card(ui, palette, |ui| {
                    card_header_row(ui, Icon::Calendar, s.seasonal_availability, palette);
                    ScrollArea::horizontal().id_salt("season_months").show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                            for (i, m) in MONTHS.iter().enumerate() {
                                let active = info.seasonal_months[i];
                                ui.vertical(|ui| {
                                    let (cr, _) = ui.allocate_exact_size(vec2(50.0, 50.0), Sense::hover());
                                    let fill = if active {
                                        palette.accent
                                    } else if palette.is_dark {
                                        Color32::from_rgba_unmultiplied(255, 255, 255, 24)
                                    } else {
                                        Color32::from_rgb(240, 240, 240)
                                    };
                                    ui.painter().circle_filled(cr.center(), 25.0, fill);
                                    ui.painter().text(
                                        cr.center(),
                                        Align2::CENTER_CENTER,
                                        crate::lang_packs::tx(lang, m),
                                        if active { bold_font(13.0) } else { FontId::proportional(13.0) },
                                        if active { Color32::WHITE } else { palette.text_muted },
                                    );
                                    ui.add_space(3.0);
                                    let (dr, _) = ui.allocate_exact_size(vec2(50.0, 6.0), Sense::hover());
                                    if active {
                                        ui.painter().circle_filled(dr.center(), 3.0, palette.accent);
                                    }
                                });
                            }
                        });
                    });
                    ui.add_space(8.0);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new(info.season_note).size(12.0).color(palette.text_muted));
                    });
                });
                ui.add_space(16.0);

                // 13. Storage Guide (real storage temp + real unsealed window!)
                themed_card(ui, palette, |ui| {
                    card_header_row(ui, Icon::Thermometer, s.storage_guide, palette);
                    for (ix, (ic, lbl, val)) in [
                        (Icon::Thermometer, "Storage Temperature".to_owned(), crate::lang_packs::prod_storage(lang, product).to_owned()),
                        (Icon::Clock, "After Opening".to_owned(), info.best_consumed.clone()),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        egui::Frame::new()
                            .fill(palette.surface_subtle)
                            .corner_radius(14.0)
                            .inner_margin(12.0)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    let (ir, _) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::hover());
                                    ui.painter().circle_filled(ir.center(), 19.0, palette.accent_tint15);
                                    paint_icon(ui.painter(), ic, ir.center(), 20.0, palette.accent);
                                    ui.vertical(|ui| {
                                        ui.label(bold_text(lbl, 13.5, palette.text_strong));
                                        ui.label(RichText::new(val).size(12.0).color(palette.text_muted));
                                    });
                                });
                            });
                        if ix == 0 {
                            ui.add_space(8.0);
                        }
                    }
                });
                ui.add_space(16.0);

                // 14. Product Specifications (2x3 colored badge grid)
                egui::Frame::new()
                    .fill(if palette.is_dark { Color32::from_rgb(42, 42, 42) } else { Color32::from_rgb(239, 235, 233) })
                    .corner_radius(16.0)
                    .inner_margin(18.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(bold_text(s.product_specs, 18.0, if palette.is_dark { Color32::WHITE } else { Color32::from_rgb(93, 64, 55) }));
                        ui.add_space(10.0);
                        let shelf_txt = format!("{} days", info.expiry_days);
                        let specs_owned: [(&str, &str, Icon, Color32); 6] = [
                            ("Pack Size", active_var.label.as_str(), Icon::Cube, Color32::from_rgb(121, 85, 72)),
                            ("Best Before", info.expiry_date.as_str(), Icon::Calendar, Color32::from_rgb(255, 87, 34)),
                            ("Origin", product.origin, Icon::Location, BLUE),
                            ("Shelf Life", shelf_txt.as_str(), Icon::Thermometer, GREEN),
                            ("Category", product.category.label(), Icon::Pricetag, Color32::from_rgb(156, 39, 176)),
                            ("SKU", product.id, Icon::Barcode, Color32::from_rgb(96, 125, 139)),
                        ];
                        let col_w = ((ui.available_width() - 10.0) * 0.5).max(100.0);
                        for pair in (0..6).step_by(2) {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                                for off in 0..2 {
                                    let (lbl, val, ic, col) = specs_owned[pair + off];
                                    egui::Frame::new()
                                        .fill(palette.surface)
                                        .corner_radius(12.0)
                                        .stroke(Stroke::new(1.0, alpha(col, 48)))
                                        .inner_margin(10.0)
                                        .show(ui, |ui| {
                                            ui.set_width((col_w - 20.0).max(76.0));
                                            ui.vertical(|ui| {
                                                ui.horizontal(|ui| {
                                                    let (ir, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                                                    paint_icon(ui.painter(), ic, ir.center(), 15.0, col);
                                                    ui.label(bold_text(lbl, 12.0, col));
                                                });
                                                ui.add_space(4.0);
                                                ui.label(RichText::new(val).size(12.5).color(palette.text));
                                            });
                                        });
                                }
                            });
                            ui.add_space(8.0);
                        }
                    });
                ui.add_space(16.0);

                // 15. Ingredients (descending weight) & Bold Allergen Declaration
                themed_card(ui, palette, |ui| {
                    card_header_row(ui, Icon::Document, "Ingredients & Allergen Declaration", palette);
                    ui.label(bold_text("Ingredients (descending order by weight)", 12.5, palette.text_strong));
                    ui.add_space(4.0);
                    ui.label(RichText::new(&info.ingredients).size(13.0).color(palette.text));
                    ui.add_space(10.0);
                    let alert_col = if info.has_allergen { Color32::from_rgb(220, 38, 38) } else { GREEN };
                    egui::Frame::new()
                        .fill(alpha(alert_col, if palette.is_dark { 36 } else { 20 }))
                        .corner_radius(10.0)
                        .stroke(Stroke::new(1.0, alpha(alert_col, 95)))
                        .inner_margin(10.0)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(bold_text(format!("Allergens: {}", info.allergens), 12.5, alert_col));
                        });
                });
                ui.add_space(16.0);

                // 16. Nutritional Information with 3-Pill Basis Selector (Per 100g | Per Serving | Per Pack)
                egui::Frame::new()
                    .fill(palette.surface_elevated)
                    .corner_radius(16.0)
                    .inner_margin(18.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(bold_text(s.nutritional_info, 18.0, palette.text));
                        ui.add_space(8.0);

                        let basis = state.details_nutrition_basis;
                        let pw = ((ui.available_width() - 12.0) / 3.0).max(76.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
                            for b in NutritionBasis::ALL {
                                let active = basis == b;
                                let (br, bresp) = ui.allocate_exact_size(vec2(pw, 32.0), Sense::click());
                                ui.painter().rect_filled(br, CornerRadius::same(10), if active { palette.accent } else { palette.surface });
                                ui.painter().text(br.center(), Align2::CENTER_CENTER, b.label(), bold_font(11.5), if active { Color32::WHITE } else { palette.text });
                                if bresp.clicked() {
                                    state.haptic(HapticEvent::Selection);
                                    state.details_nutrition_basis = b;
                                    state.aurora.restart(0xBA51_5000);
                                }
                            }
                        });
                        ui.add_space(6.0);
                        let (scale, basis_caption) = match basis {
                            NutritionBasis::Per100g => (1.0f32, "Showing values per 100 g / 100 ml".to_owned()),
                            NutritionBasis::PerServing => (info.serving_size_g / 100.0, format!("Showing values per serving ({})", info.serving_label)),
                            NutritionBasis::PerPack => (active_var.qty / 100.0, format!("Showing total values per {} pack", active_var.label)),
                        };
                        ui.label(RichText::new(basis_caption).size(11.5).italics().color(palette.text_muted));
                        ui.add_space(10.0);

                        let nut = info.nutrition.scaled(scale);
                        let bars = [
                            ("Calories", nut.calories as f32, (250.0 * scale).max(20.0), "kcal", Color32::from_rgb(255, 107, 107)),
                            ("Protein", nut.protein, (25.0 * scale).max(5.0), "g", Color32::from_rgb(78, 205, 196)),
                            ("Carbohydrates", nut.carbs, (65.0 * scale).max(10.0), "g", Color32::from_rgb(69, 183, 209)),
                            ("Fat", nut.fat, (35.0 * scale).max(5.0), "g", Color32::from_rgb(150, 206, 180)),
                            ("Fiber", nut.fiber, (15.0 * scale).max(3.0), "g", Color32::from_rgb(255, 193, 7)),
                        ];
                        for (bi, (lbl, val, max_v, unit, col)) in bars.into_iter().enumerate() {
                            ui.horizontal(|ui| {
                                let (lr, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
                                ui.painter().circle_filled(lr.center(), 11.0, alpha(col, 38));
                                ui.painter().text(lr.center(), Align2::CENTER_CENTER, &lbl[..1], bold_font(11.5), col);
                                ui.label(RichText::new(lbl).size(13.5).color(palette.text));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let val_s = if unit == "kcal" {
                                        format!("{val:.0} {unit}")
                                    } else {
                                        format!("{val:.1} {unit}")
                                    };
                                    ui.label(bold_text(val_s, 13.0, col));
                                });
                            });
                            ui.add_space(4.0);
                            let (tr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 10.0), Sense::hover());
                            ui.painter().rect_filled(tr, CornerRadius::same(5), if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 20) } else { Color32::from_rgb(236, 236, 236) });
                            let pct = (val / max_v).clamp(0.03, 1.0);
                            let anim_k = state.aurora.reveal(
                                &acfg,
                                anim_ids::CHART_BASIS_MORPH,
                                0xBA51_5000 ^ (bi as u64),
                                320.0,
                            );
                            ui.painter().rect_filled(Rect::from_min_size(tr.min, vec2(tr.width() * pct * anim_k, 10.0)), CornerRadius::same(5), col);
                            ui.add_space(10.0);
                        }
                    });
                ui.add_space(16.0);

                // 17. Farming Disclosure, Zero-Chemicals Guarantee & Natural Bioactives
                egui::Frame::new()
                    .fill(palette.surface_elevated)
                    .corner_radius(16.0)
                    .inner_margin(18.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(bold_text("Farming & Chemical Composition", 18.0, palette.text));
                        ui.add_space(8.0);
                        ui.label(bold_text("Cultivation & Sourcing", 12.5, GREEN));
                        ui.label(RichText::new(&info.farming_details).size(12.5).color(palette.text));
                        ui.add_space(8.0);
                        egui::Frame::new()
                            .fill(alpha(GREEN, 20))
                            .corner_radius(10.0)
                            .inner_margin(10.0)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(bold_text("Chemicals NOT Used", 11.5, GREEN));
                                ui.label(RichText::new(info.chemicals_not_used).size(12.0).color(palette.text));
                            });
                        ui.add_space(10.0);
                        let chem_colors = [Color32::from_rgb(212, 84, 84), Color32::from_rgb(212, 160, 44), GREEN];
                        for (i, chem) in info.chemicals.iter().enumerate() {
                            let c = chem_colors[i % 3];
                            ui.horizontal(|ui| {
                                let (ir, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
                                ui.painter().circle_filled(ir.center(), 15.0, alpha(c, 36));
                                paint_icon(ui.painter(), Icon::Flask, ir.center(), 15.0, c);
                                ui.vertical(|ui| {
                                    ui.label(bold_text(format!("{} — {}", chem.0, chem.1), 13.0, palette.text));
                                    ui.label(RichText::new(chem.2).size(11.5).italics().color(palette.text_muted));
                                });
                            });
                            ui.add_space(6.0);
                        }
                    });
                ui.add_space(16.0);

                // 18. Manufacturer / Importer, 14-digit FSSAI License, Customer Care & Serial
                themed_card(ui, palette, |ui| {
                    card_header_row(ui, Icon::Barcode, "FSSAI, Maker & Customer Care", palette);
                    ui.label(bold_text("Manufacturer / Producer", 12.0, palette.text_muted));
                    ui.label(RichText::new(&info.manufacturer).size(12.5).color(palette.text));
                    if let Some(ref imp) = info.importer {
                        ui.add_space(6.0);
                        ui.label(bold_text("Importer & Packer (India)", 12.0, palette.text_muted));
                        ui.label(RichText::new(imp).size(12.5).color(palette.text));
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label(bold_text("FSSAI Lic. No.:", 12.5, palette.accent));
                        ui.label(bold_text(&info.fssai_license, 13.5, palette.text_strong));
                    });
                    ui.add_space(4.0);
                    ui.label(RichText::new(format!("Care Email: {}  •  {}", info.care_email, info.care_phone)).size(11.5).color(palette.text_muted));
                    ui.add_space(10.0);
                    let resp = egui::Frame::new()
                        .fill(palette.surface_subtle)
                        .corner_radius(10.0)
                        .stroke(Stroke::new(1.0, palette.border))
                        .inner_margin(10.0)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(bold_text(format!("Batch Serial: {}", info.serial), 12.5, palette.text));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let (cr, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                                    paint_icon(ui.painter(), Icon::Copy, cr.center(), 16.0, palette.accent);
                                });
                            });
                        })
                        .response
                        .interact(Sense::click());
                    if resp.clicked() {
                        state.haptic(HapticEvent::Success);
                        ui.ctx().copy_text(format!("FSSAI: {} | Serial: {}", info.fssai_license, info.serial));
                        state.show_toast("Copied!", "FSSAI license & serial copied to clipboard", false);
                    }
                });
                ui.add_space(16.0);

                // 19. Unique Certifications
                egui::Frame::new()
                    .fill(palette.surface_elevated)
                    .corner_radius(16.0)
                    .inner_margin(18.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(bold_text(s.certifications, 18.0, palette.text));
                        ui.add_space(10.0);
                        let cert_colors = [Color32::from_rgb(212, 84, 84), GREEN, BLUE];
                        for (ci, cert) in info.certifications.iter().enumerate() {
                            let c = cert_colors[ci % 3];
                            egui::Frame::new()
                                .fill(palette.surface)
                                .corner_radius(12.0)
                                .stroke(Stroke::new(1.0, alpha(c, 70)))
                                .inner_margin(12.0)
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        let (ir, _) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::hover());
                                        ui.painter().circle_filled(ir.center(), 19.0, alpha(c, 42));
                                        paint_icon(ui.painter(), Icon::Shield, ir.center(), 20.0, c);
                                        ui.vertical(|ui| {
                                            ui.label(bold_text(&cert.0, 13.0, palette.text_strong));
                                            ui.label(RichText::new(format!("{} • Valid until {}", cert.1, cert.2)).size(11.5).color(palette.text_muted));
                                        });
                                    });
                                });
                            ui.add_space(8.0);
                        }
                    });
                ui.add_space(16.0);

                // 20. Recipes This Can Be Used In
                themed_card(ui, palette, |ui| {
                    card_header_row(ui, Icon::Star, "Recipes This Can Be Used In", palette);
                    for (ri, rec) in info.recipes.iter().enumerate() {
                        egui::Frame::new()
                            .fill(palette.surface_subtle)
                            .corner_radius(12.0)
                            .inner_margin(12.0)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(bold_text(rec.title, 13.5, palette.text_strong));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui.label(bold_text(format!("{} • {}", rec.time, rec.level), 11.0, palette.accent));
                                    });
                                });
                                ui.add_space(3.0);
                                ui.label(RichText::new(rec.summary).size(12.0).color(palette.text_muted));
                            });
                        if ri + 1 < 3 {
                            ui.add_space(8.0);
                        }
                    }
                });
                ui.add_space(16.0);

                // 21. Frequently Bought Together (3 real complementary products!)
                let comp = complementary_products(product);
                let bundle_total: u32 = comp.iter().map(|p| p.discounted_price()).sum();
                themed_card(ui, palette, |ui| {
                    card_header_row(ui, Icon::Cart, "Frequently Bought Together", palette);
                    for cp in comp {
                        egui::Frame::new()
                            .fill(palette.surface_subtle)
                            .corner_radius(12.0)
                            .inner_margin(10.0)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    let (tr, tresp) = ui.allocate_exact_size(vec2(52.0, 52.0), Sense::click());
                                    paint_cached_image(ui, loader, &query_url(cp.image_query, palette.is_dark), tr, 10.0, 255, 160, palette.surface);
                                    if tresp.clicked() {
                                        state.haptic(HapticEvent::Light);
                                        state.open_overlay(Overlay::ProductDetails(cp.id));
                                    }
                                    ui.vertical(|ui| {
                                        let name_r = ui.add(egui::Label::new(bold_text(crate::lang_packs::prod_name(lang, cp), 13.0, palette.text_strong)).sense(Sense::click()));
                                        if name_r.clicked() {
                                            state.haptic(HapticEvent::Light);
                                            state.open_overlay(Overlay::ProductDetails(cp.id));
                                        }
                                        ui.label(RichText::new(format!("{} • {}", cp.volume, format_inr(cp.discounted_price()))).size(11.5).color(palette.accent));
                                    });
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui
                                            .add(
                                                egui::Button::new(bold_text("+ Add", 11.5, Color32::WHITE))
                                                    .fill(palette.accent)
                                                    .corner_radius(10.0)
                                                    .min_size(vec2(56.0, 30.0)),
                                            )
                                            .clicked()
                                        {
                                            state.haptic(HapticEvent::Medium);
                                            state.add_or_increment_cart(cp);
                                        }
                                    });
                                });
                            });
                        ui.add_space(8.0);
                    }
                    let (br, bresp) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::click());
                    ui.painter().rect_filled(br, CornerRadius::same(12), GREEN);
                    ui.painter().text(
                        br.center(),
                        Align2::CENTER_CENTER,
                        format!("Add All 3 Pairings • {}", format_inr(bundle_total)),
                        bold_font(13.5),
                        Color32::WHITE,
                    );
                    if bresp.clicked() {
                        state.haptic(HapticEvent::Success);
                        for cp in comp {
                            state.add_or_increment_cart(cp);
                        }
                        state.show_toast("Bundle Added", format!("Added 3 complementary items ({})", format_inr(bundle_total)), false);
                    }
                });

                ui.add_space(if state.data.sticky_product_bar { 96.0 } else { 36.0 } + bot_in);
            });
    });

    // Save current scroll offset for pinned top app bar & sticky bottom bar
    let scroll_y = scroll_out.state.clamped_offset().y;
    state.details_scroll_y = scroll_y;

    // PINNED TOP BAR rendered OVER scrolled content so text NEVER runs behind status bar icons!
    let bar_t = ((scroll_y - 140.0) / 90.0).clamp(0.0, 1.0);
    let top_bar_rect = Rect::from_min_size(full.min, vec2(width, top_in + 56.0));
    if bar_t > 0.01 {
        let bg = alpha(palette.surface, (bar_t * 250.0) as u8);
        ui.painter().rect_filled(top_bar_rect, CornerRadius::ZERO, bg);
        ui.painter().line_segment(
            [top_bar_rect.left_bottom(), top_bar_rect.right_bottom()],
            Stroke::new(1.0, alpha(palette.border, (bar_t * 255.0) as u8)),
        );
        let title_clip = Rect::from_min_max(pos2(top_bar_rect.left() + 64.0, top_bar_rect.top() + top_in), pos2(top_bar_rect.right() - 88.0, top_bar_rect.bottom()));
        ui.painter().with_clip_rect(title_clip).text(
            pos2(title_clip.center().x, top_bar_rect.top() + top_in + 28.0),
            Align2::CENTER_CENTER,
            crate::lang_packs::prod_name(lang, product),
            bold_font(16.0),
            alpha(palette.text_strong, (bar_t * 255.0) as u8),
        );
    }

    let back_r = Rect::from_center_size(pos2(full.left() + 32.0, full.top() + top_in + 28.0), vec2(42.0, 42.0));
    let back_resp = ui.interact(back_r, ui.scope_id().with("pd_back_pin"), Sense::click());
    let back_bg = if bar_t > 0.6 {
        alpha(palette.surface_subtle, 235)
    } else {
        Color32::from_rgba_unmultiplied(0, 0, 0, 138)
    };
    let back_fg = if bar_t > 0.6 { palette.text_strong } else { Color32::WHITE };
    ui.painter().circle_filled(back_r.center(), 19.0, back_bg);
    paint_icon(ui.painter(), Icon::Back, back_r.center(), 21.0, back_fg);
    if back_resp.clicked() {
        state.haptic(HapticEvent::Light);
        state.close_overlay();
        return;
    }

    // Select-for-AI pill button so users can attach this product directly to the AI Agent chat
    let sel_active = state.is_ai_selected(product.id);
    let sel_lbl = if sel_active { "Selected" } else { "+ Select" };
    let sel_r = Rect::from_min_size(pos2(back_r.right() + 8.0, full.top() + top_in + 15.0), vec2(if sel_active { 84.0 } else { 70.0 }, 26.0));
    if bar_t < 0.72 {
        ui.painter().rect_filled(sel_r, CornerRadius::same(13), if sel_active { Color32::from_rgb(139, 92, 246) } else { Color32::from_rgba_unmultiplied(0, 0, 0, 148) });
        ui.painter().text(sel_r.center(), Align2::CENTER_CENTER, sel_lbl, bold_font(11.0), Color32::WHITE);
        if ui.interact(sel_r, ui.scope_id().with("pd_ai_sel"), Sense::click()).clicked() {
            state.haptic(HapticEvent::Selection);
            state.toggle_ai_select(product.id);
        }
    }

    let cur_idx = state.details_image_index % gallery_urls.len();
    let shot_label = format!("{}/4 • {}", cur_idx + 1, SHOT_LABELS[cur_idx]);
    let badge_g = ui.painter().layout_no_wrap(shot_label, bold_font(11.5), ORANGE_PRICE);
    let badge_w = (badge_g.size().x + 18.0).max(56.0);
    let badge_r = Rect::from_min_size(pos2(full.right() - badge_w - 14.0, full.top() + top_in + 15.0), vec2(badge_w, 26.0));
    if bar_t < 0.7 {
        let ba = ((1.0 - bar_t / 0.7) * 238.0) as u8;
        ui.painter().rect_filled(badge_r, CornerRadius::same(13), Color32::from_rgba_unmultiplied(255, 255, 255, ba));
        ui.painter().galley(pos2(badge_r.center().x - badge_g.size().x * 0.5, badge_r.center().y - badge_g.size().y * 0.5), badge_g, alpha(ORANGE_PRICE, ba));
    } else {
        ui.painter().text(
            pos2(full.right() - 18.0, full.top() + top_in + 28.0),
            Align2::RIGHT_CENTER,
            format_inr(effective_unit_price),
            bold_font(13.5),
            ORANGE_PRICE,
        );
    }

    // STICKY BOTTOM BAR (ON by default in v3.3, toggleable in Theme Options!)
    if state.data.sticky_product_bar && scroll_y > 600.0 {
        let slide_t = state.aurora.glide(&acfg, anim_ids::STICKY_BAR_SLIDE, 0x571C_0001, 1.0, 220.0);
        let bar_h = 68.0 + bot_in;
        let y_off = (1.0 - slide_t) * bar_h;
        let bar_r = Rect::from_min_max(pos2(full.left(), full.bottom() - bar_h + y_off), full.max + vec2(0.0, y_off));
        ui.painter().rect_filled(bar_r, CornerRadius::ZERO, alpha(palette.surface, 250));
        ui.painter().line_segment([bar_r.left_top(), bar_r.right_top()], Stroke::new(1.0, palette.border));
        let price_x = bar_r.left() + 18.0;
        let row_cy = bar_r.top() + 34.0;
        ui.painter().text(pos2(price_x, row_cy - 10.0), Align2::LEFT_CENTER, format!("{} • {}", active_var.label, if state.details_qty > 1 { format!("{}×", state.details_qty) } else { "MRP".to_owned() }), FontId::proportional(11.0), palette.text_muted);
        ui.painter().text(pos2(price_x, row_cy + 9.0), Align2::LEFT_CENTER, format_inr(line_total), bold_font(18.0), ORANGE_PRICE);

        let cta_r = Rect::from_min_size(pos2(bar_r.right() - 186.0, bar_r.top() + 12.0), vec2(170.0, 44.0));
        let cta_resp = ui.interact(cta_r, ui.scope_id().with("pd_sticky_add"), Sense::click());
        let cta_col = if state.details_subscribe { VIOLET } else { palette.accent };
        ui.painter().rect_filled(cta_r, CornerRadius::same(14), cta_col);
        if state.aurora.is_active(&acfg, anim_ids::SHIMMER_STICKY_BAR) {
            if let Some(ph) = state.aurora.shimmer_phase(&acfg, anim_ids::SHIMMER_STICKY_BAR, 3.0) {
                paint_shimmer_sweep(ui.painter(), cta_r, 14.0, ph, 0.72 * acfg.intensity.motion_scale());
            }
        }
        ui.painter().text(cta_r.center(), Align2::CENTER_CENTER, if state.details_subscribe { "Subscribe" } else { s.add_to_cart }, bold_font(14.0), Color32::WHITE);
        if cta_resp.clicked() {
            state.haptic(HapticEvent::Medium);
            state.add_variant_to_cart(product, &active_var.label, effective_unit_price, state.details_qty, sub_label);
        }
    } else {
        state.aurora.glide(&acfg, anim_ids::STICKY_BAR_SLIDE, 0x571C_0001, 0.0, 120.0);
    }
}

fn themed_card(ui: &mut Ui, palette: &Palette, body: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 13) } else { Color32::WHITE })
        .corner_radius(20.0)
        .stroke(Stroke::new(1.0, palette.border))
        .inner_margin(16.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            body(ui);
        });
}

fn card_header_row(ui: &mut Ui, ic: Icon, title: &str, palette: &Palette) {
    ui.horizontal(|ui| {
        let (ir, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
        paint_icon(ui.painter(), ic, ir.center(), 20.0, palette.accent);
        ui.label(bold_text(title, 16.5, palette.text_strong));
    });
    ui.add_space(10.0);
}
