use std::time::Instant;

use egui::{Align2, Color32, FontId, RichText, ScrollArea, Sense, Stroke, Ui, pos2, vec2};

use crate::data::constants::{BUY_METHODS, QWIK_CONTACTS, SELL_METHODS};
use crate::formatters::{format_commas, format_qc, relative_group, relative_time};
use crate::image_loader::{ImageLoader, query_url};
use crate::state::{AppState, Overlay, SuccessBanner, TradeMode};
use crate::theme::{Palette, alpha};
use crate::ui::icons::{Icon, paint_icon};
use crate::ui::widgets::{
    paint_cached_image, paint_vertical_gradient, pill_button, render_card_form, screen_header,
};

const QWIK_BG_TOP: Color32 = Color32::from_rgb(24, 16, 46);
const QWIK_BG_BOTTOM: Color32 = Color32::from_rgb(14, 14, 18);
const QWIK_PURPLE: Color32 = Color32::from_rgb(139, 92, 246);
const GREEN: Color32 = Color32::from_rgb(76, 175, 80);
const RED: Color32 = Color32::from_rgb(244, 67, 54);

/// Unified Buy / Sell Qwik Coin screen (eliminates JS BuyQwikScreen + SellQwikScreen duplication).
pub fn render_trade_qwik(ui: &mut Ui, mode: TradeMode, state: &mut AppState) {
    let rect = ui.available_rect_before_wrap();
    paint_vertical_gradient(ui.painter(), rect, QWIK_BG_TOP, QWIK_BG_BOTTOM);

    let title = if mode == TradeMode::Buy {
        "Buy Qwik Coin"
    } else {
        "Sell Qwik Coin"
    };
    let (back, _) = screen_header(
        ui,
        title,
        Color32::TRANSPARENT,
        Color32::WHITE,
        Some(Color32::from_rgba_unmultiplied(255, 255, 255, 20)),
        None,
    );
    if back {
        state.close_overlay();
        return;
    }

    let accent = if mode == TradeMode::Buy { QWIK_PURPLE } else { GREEN };
    let methods = if mode == TradeMode::Buy {
        BUY_METHODS
    } else {
        SELL_METHODS
    };

    ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(12.0);
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(16, 4))
            .show(ui, |ui| {
                // Balance summary banner
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 16))
                    .corner_radius(16.0)
                    .stroke(Stroke::new(1.0, alpha(accent, 90)))
                    .inner_margin(16.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new("Current Balance")
                                        .size(12.0)
                                        .color(Color32::from_rgba_unmultiplied(255, 255, 255, 165)),
                                );
                                ui.label(
                                    RichText::new(format_qc(state.data.qwik_balance))
                                        .size(22.0)
                                        .strong()
                                        .color(Color32::WHITE),
                                );
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(
                                    RichText::new("1 QC = ₹1.00")
                                        .size(13.0)
                                        .strong()
                                        .color(accent),
                                );
                            });
                        });
                    });

                ui.add_space(18.0);
                ui.label(
                    RichText::new(if mode == TradeMode::Buy {
                        "Amount to Buy (QC)"
                    } else {
                        "Amount to Sell (QC)"
                    })
                    .size(14.0)
                    .strong()
                    .color(Color32::WHITE),
                );
                ui.add_space(6.0);

                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 14))
                    .corner_radius(14.0)
                    .stroke(Stroke::new(1.0, alpha(accent, 110)))
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("₹").size(22.0).strong().color(accent));
                            let r = ui.add(
                                egui::TextEdit::singleline(&mut state.trade_amount)
                                    .hint_text("0")
                                    .font(FontId::proportional(24.0))
                                    .text_color(Color32::WHITE)
                                    .frame(egui::Frame::NONE)
                                    .desired_width(ui.available_width() - 48.0),
                            );
                            if r.changed() {
                                state.trade_amount = state
                                    .trade_amount
                                    .chars()
                                    .filter(|c| c.is_ascii_digit() || *c == '.')
                                    .take(10)
                                    .collect();
                            }
                            ui.label(
                                RichText::new("QC")
                                    .size(14.0)
                                    .strong()
                                    .color(Color32::from_rgba_unmultiplied(255, 255, 255, 170)),
                            );
                        });
                    });

                ui.add_space(10.0);
                // Quick preset chips
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                    let presets: &[&str] = if mode == TradeMode::Buy {
                        &["100", "500", "1000", "2500", "5000"]
                    } else {
                        &["100", "250", "500", "1000"]
                    };
                    for amt in presets {
                        let active = state.trade_amount == *amt;
                        let bg = if active {
                            accent
                        } else {
                            Color32::from_rgba_unmultiplied(255, 255, 255, 18)
                        };
                        if pill_button(ui, 72.0, 34.0, bg, Color32::WHITE, None, None, &format!("₹{amt}"), 17.0)
                            .clicked()
                        {
                            state.trade_amount = (*amt).to_owned();
                        }
                    }
                    if mode == TradeMode::Sell && state.data.qwik_balance > 0 {
                        if pill_button(
                            ui,
                            68.0,
                            34.0,
                            alpha(GREEN, 70),
                            Color32::WHITE,
                            Some(GREEN),
                            None,
                            "MAX",
                            17.0,
                        )
                        .clicked()
                        {
                            state.trade_amount = state.data.qwik_balance.to_string();
                        }
                    }
                });

                ui.add_space(18.0);
                ui.label(
                    RichText::new(if mode == TradeMode::Buy {
                        "Payment Method"
                    } else {
                        "Payout Method"
                    })
                    .size(14.0)
                    .strong()
                    .color(Color32::WHITE),
                );
                ui.add_space(8.0);

                ui.columns(2, |cols| {
                    for (idx, (code, label)) in methods.iter().enumerate() {
                        let col = &mut cols[idx % 2];
                        let selected = state.trade_method == *code;
                        let bg = if selected {
                            alpha(accent, 65)
                        } else {
                            Color32::from_rgba_unmultiplied(255, 255, 255, 14)
                        };
                        let border = if selected {
                            Some(accent)
                        } else {
                            Some(Color32::from_rgba_unmultiplied(255, 255, 255, 28))
                        };
                        let ic = match *code {
                            "CARD" => Icon::Card,
                            "BANK" => Icon::Bank,
                            "CRYPTO" => Icon::Bitcoin,
                            "WALLET" => Icon::Wallet,
                            "NETBANKING" => Icon::Bank,
                            _ => Icon::Flash,
                        };
                        if pill_button(col, col.available_width(), 44.0, bg, Color32::WHITE, border, Some(ic), label, 12.0)
                            .clicked()
                        {
                            state.trade_method = (*code).to_owned();
                        }
                        col.add_space(8.0);
                    }
                });

                // Conditional details form
                if mode == TradeMode::Buy && state.trade_method == "CARD" {
                    ui.add_space(8.0);
                    render_card_form(
                        ui,
                        &mut state.card_number,
                        &mut state.card_name,
                        &mut state.card_expiry,
                        &mut state.card_cvv,
                        true,
                    );
                } else if mode == TradeMode::Sell && state.trade_method == "BANK" {
                    ui.add_space(8.0);
                    egui::Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 14))
                        .corner_radius(14.0)
                        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 24)))
                        .inner_margin(14.0)
                        .show(ui, |ui| {
                            ui.label(RichText::new("Bank Account Details").size(15.0).strong().color(GREEN));
                            ui.add_space(8.0);
                            let lbl = Color32::from_rgba_unmultiplied(255, 255, 255, 175);
                            let fill = Color32::from_rgba_unmultiplied(255, 255, 255, 22);
                            ui.label(RichText::new("Account Holder Name").size(12.0).color(lbl));
                            ui.add(
                                egui::TextEdit::singleline(&mut state.bank_holder)
                                    .hint_text("Full Name")
                                    .text_color(Color32::WHITE)
                                    .background_color(fill)
                                    .desired_width(f32::INFINITY),
                            );
                            ui.add_space(6.0);
                            ui.label(RichText::new("Account Number").size(12.0).color(lbl));
                            ui.add(
                                egui::TextEdit::singleline(&mut state.bank_account)
                                    .hint_text("00001234567890")
                                    .text_color(Color32::WHITE)
                                    .background_color(fill)
                                    .desired_width(f32::INFINITY),
                            );
                            ui.add_space(6.0);
                            ui.label(RichText::new("IFSC Code").size(12.0).color(lbl));
                            ui.add(
                                egui::TextEdit::singleline(&mut state.bank_ifsc)
                                    .hint_text("SBIN0001234")
                                    .text_color(Color32::WHITE)
                                    .background_color(fill)
                                    .desired_width(f32::INFINITY),
                            );
                        });
                }

                // Conversion summary
                let parsed: u64 = state
                    .trade_amount
                    .trim()
                    .parse::<f64>()
                    .ok()
                    .filter(|v| *v > 0.0)
                    .map(|v| v.round() as u64)
                    .unwrap_or(0);
                ui.add_space(16.0);
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 10))
                    .corner_radius(12.0)
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Network Fee")
                                    .size(13.0)
                                    .color(Color32::from_rgba_unmultiplied(255, 255, 255, 170)),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(RichText::new("₹0 (Instant)").size(13.0).strong().color(GREEN));
                            });
                        });
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(if mode == TradeMode::Buy { "You Receive" } else { "Payout Amount" })
                                    .size(14.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let label = if mode == TradeMode::Buy {
                                    format!("{} QC", format_commas(parsed))
                                } else {
                                    format!("₹{}", format_commas(parsed))
                                };
                                ui.label(RichText::new(label).size(15.0).strong().color(accent));
                            });
                        });
                    });

                ui.add_space(18.0);
                let btn_label = if mode == TradeMode::Buy {
                    format!("Buy {} QC", format_commas(parsed))
                } else {
                    format!("Sell {} QC", format_commas(parsed))
                };
                if pill_button(
                    ui,
                    ui.available_width(),
                    50.0,
                    accent,
                    Color32::WHITE,
                    None,
                    Some(if mode == TradeMode::Buy { Icon::ArrowDown } else { Icon::ArrowUp }),
                    &btn_label,
                    25.0,
                )
                .clicked()
                {
                    match state.record_qwik_trade(mode) {
                        Ok(amt) => {
                            let (t, sub) = if mode == TradeMode::Buy {
                                ("Purchase Complete!", format!("Added {} QC to your wallet", format_commas(amt as u64)))
                            } else {
                                ("Sale Complete!", format!("Sold {} QC — ₹{} initiated", format_commas(amt as u64), format_commas(amt as u64)))
                            };
                            state.trade_amount.clear();
                            state.success = Some(SuccessBanner {
                                title: t.to_owned(),
                                subtitle: sub,
                                started_at: Instant::now(),
                                auto_close_overlay: true,
                            });
                        }
                        Err(msg) => state.show_toast("Validation Error", msg, true),
                    }
                }
                ui.add_space(32.0);
            });
    });
}

