use egui::{Align2, Color32, CornerRadius, FontId, Rect, RichText, ScrollArea, Sense, Stroke, Ui, pos2, vec2};

use crate::data::PaymentMethod;
use crate::data::constants::{CRYPTO_OPTIONS, DELIVERY_FEE};
use crate::formatters::{format_inr, short_date_plus_days};
use crate::i18n::tr;
use crate::image_loader::{ImageLoader, query_url};
use crate::platform::HapticEvent;
use crate::state::{AppState, Overlay};
use crate::theme::{Palette, alpha};
use crate::ui::icons::{Icon, paint_icon};
use crate::ui::widgets::{
    bold_font, bold_text, paint_cached_image, paint_vertical_gradient_3, render_card_form,
    safe_bottom, safe_top, screen_header,
};

const GREEN: Color32 = Color32::from_rgb(76, 175, 80);
const BLUE: Color32 = Color32::from_rgb(33, 150, 243);
const ORANGE: Color32 = Color32::from_rgb(255, 152, 0);

/// Exact JS CartModal: 90%-height draggable bottom sheet over dimmed backdrop!
pub fn render_cart(ui: &mut Ui, state: &mut AppState, loader: &mut ImageLoader, palette: &Palette) {
    let s = tr(state.data.selected_language);
    let full = ui.available_rect_before_wrap();
    let bot_in = safe_bottom(ui);
    let top_in = safe_top(ui);
    let backdrop_resp = ui.interact(full, ui.scope_id().with("cart_bg"), Sense::click());

    let sheet_h = (full.height() * 0.90).min(full.height() - top_in - 16.0);
    let base_top = full.bottom() - sheet_h;
    let drag_band = Rect::from_min_size(pos2(full.left(), base_top + state.sheet_drag_y), vec2(full.width(), 56.0));
    let d_resp = ui.interact(drag_band, ui.scope_id().with("cart_drag"), Sense::drag());
    if d_resp.dragged() {
        state.sheet_drag_y = (state.sheet_drag_y + d_resp.drag_delta().y).max(0.0);
    }
    if d_resp.drag_stopped() {
        if state.sheet_drag_y > 100.0 {
            state.haptic(HapticEvent::Light);
            state.sheet_drag_y = 0.0;
            state.close_overlay();
            return;
        }
        state.sheet_drag_y = 0.0;
    }

    let drag_y = state.sheet_drag_y;
    let fade_a = (128.0 * (1.0 - (drag_y / sheet_h).clamp(0.0, 0.85))) as u8;
    ui.painter().rect_filled(full, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(0, 0, 0, fade_a));

    let sheet_rect = Rect::from_min_max(pos2(full.left(), base_top + drag_y), pos2(full.right(), full.bottom() + drag_y));
    ui.painter().rect_filled(
        sheet_rect,
        CornerRadius { nw: 30, ne: 30, sw: 0, se: 0 },
        palette.surface,
    );
    if backdrop_resp.clicked() && ui.input(|i| i.pointer.interact_pos().is_some_and(|p| p.y < sheet_rect.top())) {
        state.haptic(HapticEvent::Light);
        state.sheet_drag_y = 0.0;
        state.close_overlay();
        return;
    }

    let inner = Rect::from_min_max(
        pos2(sheet_rect.left() + 20.0, sheet_rect.top() + 14.0),
        pos2(sheet_rect.right() - 20.0, sheet_rect.bottom() - bot_in - 16.0),
    );
    let header_h = 74.0;
    let footer_h = 112.0;
    let header_rect = Rect::from_min_size(inner.min, vec2(inner.width(), header_h));
    let list_rect = Rect::from_min_max(pos2(inner.left(), header_rect.bottom()), pos2(inner.right(), inner.bottom() - footer_h));
    let footer_rect = Rect::from_min_max(pos2(inner.left(), inner.bottom() - footer_h), inner.max);

    ui.scope_builder(egui::UiBuilder::new().max_rect(header_rect), |ui| {
        let (hr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 10.0), Sense::hover());
        ui.painter().rect_filled(
            Rect::from_center_size(hr.center(), vec2(40.0, 4.0)),
            CornerRadius::same(2),
            if palette.is_dark { Color32::from_rgb(72, 72, 72) } else { Color32::from_rgb(212, 212, 212) },
        );
        // Header: title + subtitle + 44x44 close circle
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(bold_text(s.shopping_cart, 24.0, palette.text_strong));
                let n = state.cart_total_qty();
                ui.label(RichText::new(format!("{n} {}", if n == 1 { "item" } else { "items" })).size(14.0).color(palette.text_subtle));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (cr, resp) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::click());
                ui.painter().circle_filled(
                    cr.center(),
                    20.0,
                    if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 26) } else { Color32::from_rgb(245, 245, 245) },
                );
                paint_icon(ui.painter(), Icon::Close, cr.center(), 22.0, palette.text);
                if resp.clicked() {
                    state.haptic(HapticEvent::Light);
                    state.sheet_drag_y = 0.0;
                    state.close_overlay();
                }
            });
        });
        ui.painter().line_segment(
            [pos2(header_rect.left(), header_rect.bottom() - 4.0), pos2(header_rect.right(), header_rect.bottom() - 4.0)],
            Stroke::new(1.0, palette.border),
        );
    });

    ui.scope_builder(egui::UiBuilder::new().max_rect(list_rect), |ui| {
        if state.data.cart.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space((list_rect.height() * 0.34).max(40.0));
                let (ir, _) = ui.allocate_exact_size(vec2(64.0, 64.0), Sense::hover());
                paint_icon(ui.painter(), Icon::Cart, ir.center(), 60.0, if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 51) } else { Color32::from_rgb(221, 221, 221) });
                ui.add_space(12.0);
                ui.label(bold_text(s.empty_cart, 20.0, palette.text));
                ui.label(RichText::new(crate::lang_packs::tx(state.data.selected_language, "Add items from the store to start shopping")).size(14.0).color(palette.text_subtle));
            });
        } else {
            ScrollArea::vertical().id_salt("cart_items_scroll").show(ui, |ui| {
                let items = state.data.cart.clone();
                let card_w = (list_rect.width() - 28.0).max(180.0);
                for (idx, item) in items.iter().enumerate() {
                    egui::Frame::new()
                        .fill(palette.surface_elevated)
                        .corner_radius(20.0)
                        .inner_margin(12.0)
                        .show(ui, |ui| {
                            ui.set_width(card_w);
                            ui.horizontal(|ui| {
                                let (tr, _) = ui.allocate_exact_size(vec2(64.0, 64.0), Sense::hover());
                                paint_cached_image(ui, loader, &query_url(&item.image_query, palette.is_dark), tr, 14.0, 255, 160, Color32::WHITE);
                                ui.add_space(6.0);
                                ui.allocate_ui(vec2((card_w - 220.0).max(80.0), 64.0), |ui| {
                                    ui.vertical(|ui| {
                                        ui.set_width((card_w - 220.0).max(80.0));
                                        ui.label(bold_text(&item.name, 15.0, palette.text_strong));
                                        ui.label(bold_text(format_inr(item.unit_price), 14.0, palette.accent));
                                        ui.label(RichText::new(&item.volume).size(12.0).color(palette.text_subtle));
                                    });
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let (dr, dresp) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::click());
                                    ui.painter().rect_filled(dr, CornerRadius::same(17), palette.accent);
                                    paint_icon(ui.painter(), Icon::Trash, dr.center(), 17.0, Color32::WHITE);
                                    if dresp.clicked() {
                                        state.haptic(HapticEvent::Medium);
                                        state.remove_cart_index(idx);
                                    }
                                    ui.add_space(6.0);
                                    egui::Frame::new()
                                        .fill(if palette.is_dark { Color32::from_rgb(51, 51, 51) } else { Color32::WHITE })
                                        .corner_radius(22.0)
                                        .stroke(Stroke::new(1.0, if palette.is_dark { Color32::from_rgb(68, 68, 68) } else { palette.border }))
                                        .inner_margin(4.0)
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                let (pr, presp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
                                                ui.painter().circle_filled(pr.center(), 14.0, if palette.is_dark { Color32::from_rgb(34, 34, 34) } else { Color32::from_rgb(245, 245, 245) });
                                                paint_icon(ui.painter(), Icon::Plus, pr.center(), 15.0, palette.text);
                                                if presp.clicked() {
                                                    state.haptic(HapticEvent::Tick);
                                                    state.update_cart_qty(idx, 1);
                                                }
                                                ui.label(bold_text(item.quantity.to_string(), 15.0, palette.text_strong));
                                                let (mr, mresp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
                                                ui.painter().circle_filled(mr.center(), 14.0, if palette.is_dark { Color32::from_rgb(34, 34, 34) } else { Color32::from_rgb(245, 245, 245) });
                                                paint_icon(ui.painter(), Icon::Minus, mr.center(), 15.0, palette.text);
                                                if mresp.clicked() {
                                                    state.haptic(HapticEvent::Tick);
                                                    state.update_cart_qty(idx, -1);
                                                }
                                            });
                                        });
                                });
                            });
                        });
                    ui.add_space(12.0);
                }
            });
        }
    });

    ui.scope_builder(egui::UiBuilder::new().max_rect(footer_rect), |ui| {
        ui.painter().line_segment(
            [pos2(footer_rect.left(), footer_rect.top()), pos2(footer_rect.right(), footer_rect.top())],
            Stroke::new(1.0, palette.border),
        );
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Subtotal").size(16.0).color(palette.text_muted));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(bold_text(format_inr(state.cart_subtotal()), 24.0, palette.accent));
            });
        });
        ui.add_space(12.0);
        let enabled = !state.data.cart.is_empty();
        let (br, bresp) = ui.allocate_exact_size(vec2(footer_rect.width(), 54.0), if enabled { Sense::click() } else { Sense::hover() });
        ui.painter().rect_filled(br, CornerRadius::same(27), alpha(palette.accent, if enabled { 255 } else { 128 }));
        let galley = ui.painter().layout_no_wrap("Proceed to Checkout".to_owned(), bold_font(17.0), Color32::WHITE);
        let tw = 22.0 + 10.0 + galley.size().x;
        let sx = br.center().x - tw * 0.5;
        paint_icon(ui.painter(), Icon::Cart, pos2(sx + 11.0, br.center().y), 22.0, Color32::WHITE);
        ui.painter().galley(pos2(sx + 32.0, br.center().y - galley.size().y * 0.5), galley, Color32::WHITE);
        if enabled && bresp.clicked() {
            state.haptic(HapticEvent::Medium);
            state.sheet_drag_y = 0.0;
            state.open_overlay(Overlay::Checkout);
        }
    });
}

