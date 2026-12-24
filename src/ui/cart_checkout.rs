use egui::{Color32, CornerRadius, Rect, RichText, ScrollArea, Sense, Stroke, Ui, pos2, vec2};

use crate::data::constants::{CRYPTO_OPTIONS, DELIVERY_FEE};
use crate::data::PaymentMethod;
use crate::formatters::short_date_plus_days;
use crate::i18n::tr;
use crate::image_loader::{ImageLoader, query_url};
use crate::state::{AppState, Overlay};
use crate::theme::{Palette, alpha};
use crate::ui::icons::{Icon, paint_icon};
use crate::ui::widgets::{
    icon_button, paint_cached_image, paint_vertical_gradient, pill_button, render_card_form,
    screen_header,
};

pub fn render_cart(ui: &mut Ui, state: &mut AppState, loader: &mut ImageLoader, palette: &Palette) {
    let s = tr(state.data.selected_language);
    let full = ui.available_rect_before_wrap();
    ui.painter().rect_filled(full, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(0, 0, 0, 140));

    let sheet = Rect::from_min_max(pos2(full.left(), full.top() + full.height() * 0.1), full.max);
    ui.painter().rect_filled(sheet, CornerRadius { nw: 28, ne: 28, sw: 0, se: 0 }, palette.surface);

    let mut sui = ui.new_child(egui::UiBuilder::new().max_rect(sheet.shrink(18.0)));
    sui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(s.shopping_cart).size(22.0).strong().color(palette.text_strong));
            let qty = state.cart_total_qty();
            ui.label(
                RichText::new(format!("{qty} {}", if qty == 1 { "item" } else { "items" }))
                    .size(13.0)
                    .color(palette.text_muted),
            );
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if icon_button(ui, Icon::Close, 38.0, palette.surface_subtle, palette.text).clicked() {
                state.close_overlay();
            }
        });
    });
    sui.separator();

    let mut remove_idx = None;
    let mut delta_op: Option<(usize, i32)> = None;

    ScrollArea::vertical()
        .id_salt("cart_scroll")
        .max_height((sheet.height() - 200.0).max(160.0))
        .show(&mut sui, |ui| {
            if state.data.cart.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(70.0);
                    let (ir, _) = ui.allocate_exact_size(vec2(64.0, 64.0), Sense::hover());
                    paint_icon(ui.painter(), Icon::Cart, ir.center(), 52.0, palette.text_muted);
                    ui.add_space(10.0);
                    ui.label(RichText::new("Your cart is empty").size(19.0).strong().color(palette.text));
                    ui.label(RichText::new("Add items from the store to start shopping").color(palette.text_muted));
                });
            } else {
                for (idx, item) in state.data.cart.iter().enumerate() {
                    let url = query_url(&item.image_query, palette.is_dark);
                    egui::Frame::new()
                        .fill(palette.surface_elevated)
                        .corner_radius(16.0)
                        .inner_margin(10.0)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (img_r, _) = ui.allocate_exact_size(vec2(58.0, 58.0), Sense::hover());
                                paint_cached_image(ui, loader, &url, img_r, 12.0, 255, 160, palette.surface);
                                ui.vertical(|ui| {
                                    ui.set_max_width((sheet.width() - 230.0).max(80.0));
                                    ui.label(RichText::new(&item.name).strong().color(palette.text_strong));
                                    ui.label(RichText::new(format!("₹{}", item.unit_price)).color(palette.accent).strong());
                                    ui.label(RichText::new(&item.volume).size(12.0).color(palette.text_muted));
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if icon_button(ui, Icon::Trash, 34.0, palette.accent, Color32::WHITE).clicked() {
                                        remove_idx = Some(idx);
                                    }
                                    if icon_button(ui, Icon::Plus, 28.0, palette.surface, palette.text).clicked() {
                                        delta_op = Some((idx, 1));
                                    }
                                    ui.label(RichText::new(item.quantity.to_string()).strong().color(palette.text_strong));
                                    if icon_button(ui, Icon::Minus, 28.0, palette.surface, palette.text).clicked() {
                                        delta_op = Some((idx, -1));
                                    }
                                });
                            });
                        });
                    ui.add_space(10.0);
                }
            }
        });

    if let Some(idx) = remove_idx {
        state.remove_cart_index(idx);
    }
    if let Some((idx, d)) = delta_op {
        state.update_cart_qty(idx, d);
    }

    sui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
        let disabled = state.data.cart.is_empty();
        if pill_button(
            ui,
            ui.available_width(),
            50.0,
            alpha(palette.accent, if disabled { 120 } else { 255 }),
            Color32::WHITE,
            None,
            Some(Icon::Cart),
            "Proceed to Checkout",
            25.0,
        )
        .clicked()
            && !disabled
        {
            state.open_overlay(Overlay::Checkout);
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Subtotal").size(16.0).color(palette.text_muted));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(format!("₹{}", state.cart_subtotal())).size(22.0).strong().color(palette.accent));
            });
        });
        ui.separator();
    });
}