pub fn render_send_qwik(ui: &mut Ui, state: &mut AppState, loader: &mut ImageLoader) {
    let rect = ui.available_rect_before_wrap();
    paint_vertical_gradient(ui.painter(), rect, QWIK_BG_TOP, QWIK_BG_BOTTOM);

    let (back, _) = screen_header(
        ui,
        "Send Qwik Coin",
        Color32::TRANSPARENT,
        Color32::WHITE,
        Some(Color32::from_rgba_unmultiplied(255, 255, 255, 20)),
        None,
    );
    if back {
        state.close_overlay();
        return;
    }

    ScrollArea::vertical().show(ui, |ui| {
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(16, 12))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(format!("Available: {}", format_qc(state.data.qwik_balance)))
                        .size(14.0)
                        .color(QWIK_PURPLE)
                        .strong(),
                );
                ui.add_space(12.0);

                ui.label(RichText::new("Quick Contacts").size(13.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 175)));
                ui.add_space(8.0);
                ScrollArea::horizontal().id_salt("send_contacts").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                        for (handle, img_q) in QWIK_CONTACTS {
                            let selected = state.send_address == *handle;
                            let (cr, resp) = ui.allocate_exact_size(vec2(86.0, 82.0), Sense::click());
                            if selected {
                                ui.painter().rect_filled(cr, 12.0, alpha(QWIK_PURPLE, 45));
                                ui.painter().rect_stroke(cr, 12.0, Stroke::new(1.5, QWIK_PURPLE), egui::StrokeKind::Inside);
                            }
                            let av = egui::Rect::from_center_size(pos2(cr.center().x, cr.top() + 30.0), vec2(44.0, 44.0));
                            paint_cached_image(ui, loader, &query_url(img_q, false), av, 22.0, 255, 160, Color32::from_rgb(48, 38, 72));
                            ui.painter().text(
                                pos2(cr.center().x, cr.bottom() - 14.0),
                                Align2::CENTER_CENTER,
                                handle,
                                FontId::proportional(11.0),
                                Color32::WHITE,
                            );
                            if resp.clicked() {
                                state.send_address = (*handle).to_owned();
                            }
                        }
                    });
                });

                ui.add_space(16.0);
                ui.label(RichText::new("Recipient Address / Handle").size(13.0).color(Color32::WHITE));
                ui.add_space(6.0);
                ui.add(
                    egui::TextEdit::singleline(&mut state.send_address)
                        .hint_text("@username or 0x...")
                        .text_color(Color32::WHITE)
                        .background_color(Color32::from_rgba_unmultiplied(255, 255, 255, 18))
                        .desired_width(f32::INFINITY),
                );

                ui.add_space(14.0);
                ui.label(RichText::new("Amount (QC)").size(13.0).color(Color32::WHITE));
                ui.add_space(6.0);
                let ar = ui.add(
                    egui::TextEdit::singleline(&mut state.send_amount)
                        .hint_text("100")
                        .font(FontId::proportional(20.0))
                        .text_color(Color32::WHITE)
                        .background_color(Color32::from_rgba_unmultiplied(255, 255, 255, 18))
                        .desired_width(f32::INFINITY),
                );
                if ar.changed() {
                    state.send_amount = state
                        .send_amount
                        .chars()
                        .filter(|c| c.is_ascii_digit() || *c == '.')
                        .take(10)
                        .collect();
                }

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    for amt in ["50", "100", "250", "500"] {
                        if pill_button(
                            ui,
                            68.0,
                            34.0,
                            Color32::from_rgba_unmultiplied(255, 255, 255, 18),
                            Color32::WHITE,
                            None,
                            None,
                            amt,
                            17.0,
                        )
                        .clicked()
                        {
                            state.send_amount = amt.to_owned();
                        }
                    }
                });

                ui.add_space(24.0);
                if pill_button(
                    ui,
                    ui.available_width(),
                    50.0,
                    QWIK_PURPLE,
                    Color32::WHITE,
                    None,
                    Some(Icon::Send),
                    "Send Now (<20ms)",
                    25.0,
                )
                .clicked()
                {
                    match state.send_qwik() {
                        Ok(amt) => {
                            let dest = state.send_address.trim().to_owned();
                            state.send_amount.clear();
                            state.success = Some(SuccessBanner {
                                title: "Transfer Complete!".to_owned(),
                                subtitle: format!("Sent {} QC to {dest}", format_commas(amt as u64)),
                                started_at: Instant::now(),
                                auto_close_overlay: true,
                            });
                        }
                        Err(e) => state.show_toast("Cannot Send", e, true),
                    }
                }
            });
    });
}