pub fn render_checkout(ui: &mut Ui, state: &mut AppState, loader: &mut ImageLoader, palette: &Palette) {
    let s = tr(state.data.selected_language);
    let full = ui.available_rect_before_wrap();
    let bot_in = safe_bottom(ui);
    ui.painter().rect_filled(full, CornerRadius::ZERO, palette.bg);

    let (back, _) = screen_header(ui, s.checkout, palette.surface, palette.text_strong, Some(palette.border_strong), None);
    if back {
        state.haptic(HapticEvent::Light);
        state.close_overlay();
        return;
    }

    let footer_h = 82.0 + bot_in;
    let scroll_h = (ui.available_height() - footer_h).max(160.0);
    ui.allocate_ui(vec2(ui.available_width(), scroll_h), |ui| {
        ScrollArea::vertical().id_salt("checkout_scroll").show(ui, |ui| {
            egui::Frame::new().inner_margin(20.0).show(ui, |ui| {
                ui.label(bold_text(s.order_summary, 24.0, palette.text));
                ui.add_space(14.0);

                // Items summary panel
                egui::Frame::new()
                    .fill(palette.surface_subtle)
                    .corner_radius(20.0)
                    .inner_margin(14.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let len = state.data.cart.len();
                        for (idx, item) in state.data.cart.iter().enumerate() {
                            ui.horizontal(|ui| {
                                let (tr, _) = ui.allocate_exact_size(vec2(58.0, 58.0), Sense::hover());
                                paint_cached_image(ui, loader, &query_url(&item.image_query, palette.is_dark), tr, 12.0, 255, 160, palette.surface);
                                ui.painter().rect_stroke(tr, CornerRadius::same(12), Stroke::new(1.0, palette.border), egui::StrokeKind::Inside);
                                ui.add_space(6.0);
                                ui.vertical(|ui| {
                                    ui.label(bold_text(crate::lang_packs::prod_name_by_id(state.data.selected_language, &item.product_id, &item.name), 16.0, palette.text));
                                    ui.horizontal(|ui| {
                                        egui::Frame::new()
                                            .fill(if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 26) } else { Color32::from_rgb(238, 238, 238) })
                                            .corner_radius(10.0)
                                            .inner_margin(egui::Margin::symmetric(8, 3))
                                            .show(ui, |ui| {
                                                ui.label(RichText::new(format!("Qty: {}", item.quantity)).size(13.0).color(palette.text_muted));
                                            });
                                        ui.label(bold_text(format_inr(item.line_total()), 16.0, palette.accent));
                                    });
                                });
                            });
                            if idx + 1 < len {
                                ui.add_space(8.0);
                                ui.separator();
                                ui.add_space(8.0);
                            }
                        }
                    });
                ui.add_space(18.0);

                // Exact JS Order Details 2x3 colored metric grid!
                if !state.data.cart.is_empty() {
                    egui::Frame::new()
                        .fill(palette.surface)
                        .corner_radius(20.0)
                        .stroke(Stroke::new(1.0, palette.border))
                        .inner_margin(18.0)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let (ir, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
                                ui.painter().circle_filled(ir.center(), 20.0, palette.accent_tint15);
                                paint_icon(ui.painter(), Icon::Receipt, ir.center(), 22.0, palette.accent);
                                ui.label(bold_text("Order Details", 19.0, palette.text));
                            });
                            ui.add_space(14.0);
                            let first = &state.data.cart[0];
                            let items_lbl = format!("{} {}", state.data.cart.len(), if state.data.cart.len() == 1 { "item" } else { "items" });
                            let tiles = [
                                ("Items", items_lbl.as_str(), Icon::Cart, GREEN),
                                ("Category", first.category.label(), Icon::Pricetag, ORANGE),
                                ("Storage", "Keep items cool", Icon::Thermometer, BLUE),
                                ("Origin", first.origin.as_str(), Icon::Location, Color32::from_rgb(156, 39, 176)),
                                ("Delivery", "Express Delivery", Icon::Bicycle, Color32::from_rgb(0, 188, 212)),
                                ("Estimated Time", "30-45 minutes", Icon::Clock, Color32::from_rgb(255, 87, 34)),
                            ];
                            let col_w = ((ui.available_width() - 10.0) * 0.5).max(100.0);
                            for pair in (0..tiles.len()).step_by(2) {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                                    for off in 0..2 {
                                        if let Some(&(lbl, val, ic, col)) = tiles.get(pair + off) {
                                            egui::Frame::new()
                                                .fill(palette.surface_subtle)
                                                .corner_radius(14.0)
                                                .stroke(Stroke::new(1.0, palette.border))
                                                .inner_margin(12.0)
                                                .show(ui, |ui| {
                                                    ui.set_width((col_w - 24.0).max(76.0));
                                                    ui.vertical(|ui| {
                                                        let (ir, _) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::hover());
                                                        ui.painter().circle_filled(ir.center(), 18.0, alpha(col, 24));
                                                        paint_icon(ui.painter(), ic, ir.center(), 18.0, col);
                                                        ui.add_space(6.0);
                                                        ui.label(RichText::new(lbl).size(12.0).color(palette.text_subtle));
                                                        ui.label(bold_text(val, 14.0, palette.text));
                                                    });
                                                });
                                        }
                                    }
                                });
                                ui.add_space(10.0);
                            }
                        });
                    ui.add_space(18.0);
                }

                // Payment Method
                ui.label(bold_text("Payment Method", 20.0, palette.text));
                ui.add_space(12.0);
                egui::Frame::new()
                    .fill(palette.surface_subtle)
                    .corner_radius(20.0)
                    .inner_margin(14.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        for m in PaymentMethod::ALL {
                            let active = state.data.selected_payment == m;
                            let ic = match m {
                                PaymentMethod::Card => Icon::Card,
                                PaymentMethod::Qwik => Icon::Flash,
                                PaymentMethod::Upi => Icon::Phone,
                                PaymentMethod::Crypto => Icon::Bitcoin,
                                PaymentMethod::Cod => Icon::Cash,
                            };
                            let resp = egui::Frame::new()
                                .fill(if active { palette.accent_tint10 } else if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 13) } else { Color32::WHITE })
                                .corner_radius(16.0)
                                .stroke(Stroke::new(1.0, if active { palette.accent } else { palette.border }))
                                .inner_margin(14.0)
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        let (ir, _) = ui.allocate_exact_size(vec2(42.0, 42.0), Sense::hover());
                                        ui.painter().circle_filled(
                                            ir.center(),
                                            21.0,
                                            if active { palette.accent_tint20 } else if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 26) } else { Color32::from_rgb(245, 245, 245) },
                                        );
                                        paint_icon(ui.painter(), ic, ir.center(), 22.0, if active { palette.accent } else { palette.icon_muted });
                                        ui.vertical(|ui| {
                                            ui.label(bold_text(m.name(), 16.0, if active { palette.accent } else { palette.text }));
                                            ui.label(RichText::new(m.subtitle()).size(13.0).color(palette.text_muted));
                                        });
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if active {
                                                let (cr, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
                                                ui.painter().circle_filled(cr.center(), 12.0, palette.accent);
                                                paint_icon(ui.painter(), Icon::Check, cr.center(), 14.0, Color32::WHITE);
                                            }
                                        });
                                    });
                                })
                                .response
                                .interact(Sense::click());
                            if resp.clicked() {
                                state.haptic(HapticEvent::Selection);
                                state.data.selected_payment = m;
                                state.persist();
                            }
                            ui.add_space(8.0);

                            if active && m == PaymentMethod::Card {
                                render_card_form(ui, &mut state.card_number, &mut state.card_name, &mut state.card_expiry, &mut state.card_cvv, palette.is_dark);
                                ui.add_space(8.0);
                            } else if active && m == PaymentMethod::Crypto {
                                egui::Frame::new()
                                    .fill(palette.surface_elevated)
                                    .corner_radius(10.0)
                                    .inner_margin(10.0)
                                    .show(ui, |ui| {
                                        for c in CRYPTO_OPTIONS {
                                            let picked = state.data.selected_crypto == *c;
                                            let r = egui::Frame::new()
                                                .fill(if picked { if palette.is_dark { alpha(ORANGE, 51) } else { Color32::from_rgb(255, 243, 224) } } else { Color32::TRANSPARENT })
                                                .corner_radius(8.0)
                                                .inner_margin(10.0)
                                                .show(ui, |ui| {
                                                    ui.set_width(ui.available_width());
                                                    ui.horizontal(|ui| {
                                                        let (dr, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
                                                        ui.painter().circle_filled(dr.center(), 4.0, if picked { ORANGE } else { Color32::from_rgb(204, 204, 204) });
                                                        ui.label(if picked { bold_text(*c, 14.0, ORANGE) } else { RichText::new(*c).size(14.0).color(palette.text_muted) });
                                                    });
                                                })
                                                .response
                                                .interact(Sense::click());
                                            if r.clicked() {
                                                state.haptic(HapticEvent::Selection);
                                                state.data.selected_crypto = (*c).to_owned();
                                                state.persist();
                                            }
                                        }
                                    });
                                ui.add_space(8.0);
                            }
                        }
                    });
                ui.add_space(18.0);

                // Delivery Details
                ui.label(bold_text(s.delivery_details, 20.0, palette.text));
                ui.add_space(12.0);
                egui::Frame::new()
                    .fill(palette.surface_subtle)
                    .corner_radius(20.0)
                    .inner_margin(14.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(vec2(42.0, 42.0), Sense::hover());
                            ui.painter().circle_filled(ir.center(), 21.0, if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 26) } else { Color32::from_rgb(238, 238, 238) });
                            paint_icon(ui.painter(), Icon::Location, ir.center(), 22.0, palette.accent);
                            let ar = ui.add(
                                egui::TextEdit::multiline(&mut state.data.delivery_location)
                                    .desired_rows(2)
                                    .hint_text("Enter your delivery address")
                                    .desired_width(ui.available_width()),
                            );
                            crate::ui::widgets::bind_native_input(
                                ui,
                                &ar,
                                &mut state.data.delivery_location,
                                "checkout_addr",
                                "Enter your delivery address",
                                crate::platform::INPUT_MULTILINE,
                                "Done",
                                palette,
                            );
                        });
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(vec2(42.0, 42.0), Sense::hover());
                            ui.painter().circle_filled(ir.center(), 21.0, if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 26) } else { Color32::from_rgb(238, 238, 238) });
                            paint_icon(ui.painter(), Icon::Calendar, ir.center(), 22.0, palette.accent);
                            ScrollArea::horizontal().id_salt("delivery_dates").show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    for off in 1..=8 {
                                        let active = state.checkout_delivery_day_offset == off;
                                        let fill = if active { palette.accent_tint10 } else if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 13) } else { Color32::WHITE };
                                        let resp = ui.add(
                                            egui::Button::new(bold_text(short_date_plus_days(off), 13.5, if active { palette.accent } else { palette.text }))
                                                .fill(fill)
                                                .stroke(Stroke::new(1.0, if active { palette.accent } else { palette.border }))
                                                .corner_radius(14.0)
                                                .min_size(vec2(100.0, 40.0)),
                                        );
                                        if resp.clicked() {
                                            state.haptic(HapticEvent::Selection);
                                            state.checkout_delivery_day_offset = off;
                                        }
                                    }
                                });
                            });
                        });
                    });
                ui.add_space(18.0);

                // Order Total box
                let sub = state.cart_subtotal();
                egui::Frame::new()
                    .fill(palette.surface_elevated)
                    .corner_radius(14.0)
                    .inner_margin(16.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(bold_text(s.order_total, 18.0, palette.text));
                        ui.add_space(8.0);
                        total_row(ui, s.subtotal, &format!("₹{sub}"), palette.text_muted, palette.text, false);
                        total_row(ui, s.delivery_fee, &format!("₹{DELIVERY_FEE}"), palette.text_muted, palette.text, false);
                        ui.add_space(6.0);
                        ui.separator();
                        ui.add_space(6.0);
                        total_row(ui, "Total", &format!("₹{}", sub + DELIVERY_FEE), palette.text, palette.accent, true);
                    });
                ui.add_space(20.0);
            });
        });
    });

    // Sticky footer Place Order button cleared above safe_bottom
    let foot_r = Rect::from_min_max(pos2(full.left(), full.bottom() - footer_h), full.max);
    ui.painter().rect_filled(foot_r, CornerRadius::ZERO, palette.surface);
    ui.painter().line_segment([foot_r.left_top(), foot_r.right_top()], Stroke::new(1.0, palette.border));
    let btn_r = Rect::from_center_size(pos2(foot_r.center().x, foot_r.top() + 41.0), vec2(full.width() - 30.0, 52.0));
    let resp = ui.interact(btn_r, ui.scope_id().with("place_order_btn"), Sense::click());
    ui.painter().rect_filled(btn_r, CornerRadius::same(26), palette.accent);
    ui.painter().text(btn_r.center(), Align2::CENTER_CENTER, s.place_order, bold_font(18.0), Color32::WHITE);
    if resp.clicked() {
        match state.place_order() {
            Ok(id) => {
                state.haptic(HapticEvent::Success);
                state.show_toast("Order Placed", format!("Order #{id} placed successfully!"), false);
                state.overlay = Overlay::None;
                state.overlay_stack.clear();
            }
            Err(msg) => {
                state.haptic(HapticEvent::Error);
                state.show_toast("Checkout Error", msg, true);
            }
        }
    }
}

