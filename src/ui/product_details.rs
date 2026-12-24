use egui::{Align2, Color32, CornerRadius, FontId, Rect, RichText, ScrollArea, Sense, Stroke, Ui, pos2, vec2};

use crate::data::constants::MONTHS;
use crate::data::find_product;
use crate::formatters::iso_date_plus_days;
use crate::i18n::tr;
use crate::image_loader::{ImageLoader, query_url};
use crate::nutrition::product_details_data;
use crate::state::AppState;
use crate::theme::{Palette, alpha};
use crate::ui::icons::{Icon, paint_icon};
use crate::ui::widgets::{card_frame, paint_cached_image, paint_vertical_gradient, pill_button};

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
    let expiry = iso_date_plus_days(product.category.expiry_days());

    let queries = if product.id == "1n" {
        [
            product.image_query.to_owned(),
            "artisan+bread+sliced+crumb".to_owned(),
            "sourdough+bread+texture+close".to_owned(),
            "fresh+baked+bread+steam".to_owned(),
        ]
    } else {
        [
            product.image_query.to_owned(),
            format!("{}+detail+1", product.image_query),
            format!("{}+detail+2", product.image_query),
            format!("{}+detail+3", product.image_query),
        ]
    };

    let full = ui.available_rect_before_wrap();
    ui.painter().rect_filled(full, CornerRadius::ZERO, palette.bg);

    ScrollArea::vertical().id_salt(("pdp_scroll", product.id)).show(ui, |ui| {
        let w = ui.available_width();
        let hero_h = 340.0;
        let (hero_rect, hero_resp) = ui.allocate_exact_size(vec2(w, hero_h), Sense::click());
        let active_idx = state.details_image_index % 4;
        let url = query_url(&queries[active_idx], false);
        paint_cached_image(ui, loader, &url, hero_rect, 0.0, 255, 720, Color32::from_rgb(30, 30, 30));
        paint_vertical_gradient(
            ui.painter(),
            Rect::from_min_max(pos2(hero_rect.left(), hero_rect.bottom() - 90.0), hero_rect.max),
            Color32::TRANSPARENT,
            Color32::from_rgba_unmultiplied(0, 0, 0, 120),
        );

        // Prefetch other gallery slides silently
        for q in &queries {
            loader.prefetch(&query_url(q, false), 512);
        }

        // Back button & counter badge
        let back_rect = Rect::from_center_size(pos2(hero_rect.left() + 30.0, hero_rect.top() + 30.0), vec2(40.0, 40.0));
        let back_resp = ui.interact(back_rect, ui.scope_id().with("pdp_back"), Sense::click());
        ui.painter().circle_filled(back_rect.center(), 20.0, Color32::from_rgba_unmultiplied(0, 0, 0, 125));
        paint_icon(ui.painter(), Icon::Back, back_rect.center(), 22.0, Color32::WHITE);
        if back_resp.clicked() {
            state.close_overlay();
            return;
        }

        let badge = Rect::from_min_size(pos2(hero_rect.right() - 56.0, hero_rect.top() + 14.0), vec2(42.0, 28.0));
        ui.painter().rect_filled(badge, CornerRadius::same(10), Color32::from_rgba_unmultiplied(255, 255, 255, 232));
        ui.painter().text(
            badge.center(),
            Align2::CENTER_CENTER,
            format!("{}/4", active_idx + 1),
            FontId::proportional(12.5),
            palette.accent,
        );

        // Gallery dots + tap hero to advance
        for i in 0..4 {
            let cx = hero_rect.center().x + ((i as f32) - 1.5) * 18.0;
            let active = active_idx == i;
            let dw = if active { 20.0 } else { 8.0 };
            let dr = Rect::from_center_size(pos2(cx, hero_rect.bottom() - 22.0), vec2(dw, 8.0));
            ui.painter().rect_filled(
                dr,
                CornerRadius::same(4),
                if active { palette.accent } else { Color32::from_rgba_unmultiplied(255, 255, 255, 175) },
            );
            if ui.interact(dr.expand(6.0), ui.scope_id().with(("pdp_dot", i)), Sense::click()).clicked() {
                state.details_image_index = i;
            }
        }
        if hero_resp.clicked() {
            state.details_image_index = (active_idx + 1) % 4;
        }

        // Body sheet
        egui::Frame::new().fill(palette.surface).inner_margin(18.0).show(ui, |ui| {
            ui.label(RichText::new(product.name).size(26.0).strong().color(palette.text_strong));
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("₹{}", product.discounted_price())).size(23.0).strong().color(palette.accent));
                if product.discount_percent() > 0 {
                    ui.label(
                        RichText::new(format!("₹{}", product.price))
                            .size(16.0)
                            .strikethrough()
                            .color(palette.text_muted),
                    );
                    ui.label(
                        RichText::new(format!("{}% off", product.discount_percent()))
                            .size(13.0)
                            .strong()
                            .color(Color32::from_rgb(76, 175, 80)),
                    );
                }
            });
            ui.add_space(12.0);

            // Freshness guarantee
            egui::Frame::new()
                .fill(Color32::from_rgb(232, 245, 233))
                .corner_radius(12.0)
                .inner_margin(12.0)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::hover());
                        ui.painter().circle_filled(ir.center(), 19.0, Color32::from_rgb(200, 230, 201));
                        paint_icon(ui.painter(), Icon::Leaf, ir.center(), 20.0, Color32::from_rgb(76, 175, 80));
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Freshness Guarantee").size(15.0).strong().color(Color32::from_rgb(46, 125, 50)));
                            ui.label(
                                RichText::new(format!("{} days until expiry ({expiry})", product.category.expiry_days()))
                                    .size(12.5)
                                    .color(Color32::from_rgb(56, 142, 60)),
                            );
                        });
                    });
                });
            ui.add_space(14.0);

            // Action row (fixed discount bug: uses discounted_price() via add_or_increment_cart!)
            let in_cart = state.is_in_cart(product.id);
            let wish = state.is_wishlisted(product.id);
            ui.horizontal(|ui| {
                let main_w = (ui.available_width() - 114.0).max(120.0);
                if pill_button(
                    ui,
                    main_w,
                    48.0,
                    if in_cart { Color32::from_rgb(76, 175, 80) } else { palette.accent },
                    Color32::WHITE,
                    None,
                    Some(if in_cart { Icon::Check } else { Icon::Cart }),
                    if in_cart { s.added } else { s.add_to_cart },
                    14.0,
                )
                .clicked()
                {
                    state.add_or_increment_cart(product);
                    state.close_overlay();
                }

                let (sr, sresp) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::click());
                ui.painter().rect_filled(sr, CornerRadius::same(14), palette.surface_subtle);
                ui.painter().rect_stroke(sr, CornerRadius::same(14), Stroke::new(1.2, palette.accent), egui::StrokeKind::Inside);
                paint_icon(ui.painter(), Icon::Share, sr.center(), 20.0, palette.accent);
                if sresp.clicked() {
                    let msg = format!("{} ({}) — ₹{}", product.name, product.volume, product.discounted_price());
                    ui.ctx().copy_text(msg.clone());
                    state.show_toast("Copied Share Link", msg, false);
                }

                let (wr, wresp) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::click());
                ui.painter().rect_filled(wr, CornerRadius::same(14), palette.surface_subtle);
                ui.painter().rect_stroke(wr, CornerRadius::same(14), Stroke::new(1.2, palette.accent), egui::StrokeKind::Inside);
                paint_icon(ui.painter(), if wish { Icon::Heart } else { Icon::HeartOutline }, wr.center(), 21.0, palette.accent);
                if wresp.clicked() {
                    state.toggle_wishlist(product);
                }
            });
            ui.add_space(14.0);

            // Description
            egui::Frame::new()
                .fill(palette.soft_bg)
                .corner_radius(14.0)
                .inner_margin(14.0)
                .show(ui, |ui| {
                    ui.label(RichText::new(product.description).size(14.5).color(palette.text));
                });
            ui.add_space(14.0);

            // Quality Metrics
            egui::Frame::new()
                .fill(Color32::from_rgba_unmultiplied(33, 150, 243, 16))
                .corner_radius(18.0)
                .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(33, 150, 243, 40)))
                .inner_margin(14.0)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Quality Metrics").size(18.0).strong().color(Color32::from_rgb(33, 150, 243)));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let (ir, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
                            paint_icon(ui.painter(), Icon::Shield, ir.center(), 20.0, Color32::from_rgb(33, 150, 243));
                        });
                    });
                    ui.add_space(10.0);
                    ui.columns(3, |cols| {
                        let items = [
                            (Icon::Leaf, Color32::from_rgb(76, 175, 80), "98%", "Freshness", "Harvested <24h"),
                            (Icon::Star, Color32::from_rgb(255, 152, 0), "95%", "Quality", "Premium grade"),
                            (Icon::Water, Color32::from_rgb(139, 92, 246), "99%", "Purity", "Zero contaminants"),
                        ];
                        for (i, (ic, c, val, lbl, sub)) in items.into_iter().enumerate() {
                            cols[i].vertical_centered(|ui| {
                                egui::Frame::new().fill(alpha(c, 22)).corner_radius(14.0).inner_margin(10.0).show(ui, |ui| {
                                    ui.vertical_centered(|ui| {
                                        let (cr, _) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::hover());
                                        ui.painter().circle_filled(cr.center(), 24.0, alpha(c, 42));
                                        paint_icon(ui.painter(), ic, cr.center(), 24.0, c);
                                        ui.label(RichText::new(val).size(15.5).strong().color(c));
                                        ui.label(RichText::new(lbl).size(11.5).color(palette.text_muted));
                                        ui.label(RichText::new(sub).size(9.5).italics().color(c));
                                    });
                                });
                            });
                        }
                    });
                });
            ui.add_space(14.0);

            // Seasonal Availability
            card_frame(palette, state.data.selected_ui, palette.surface, 18).show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (ir, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
                    paint_icon(ui.painter(), Icon::Calendar, ir.center(), 19.0, palette.accent);
                    ui.label(RichText::new("Seasonal Availability").size(17.0).strong().color(palette.text));
                });
                ui.add_space(10.0);
                ScrollArea::horizontal().id_salt("pdp_months").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for (i, m) in MONTHS.iter().enumerate() {
                            let active = (3..=8).contains(&i);
                            let (mr, _) = ui.allocate_exact_size(vec2(48.0, 60.0), Sense::hover());
                            ui.painter().circle_filled(
                                pos2(mr.center().x, mr.top() + 24.0),
                                22.0,
                                if active { palette.accent } else { palette.surface_subtle },
                            );
                            ui.painter().text(
                                pos2(mr.center().x, mr.top() + 24.0),
                                Align2::CENTER_CENTER,
                                *m,
                                FontId::proportional(12.5),
                                if active { Color32::WHITE } else { palette.text_muted },
                            );
                            if active {
                                ui.painter().circle_filled(pos2(mr.center().x, mr.bottom() - 4.0), 3.5, palette.accent);
                            }
                        }
                    });
                });
                ui.label(RichText::new("Best availability from April to September").size(12.0).color(palette.text_muted));
            });
            ui.add_space(14.0);

            // Storage Guide & Serial Number
            card_frame(palette, state.data.selected_ui, palette.surface, 18).show(ui, |ui| {
                ui.label(RichText::new("Storage Guide").size(17.0).strong().color(palette.text));
                ui.add_space(8.0);
                for (ic, lbl, val) in [
                    (Icon::Thermometer, "Storage Temperature", product.storage),
                    (Icon::Clock, "Best Consumed Within", "3 days of purchase"),
                ] {
                    egui::Frame::new().fill(palette.surface_subtle).corner_radius(12.0).inner_margin(12.0).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::hover());
                            ui.painter().circle_filled(ir.center(), 18.0, palette.surface);
                            paint_icon(ui.painter(), ic, ir.center(), 18.0, palette.accent);
                            ui.vertical(|ui| {
                                ui.label(RichText::new(lbl).strong().color(palette.text));
                                ui.label(RichText::new(val).size(12.5).color(palette.text_muted));
                            });
                        });
                    });
                    ui.add_space(6.0);
                }
            });
            ui.add_space(14.0);

            // Specifications grid
            egui::Frame::new()
                .fill(if palette.is_dark { Color32::from_rgb(42, 42, 42) } else { Color32::from_rgb(239, 235, 233) })
                .corner_radius(16.0)
                .inner_margin(14.0)
                .show(ui, |ui| {
                    ui.label(RichText::new("Product Specifications").size(17.0).strong().color(Color32::from_rgb(93, 64, 55)));
                    ui.add_space(8.0);
                    let specs = [
                        ("Volume", product.volume, Color32::from_rgb(121, 85, 72)),
                        ("Expiry", expiry.as_str(), Color32::from_rgb(255, 87, 34)),
                        ("Origin", product.origin, Color32::from_rgb(33, 150, 243)),
                        ("Storage", product.storage, Color32::from_rgb(76, 175, 80)),
                        ("Category", product.category.label(), Color32::from_rgb(156, 39, 176)),
                        ("SKU", product.id, Color32::from_rgb(96, 125, 139)),
                    ];
                    let cw = ((ui.available_width() - 10.0) * 0.5).max(110.0);
                    for pair in specs.chunks(2) {
                        ui.horizontal(|ui| {
                            for (i, (k, v, c)) in pair.iter().enumerate() {
                                egui::Frame::new()
                                    .fill(palette.surface)
                                    .corner_radius(12.0)
                                    .stroke(Stroke::new(1.0, alpha(*c, 45)))
                                    .inner_margin(10.0)
                                    .show(ui, |ui| {
                                        ui.set_width((cw - 20.0).max(80.0));
                                        ui.label(RichText::new(*k).size(12.0).strong().color(*c));
                                        ui.label(RichText::new(*v).size(13.0).color(palette.text));
                                    });
                                if i == 0 {
                                    ui.add_space(10.0);
                                }
                            }
                        });
                        ui.add_space(8.0);
                    }
                });
            ui.add_space(14.0);

            // Serial Number (click to copy)
            card_frame(palette, state.data.selected_ui, palette.surface, 18).show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (ir, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
                    ui.painter().circle_filled(ir.center(), 17.0, palette.accent_tint20);
                    paint_icon(ui.painter(), Icon::Barcode, ir.center(), 18.0, palette.accent);
                    ui.label(RichText::new("Serial Number").size(17.0).strong().color(palette.text));
                });
                ui.add_space(8.0);
                let (sr, sresp) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::click());
                ui.painter().rect_filled(sr, CornerRadius::same(12), palette.surface_subtle);
                ui.painter().rect_stroke(sr, CornerRadius::same(12), Stroke::new(1.0, palette.border), egui::StrokeKind::Inside);
                ui.painter().text(pos2(sr.left() + 14.0, sr.center().y), Align2::LEFT_CENTER, &info.serial, FontId::proportional(14.5), palette.text);
                paint_icon(ui.painter(), Icon::Copy, pos2(sr.right() - 22.0, sr.center().y), 18.0, palette.accent);
                if sresp.clicked() {
                    ui.ctx().copy_text(info.serial.clone());
                    state.show_toast("Copied!", "Serial number copied to clipboard", false);
                }
            });
            ui.add_space(14.0);

            // Nutritional Information bars
            egui::Frame::new().fill(palette.surface_elevated).corner_radius(16.0).inner_margin(16.0).show(ui, |ui| {
                ui.label(RichText::new("Nutritional Information").size(17.0).strong().color(palette.text));
                ui.add_space(10.0);
                let bars = [
                    ("Calories", info.nutrition.calories as f32, 200.0, "kcal", Color32::from_rgb(255, 107, 107)),
                    ("Protein", info.nutrition.protein, 10.0, "g", Color32::from_rgb(78, 205, 196)),
                    ("Carbohydrates", info.nutrition.carbs, 50.0, "g", Color32::from_rgb(69, 183, 209)),
                    ("Fat", info.nutrition.fat, 10.0, "g", Color32::from_rgb(150, 206, 180)),
                    ("Fiber", info.nutrition.fiber, 10.0, "g", Color32::from_rgb(255, 215, 64)),
                ];
                for (lbl, val, max_v, unit, color) in bars {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(lbl).color(palette.text));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(format!("{val} {unit}")).strong().color(palette.text));
                        });
                    });
                    let (tr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 10.0), Sense::hover());
                    ui.painter().rect_filled(tr, CornerRadius::same(5), if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 25) } else { Color32::from_gray(230) });
                    let pct = (val / max_v).clamp(0.0, 1.0);
                    ui.painter().rect_filled(Rect::from_min_size(tr.min, vec2(tr.width() * pct, 10.0)), CornerRadius::same(5), color);
                    ui.add_space(10.0);
                }
            });
            ui.add_space(14.0);

            // Chemical Composition
            egui::Frame::new().fill(palette.surface_elevated).corner_radius(16.0).inner_margin(16.0).show(ui, |ui| {
                ui.label(RichText::new("Chemical Composition").size(17.0).strong().color(palette.text));
                ui.add_space(10.0);
                let chem_colors = [Color32::from_rgb(229, 57, 53), Color32::from_rgb(251, 140, 0), Color32::from_rgb(67, 160, 71)];
                for (idx, (name, qty, purpose)) in info.chemicals.iter().enumerate() {
                    let c = chem_colors[idx % 3];
                    egui::Frame::new().fill(palette.surface).corner_radius(12.0).inner_margin(12.0).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::hover());
                            ui.painter().circle_filled(ir.center(), 18.0, alpha(c, 35));
                            paint_icon(ui.painter(), Icon::Flask, ir.center(), 18.0, c);
                            ui.vertical(|ui| {
                                ui.label(RichText::new(*name).strong().color(palette.text));
                                ui.label(RichText::new(*qty).size(12.0).color(palette.text_muted));
                            });
                        });
                        ui.add_space(6.0);
                        let (tr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
                        ui.painter().rect_filled(tr, CornerRadius::same(3), Color32::from_gray(235));
                        ui.painter().rect_filled(Rect::from_min_size(tr.min, vec2(tr.width() * ((idx as f32 + 1.0) * 0.25), 6.0)), CornerRadius::same(3), c);
                        ui.label(RichText::new(*purpose).size(12.0).italics().color(palette.text_muted));
                    });
                    ui.add_space(8.0);
                }
            });
            ui.add_space(14.0);

            // Certifications
            egui::Frame::new().fill(palette.surface_elevated).corner_radius(16.0).inner_margin(16.0).show(ui, |ui| {
                ui.label(RichText::new("Certifications").size(17.0).strong().color(palette.text));
                ui.add_space(10.0);
                let cert_colors = [Color32::from_rgb(76, 175, 80), Color32::from_rgb(33, 150, 243), Color32::from_rgb(156, 39, 176)];
                for (idx, (name, auth, valid)) in info.certifications.iter().enumerate() {
                    let c = cert_colors[idx % 3];
                    egui::Frame::new().fill(palette.surface).corner_radius(14.0).stroke(Stroke::new(1.0, palette.border)).inner_margin(12.0).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
                            ui.painter().circle_filled(ir.center(), 22.0, alpha(c, 36));
                            ui.painter().circle_stroke(ir.center(), 22.0, Stroke::new(1.8, c));
                            paint_icon(ui.painter(), Icon::Shield, ir.center(), 22.0, c);
                            ui.vertical(|ui| {
                                ui.label(RichText::new(*name).strong().color(palette.text));
                                ui.label(RichText::new(*auth).size(12.0).color(palette.text_muted));
                                ui.label(RichText::new(format!("Valid: {valid}")).size(11.5).color(c));
                            });
                        });
                    });
                    ui.add_space(8.0);
                }
            });
            ui.add_space(32.0);
        });
    });
}