pub fn render_transaction_history(ui: &mut Ui, state: &mut AppState, _palette: &Palette) {
    let rect = ui.available_rect_before_wrap();
    paint_vertical_gradient(ui.painter(), rect, QWIK_BG_TOP, QWIK_BG_BOTTOM);

    let (back, _) = screen_header(
        ui,
        "Transaction History",
        Color32::TRANSPARENT,
        Color32::WHITE,
        Some(Color32::from_rgba_unmultiplied(255, 255, 255, 20)),
        None,
    );
    if back {
        state.close_overlay();
        return;
    }

    if state.data.qwik_transactions.is_empty() {
        ui.vertical_centered(|ui| {
            ui.add_space(120.0);
            let (ir, _) = ui.allocate_exact_size(vec2(56.0, 56.0), Sense::hover());
            paint_icon(ui.painter(), Icon::Receipt, ir.center(), 46.0, Color32::from_rgba_unmultiplied(255, 255, 255, 90));
            ui.add_space(12.0);
            ui.label(RichText::new("No transactions yet").size(17.0).strong().color(Color32::WHITE));
            ui.label(
                RichText::new("Buy, send, or spend Qwik Coin to see activity here.")
                    .size(13.0)
                    .color(Color32::from_rgba_unmultiplied(255, 255, 255, 150)),
            );
            ui.add_space(16.0);
            if pill_button(ui, 160.0, 42.0, QWIK_PURPLE, Color32::WHITE, None, Some(Icon::Plus), "Buy Qwik", 21.0).clicked() {
                state.open_overlay(Overlay::TradeQwik(TradeMode::Buy));
            }
        });
        return;
    }

    ScrollArea::vertical().show(ui, |ui| {
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(16, 10))
            .show(ui, |ui| {
                let mut last_group = "";
                for tx in &state.data.qwik_transactions {
                    let group = relative_group(tx.timestamp_secs);
                    if group != last_group {
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(group)
                                .size(12.0)
                                .strong()
                                .color(Color32::from_rgba_unmultiplied(255, 255, 255, 145)),
                        );
                        ui.add_space(6.0);
                        last_group = group;
                    }
                    let positive = tx.amount_delta >= 0;
                    let color = if positive { GREEN } else { RED };
                    egui::Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 14))
                        .corner_radius(14.0)
                        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 18)))
                        .inner_margin(12.0)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let (ir, _) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::hover());
                                ui.painter().circle_filled(ir.center(), 19.0, alpha(color, 40));
                                paint_icon(
                                    ui.painter(),
                                    if positive { Icon::ArrowDown } else { Icon::ArrowUp },
                                    ir.center(),
                                    18.0,
                                    color,
                                );
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(&tx.description).size(14.0).strong().color(Color32::WHITE));
                                    ui.label(
                                        RichText::new(format!("{} • {}", tx.wallet_address, relative_time(tx.timestamp_secs)))
                                            .size(11.0)
                                            .color(Color32::from_rgba_unmultiplied(255, 255, 255, 145)),
                                    );
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let txt = if positive {
                                        format!("+{}", format_qc(tx.amount_delta))
                                    } else {
                                        format_qc(tx.amount_delta)
                                    };
                                    ui.label(RichText::new(txt).size(14.0).strong().color(color));
                                });
                            });
                        });
                    ui.add_space(8.0);
                }
            });
    });
}