pub fn render_order_details(
    ui: &mut Ui,
    order_idx: usize,
    state: &mut AppState,
    loader: &mut ImageLoader,
    palette: &Palette,
) {
    let Some(order) = state.data.orders.get(order_idx).cloned() else {
        state.close_overlay();
        return;
    };
    let s = tr(state.data.selected_language);
    let full = ui.available_rect_before_wrap();
    let top_in = safe_top(ui);
    let bot_in = safe_bottom(ui);
    ui.painter().rect_filled(full, CornerRadius::ZERO, if palette.is_dark { Color32::from_rgb(26, 26, 26) } else { Color32::from_rgb(245, 245, 245) });

    // Seamless tall gradient from y=0 behind status bar and header down behind rounded sheet
    let grad_r = Rect::from_min_size(full.min, vec2(full.width(), top_in + 280.0));
    if palette.def.id == crate::data::DesignId::Farm {
        paint_vertical_gradient_3(ui.painter(), grad_r, Color32::from_rgb(255, 69, 0), Color32::from_rgb(255, 130, 0), Color32::from_rgb(255, 175, 64));
    } else {
        let mid_c = Color32::from_rgb(
            ((palette.accent.r() as u16 * 65 + 26 * 35) / 100) as u8,
            ((palette.accent.g() as u16 * 65 + 26 * 35) / 100) as u8,
            ((palette.accent.b() as u16 * 65 + 26 * 35) / 100) as u8,
        );
        paint_vertical_gradient_3(ui.painter(), grad_r, palette.accent, mid_c, Color32::from_rgb(26, 26, 26));
    }

    // Floating top bar cleared below status bar inset
    let (full_tb, _) = ui.allocate_exact_size(vec2(full.width(), top_in + 56.0), Sense::hover());
    let tb = Rect::from_min_max(pos2(full_tb.left(), full_tb.top() + top_in), full_tb.max);
    let back_r = Rect::from_center_size(pos2(tb.left() + 28.0, tb.center().y), vec2(44.0, 44.0));
    if ui.interact(back_r, ui.scope_id().with("od_back"), Sense::click()).clicked() {
        state.haptic(HapticEvent::Light);
        state.close_overlay();
        return;
    }
    paint_icon(ui.painter(), Icon::Back, back_r.center(), 24.0, Color32::WHITE);
    ui.painter().text(tb.center(), Align2::CENTER_CENTER, "Order Details", bold_font(20.0), Color32::WHITE);

    let sh_r = Rect::from_center_size(pos2(tb.right() - 28.0, tb.center().y), vec2(44.0, 44.0));
    ui.painter().circle_filled(sh_r.center(), 20.0, Color32::from_rgba_unmultiplied(255, 255, 255, 64));
    paint_icon(ui.painter(), Icon::Share, sh_r.center(), 20.0, Color32::WHITE);
    if ui.interact(sh_r, ui.scope_id().with("od_share"), Sense::click()).clicked() {
        state.haptic(HapticEvent::Light);
        ui.ctx().copy_text(format!("Order #{} — Total {} ({} items)", order.id, format_inr(order.total), order.items.len()));
        state.show_toast("Copied", "Order summary copied to clipboard.", false);
    }

    ScrollArea::vertical().id_salt("order_details_scroll").show(ui, |ui| {
        ui.add_space(40.0);
        egui::Frame::new()
            .fill(palette.surface)
            .corner_radius(CornerRadius { nw: 30, ne: 30, sw: 0, se: 0 })
            .inner_margin(20.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());

                // Order header card
                egui::Frame::new().fill(palette.surface_elevated).corner_radius(16.0).inner_margin(18.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(bold_text(format!("Order #{}", order.id), 17.0, palette.text));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let bc = if order.payment_method == PaymentMethod::Qwik { GREEN } else { BLUE };
                            egui::Frame::new().fill(bc).corner_radius(14.0).inner_margin(egui::Margin::symmetric(10, 4)).show(ui, |ui| {
                                ui.label(bold_text(order.payment_method.code(), 12.0, Color32::WHITE));
                            });
                        });
                    });
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        let hw = (ui.available_width() - 12.0) * 0.5;
                        ui.allocate_ui(vec2(hw, 42.0), |ui| {
                            ui.vertical(|ui| {
                                ui.label(RichText::new(s.order_date).size(13.0).color(palette.text_muted));
                                ui.label(RichText::new(&order.date_label).size(15.0).color(palette.text));
                            });
                        });
                        ui.allocate_ui(vec2(hw, 42.0), |ui| {
                            ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                                ui.label(RichText::new(s.delivery_date).size(13.0).color(palette.text_muted));
                                ui.label(RichText::new(&order.delivery_date_label).size(15.0).color(palette.text));
                            });
                        });
                    });
                    if let Some(ref crypto) = order.crypto_type {
                        ui.add_space(8.0);
                        total_row(ui, "Crypto Type", crypto, palette.text_muted, palette.text, false);
                    }
                });
                ui.add_space(14.0);

                // Delivery Address card
                egui::Frame::new().fill(palette.surface_elevated).corner_radius(16.0).inner_margin(18.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(bold_text(s.delivery_address, 17.0, palette.text));
                    ui.add_space(6.0);
                    ui.label(RichText::new(&order.delivery_location).size(15.0).color(palette.text_muted));
                });
                ui.add_space(16.0);

                ui.label(bold_text(s.order_items, 18.0, palette.text));
                ui.add_space(10.0);
                for item in &order.items {
                    egui::Frame::new()
                        .fill(palette.surface)
                        .corner_radius(15.0)
                        .stroke(Stroke::new(1.0, palette.border))
                        .inner_margin(14.0)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let (tr, _) = ui.allocate_exact_size(vec2(72.0, 72.0), Sense::hover());
                                paint_cached_image(ui, loader, &query_url(&item.image_query, palette.is_dark), tr, 14.0, 255, 160, Color32::from_rgb(245, 245, 245));
                                ui.add_space(6.0);
                                ui.vertical(|ui| {
                                    ui.label(bold_text(&item.name, 16.0, palette.text));
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(format!("{}: {}", s.quantity, item.quantity)).size(14.0).color(palette.text_muted));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            ui.label(bold_text(format_inr(item.line_total()), 16.0, palette.accent));
                                        });
                                    });
                                });
                            });
                        });
                    ui.add_space(10.0);
                }

                // Order Summary
                egui::Frame::new().fill(palette.surface_elevated).corner_radius(16.0).inner_margin(18.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(bold_text("Order Summary", 17.0, palette.text));
                    ui.add_space(8.0);
                    total_row(ui, "Subtotal", &format_inr(order.total.saturating_sub(DELIVERY_FEE)), palette.text_muted, palette.text, false);
                    total_row(ui, "Delivery Fee", &format_inr(DELIVERY_FEE), palette.text_muted, palette.text, false);
                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(6.0);
                    total_row(ui, "Total", &format_inr(order.total), palette.text, palette.accent, true);
                });
                ui.add_space(36.0 + bot_in);
            });
    });
}

fn total_row(ui: &mut Ui, label: &str, value: &str, l_col: Color32, v_col: Color32, bold: bool) {
    ui.horizontal(|ui| {
        if bold {
            ui.label(bold_text(label, 18.0, l_col));
        } else {
            ui.label(RichText::new(label).size(15.0).color(l_col));
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if bold {
                ui.label(bold_text(value, 18.0, v_col));
            } else {
                ui.label(RichText::new(value).font(FontId::proportional(15.0)).color(v_col));
            }
        });
    });
    ui.add_space(4.0);
}