pub fn render_checkout(ui: &mut Ui, state: &mut AppState, loader: &mut ImageLoader, palette: &Palette) {
    let s = tr(state.data.selected_language);
    let full = ui.available_rect_before_wrap();
    ui.painter().rect_filled(full, CornerRadius::ZERO, palette.bg);

    let (back, _) = screen_header(ui, s.checkout, palette.surface, palette.text, Some(palette.border), None);
    if back {
        state.close_overlay();
        return;
    }

    let bottom_h = 74.0;
    let body_h = (ui.available_height() - bottom_h).max(120.0);
    ScrollArea::vertical().id_salt("checkout_scroll").max_height(body_h).show(ui, |ui| {
        egui::Frame::new().inner_margin(16.0).show(ui, |ui| {
            ui.label(RichText::new("Order Summary").size(21.0).strong().color(palette.text));
            ui.add_space(8.0);
            egui::Frame::new().fill(palette.surface_subtle).corner_radius(18.0).inner_margin(12.0).show(ui, |ui| {
                for item in &state.data.cart {
                    let url = query_url(&item.image_query, palette.is_dark);
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(vec2(52.0, 52.0), Sense::hover());
                        paint_cached_image(ui, loader, &url, ir, 10.0, 255, 160, palette.surface);
                        ui.vertical(|ui| {
                            ui.label(RichText::new(&item.name).strong().color(palette.text));
                            ui.label(
                                RichText::new(format!("Qty: {}   ₹{}", item.quantity, item.line_total()))
                                    .color(palette.accent)
                                    .strong(),
                            );
                        });
                    });
                    ui.add_space(8.0);
                }
            });
            ui.add_space(16.0);

            ui.label(RichText::new("Payment Method").size(19.0).strong().color(palette.text));
            ui.add_space(8.0);
            let mut changed_pay = false;
            for method in PaymentMethod::ALL {
                let active = state.data.selected_payment == method;
                let ic = match method {
                    PaymentMethod::Card => Icon::Card,
                    PaymentMethod::Qwik => Icon::Flash,
                    PaymentMethod::Upi => Icon::Send,
                    PaymentMethod::Crypto => Icon::Bitcoin,
                    PaymentMethod::Cod => Icon::Cash,
                };
                let resp = egui::Frame::new()
                    .fill(if active { palette.accent_tint10 } else { palette.surface })
                    .corner_radius(14.0)
                    .stroke(Stroke::new(1.2, if active { palette.accent } else { palette.border }))
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::hover());
                            ui.painter().circle_filled(ir.center(), 19.0, if active { palette.accent_tint20 } else { palette.surface_subtle });
                            paint_icon(ui.painter(), ic, ir.center(), 19.0, if active { palette.accent } else { palette.text_muted });
                            ui.vertical(|ui| {
                                ui.label(RichText::new(method.name()).strong().color(if active { palette.accent } else { palette.text }));
                                let sub = if method == PaymentMethod::Qwik {
                                    format!("Instant Settlement (Bal: {} QC)", state.data.qwik_balance)
                                } else {
                                    method.subtitle().to_owned()
                                };
                                ui.label(RichText::new(sub).size(12.0).color(palette.text_muted));
                            });
                            if active {
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let (cr, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
                                    ui.painter().circle_filled(cr.center(), 12.0, palette.accent);
                                    paint_icon(ui.painter(), Icon::Check, cr.center(), 14.0, Color32::WHITE);
                                });
                            }
                        });
                    })
                    .response;
                if ui.interact(resp.rect, ui.scope_id().with(("pay", method.code())), Sense::click()).clicked() {
                    state.data.selected_payment = method;
                    changed_pay = true;
                }
                ui.add_space(6.0);

                if method == PaymentMethod::Card && active {
                    render_card_form(
                        ui,
                        &mut state.card_number,
                        &mut state.card_name,
                        &mut state.card_expiry,
                        &mut state.card_cvv,
                        palette.is_dark,
                    );
                    ui.add_space(8.0);
                }

                if method == PaymentMethod::Crypto && active {
                    egui::Frame::new().fill(palette.surface_elevated).corner_radius(12.0).inner_margin(10.0).show(ui, |ui| {
                        for crypto in CRYPTO_OPTIONS {
                            let picked = state.data.selected_crypto == *crypto;
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(*crypto).color(if picked { Color32::from_rgb(255, 152, 0) } else { palette.text_muted }).strong(),
                                    )
                                    .fill(if picked { Color32::from_rgba_unmultiplied(255, 152, 0, 38) } else { Color32::TRANSPARENT })
                                    .min_size(vec2(ui.available_width(), 32.0)),
                                )
                                .clicked()
                            {
                                state.data.selected_crypto = (*crypto).to_owned();
                                changed_pay = true;
                            }
                        }
                    });
                    ui.add_space(8.0);
                }
            }
            if changed_pay {
                state.persist();
            }

            ui.add_space(10.0);
            ui.label(RichText::new("Delivery Details").size(19.0).strong().color(palette.text));
            ui.add_space(8.0);
            egui::Frame::new().fill(palette.surface_subtle).corner_radius(16.0).inner_margin(12.0).show(ui, |ui| {
                ui.label(RichText::new("Delivery Address").size(12.5).color(palette.text_muted));
                if ui
                    .add(
                        egui::TextEdit::multiline(&mut state.data.delivery_location)
                            .hint_text("Enter your delivery address")
                            .desired_rows(2)
                            .desired_width(f32::INFINITY)
                            .text_color(palette.text),
                    )
                    .changed()
                {
                    state.persist();
                }
                ui.add_space(10.0);
                ui.label(RichText::new("Delivery Date").size(12.5).color(palette.text_muted));
                ScrollArea::horizontal().id_salt("delivery_dates").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for d in 1..=8 {
                            let active = state.checkout_delivery_day_offset == d;
                            let lbl = short_date_plus_days(d);
                            if ui
                                .add(
                                    egui::Button::new(RichText::new(lbl).color(if active { palette.accent } else { palette.text }))
                                        .fill(if active { palette.accent_tint10 } else { palette.surface })
                                        .stroke(Stroke::new(1.2, if active { palette.accent } else { palette.border }))
                                        .corner_radius(12.0)
                                        .min_size(vec2(96.0, 36.0)),
                                )
                                .clicked()
                            {
                                state.checkout_delivery_day_offset = d;
                            }
                        }
                    });
                });
            });

            ui.add_space(14.0);
            let sub = state.cart_subtotal();
            egui::Frame::new().fill(palette.surface_elevated).corner_radius(14.0).inner_margin(14.0).show(ui, |ui| {
                ui.label(RichText::new("Order Total").size(17.0).strong().color(palette.text));
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Subtotal").color(palette.text_muted));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format!("₹{sub}")).color(palette.text));
                    });
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Delivery Fee").color(palette.text_muted));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format!("₹{DELIVERY_FEE}")).color(palette.text));
                    });
                });
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Total").size(18.0).strong().color(palette.text));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format!("₹{}", sub + DELIVERY_FEE)).size(18.0).strong().color(palette.accent));
                    });
                });
            });
        });
    });

    egui::Frame::new()
        .fill(palette.surface)
        .stroke(Stroke::new(1.0, palette.border))
        .inner_margin(12.0)
        .show(ui, |ui| {
            if pill_button(ui, ui.available_width(), 50.0, palette.accent, Color32::WHITE, None, Some(Icon::Check), s.place_order, 25.0).clicked() {
                match state.place_order() {
                    Ok(order_id) => {
                        state.show_toast("Order Placed!", format!("Order #{order_id} confirmed"), false);
                        state.prev_overlay = None;
                        state.overlay = Overlay::OrderDetails(0);
                    }
                    Err(msg) => state.show_toast("Checkout Error", msg, true),
                }
            }
        });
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
    let full = ui.available_rect_before_wrap();
    ui.painter().rect_filled(full, CornerRadius::ZERO, palette.bg);
    let top_c = if state.data.selected_design == crate::data::DesignId::Farm {
        Color32::from_rgb(255, 69, 0)
    } else {
        palette.accent
    };
    paint_vertical_gradient(
        ui.painter(),
        Rect::from_min_size(full.min, vec2(full.width(), 190.0)),
        top_c,
        palette.bg,
    );

    let (back, share) = screen_header(ui, "Order Details", Color32::TRANSPARENT, Color32::WHITE, None, Some(Icon::Share));
    if back {
        state.close_overlay();
        return;
    }
    if share {
        ui.ctx().copy_text(format!("Order #{} — ₹{} ({} items)", order.id, order.total, order.items.len()));
        state.show_toast("Copied", "Order summary copied to clipboard", false);
    }

    ScrollArea::vertical().id_salt("order_details_scroll").show(ui, |ui| {
        ui.add_space(20.0);
        egui::Frame::new()
            .fill(palette.surface)
            .corner_radius(CornerRadius { nw: 26, ne: 26, sw: 0, se: 0 })
            .inner_margin(18.0)
            .show(ui, |ui| {
                egui::Frame::new().fill(palette.surface_elevated).corner_radius(16.0).inner_margin(14.0).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("Order #{}", order.id)).strong().size(15.5).color(palette.text));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let bc = if order.payment_method == PaymentMethod::Qwik {
                                Color32::from_rgb(76, 175, 80)
                            } else {
                                Color32::from_rgb(33, 150, 243)
                            };
                            egui::Frame::new().fill(bc).corner_radius(10.0).inner_margin(vec2(8.0, 3.0)).show(ui, |ui| {
                                ui.label(RichText::new(order.payment_method.code()).size(11.0).strong().color(Color32::WHITE));
                            });
                        });
                    });
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Order Date").size(12.0).color(palette.text_muted));
                            ui.label(RichText::new(&order.date_label).color(palette.text));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.vertical(|ui| {
                                ui.label(RichText::new("Delivery Date").size(12.0).color(palette.text_muted));
                                ui.label(RichText::new(&order.delivery_date_label).color(palette.text));
                            });
                        });
                    });
                    if let Some(ref c) = order.crypto_type {
                        ui.add_space(6.0);
                        ui.label(RichText::new(format!("Crypto: {c}")).size(13.0).color(palette.text_muted));
                    }
                });
                ui.add_space(14.0);

                egui::Frame::new().fill(palette.surface_elevated).corner_radius(16.0).inner_margin(14.0).show(ui, |ui| {
                    ui.label(RichText::new("Delivery Address").strong().color(palette.text));
                    ui.label(RichText::new(&order.delivery_location).color(palette.text_muted));
                });
                ui.add_space(14.0);

                ui.label(RichText::new("Order Items").size(17.0).strong().color(palette.text));
                ui.add_space(8.0);
                for item in &order.items {
                    let url = query_url(&item.image_query, palette.is_dark);
                    egui::Frame::new().fill(palette.surface).stroke(Stroke::new(1.0, palette.border)).corner_radius(14.0).inner_margin(12.0).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(vec2(64.0, 64.0), Sense::hover());
                            paint_cached_image(ui, loader, &url, ir, 12.0, 255, 160, palette.surface_subtle);
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&item.name).strong().color(palette.text));
                                ui.label(RichText::new(format!("Quantity: {}", item.quantity)).color(palette.text_muted));
                                ui.label(RichText::new(format!("₹{}", item.line_total())).strong().color(palette.accent));
                            });
                        });
                    });
                    ui.add_space(8.0);
                }

                egui::Frame::new().fill(palette.surface_elevated).corner_radius(16.0).inner_margin(14.0).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Subtotal").color(palette.text_muted));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(format!("₹{}", order.total.saturating_sub(DELIVERY_FEE))).color(palette.text));
                        });
                    });
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Delivery Fee").color(palette.text_muted));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(format!("₹{DELIVERY_FEE}")).color(palette.text));
                        });
                    });
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Total").size(18.0).strong().color(palette.text));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(format!("₹{}", order.total)).size(18.0).strong().color(palette.accent));
                        });
                    });
                });
            });
    });
}
