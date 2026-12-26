use std::time::Instant;

use egui::{Color32, CornerRadius, FontId, Rect, RichText, ScrollArea, Sense, Stroke, Ui, pos2, vec2};

use crate::data::constants::{BUY_METHODS, SELL_METHODS};
use crate::formatters::{format_commas, relative_group, relative_time};
use crate::platform::HapticEvent;
use crate::state::{AppState, Overlay, SuccessBanner, TradeMode};
use crate::theme::alpha;
use crate::ui::icons::{Icon, paint_icon};
use crate::ui::widgets::{
    bold_font, bold_text, paint_vertical_gradient_3, render_card_form, safe_bottom, safe_top,
    screen_header,
};

const BG: Color32 = Color32::from_rgb(18, 18, 18);
const PURPLE: Color32 = Color32::from_rgb(139, 92, 246);
const GREEN: Color32 = Color32::from_rgb(76, 175, 80);
const ORANGE: Color32 = Color32::from_rgb(255, 87, 34);
const BLUE: Color32 = Color32::from_rgb(33, 150, 243);

/// Exact JS BuyQwikScreen / SellQwikScreen unified into TradeMode!
pub fn render_trade_qwik(ui: &mut Ui, mode: TradeMode, state: &mut AppState) {
    let full = ui.available_rect_before_wrap();
    let top_in = safe_top(ui);
    let bot_in = safe_bottom(ui);
    ui.painter().rect_filled(full, CornerRadius::ZERO, BG);
    paint_vertical_gradient_3(
        ui.painter(),
        Rect::from_min_size(full.min, vec2(full.width(), top_in + 360.0)),
        PURPLE,
        Color32::from_rgb(88, 38, 172),
        BG,
    );

    let title = if mode == TradeMode::Buy { "Buy Qwik" } else { "Sell Qwik" };
    let (back, _) = screen_header(ui, title, Color32::TRANSPARENT, Color32::WHITE, None, None);
    if back {
        state.haptic(HapticEvent::Light);
        state.close_overlay();
        return;
    }

    let methods = if mode == TradeMode::Buy { BUY_METHODS } else { SELL_METHODS };
    let parsed: u64 = state.trade_amount.trim().parse::<f64>().ok().filter(|v| *v > 0.0).map(|v| v.round() as u64).unwrap_or(0);
    let disp_amt = format_commas(parsed);

    ScrollArea::vertical().id_salt("trade_qwik_scroll").show(ui, |ui| {
        egui::Frame::new().inner_margin(20.0).show(ui, |ui| {
            // Balance card
            egui::Frame::new()
                .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 20))
                .corner_radius(24.0)
                .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26)))
                .inner_margin(22.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(if mode == TradeMode::Buy { "Current Balance" } else { "Available Balance" }).size(14.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 178)));
                    ui.label(bold_text(format!("{} QC", format_commas(state.data.qwik_balance.max(0) as u64)), 32.0, Color32::WHITE));
                });
            ui.add_space(20.0);

            ui.label(bold_text(if mode == TradeMode::Buy { "Amount (QC)" } else { "Amount to Sell (QC)" }, 16.0, Color32::WHITE));
            ui.add_space(10.0);
            egui::Frame::new()
                .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 20))
                .corner_radius(16.0)
                .inner_margin(12.0)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
                        paint_icon(ui.painter(), Icon::Flash, ir.center(), 22.0, Color32::from_rgba_unmultiplied(255, 255, 255, 128));
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut state.trade_amount)
                                .hint_text("Enter amount")
                                .font(FontId::proportional(16.0))
                                .text_color(Color32::WHITE)
                                .frame(egui::Frame::NONE)
                                .desired_width(f32::INFINITY),
                        );
                        crate::ui::widgets::bind_native_input_raw(ui, &r, &mut state.trade_amount, "trade_amount", "Enter amount", crate::platform::INPUT_NUMBER, "Done", true, PURPLE);
                        if r.changed() {
                            state.trade_amount = state.trade_amount.chars().filter(|c| c.is_ascii_digit() || *c == '.').take(10).collect();
                        }
                    });
                });
            ui.add_space(20.0);

            ui.label(bold_text(if mode == TradeMode::Buy { "Payment Method" } else { "Receive Method" }, 16.0, Color32::WHITE));
            ui.add_space(10.0);
            let mw = ((ui.available_width() - 10.0) * 0.5).max(110.0);
            for pair in (0..methods.len()).step_by(2) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                    for off in 0..2 {
                        if let Some(&(code, label)) = methods.get(pair + off) {
                            let active = state.trade_method == code;
                            let ic = match code {
                                "CARD" => Icon::Card,
                                "BANK" => Icon::Bank,
                                "CRYPTO" => Icon::Bitcoin,
                                "WALLET" => Icon::Wallet,
                                "NETBANKING" => Icon::Globe,
                                _ => Icon::Phone,
                            };
                            let (mr, resp) = ui.allocate_exact_size(vec2(mw, 50.0), Sense::click());
                            ui.painter().rect_filled(mr, CornerRadius::same(16), if active { PURPLE } else { Color32::from_rgba_unmultiplied(255, 255, 255, 20) });
                            ui.painter().rect_stroke(mr, CornerRadius::same(16), Stroke::new(1.0, if active { PURPLE } else { Color32::from_rgba_unmultiplied(255, 255, 255, 26) }), egui::StrokeKind::Inside);
                            let fg = if active { Color32::WHITE } else { Color32::from_rgba_unmultiplied(255, 255, 255, 178) };
                            let galley = ui.painter().layout_no_wrap(label.to_owned(), bold_font(15.0), fg);
                            let tw = 20.0 + 8.0 + galley.size().x;
                            let sx = mr.center().x - tw * 0.5;
                            paint_icon(ui.painter(), ic, pos2(sx + 10.0, mr.center().y), 20.0, fg);
                            ui.painter().galley(pos2(sx + 28.0, mr.center().y - galley.size().y * 0.5), galley, fg);
                            if resp.clicked() {
                                state.haptic(HapticEvent::Selection);
                                state.trade_method = code.to_owned();
                            }
                        }
                    }
                });
                ui.add_space(10.0);
            }

            if mode == TradeMode::Buy && state.trade_method == "CARD" {
                ui.add_space(8.0);
                render_card_form(ui, &mut state.card_number, &mut state.card_name, &mut state.card_expiry, &mut state.card_cvv, true);
                ui.add_space(16.0);
            } else if mode == TradeMode::Sell && state.trade_method == "BANK" {
                ui.add_space(8.0);
                egui::Frame::new().fill(Color32::from_rgba_unmultiplied(255, 255, 255, 20)).corner_radius(16.0).inner_margin(20.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(bold_text("Bank Account Details", 16.0, Color32::WHITE));
                    ui.add_space(12.0);
                    let cap = Color32::from_rgba_unmultiplied(255, 255, 255, 178);
                    let bg_in = Color32::from_rgba_unmultiplied(255, 255, 255, 26);
                    ui.label(RichText::new("ACCOUNT NUMBER").size(12.0).color(cap));
                    let r1 = ui.add(egui::TextEdit::singleline(&mut state.bank_account).hint_text("Enter account number").background_color(bg_in).text_color(Color32::WHITE).desired_width(f32::INFINITY));
                    crate::ui::widgets::bind_native_input_raw(ui, &r1, &mut state.bank_account, "bank_account", "Enter account number", crate::platform::INPUT_NUMBER, "Done", true, PURPLE);
                    ui.add_space(10.0);
                    ui.label(RichText::new("IFSC CODE").size(12.0).color(cap));
                    let r2 = ui.add(egui::TextEdit::singleline(&mut state.bank_ifsc).hint_text("Enter IFSC code").background_color(bg_in).text_color(Color32::WHITE).desired_width(f32::INFINITY));
                    crate::ui::widgets::bind_native_input_raw(ui, &r2, &mut state.bank_ifsc, "bank_ifsc", "Enter IFSC code", 0, "Done", true, PURPLE);
                    ui.add_space(10.0);
                    ui.label(RichText::new("ACCOUNT HOLDER NAME").size(12.0).color(cap));
                    let r3 = ui.add(egui::TextEdit::singleline(&mut state.bank_holder).hint_text("Enter account holder name").background_color(bg_in).text_color(Color32::WHITE).desired_width(f32::INFINITY));
                    crate::ui::widgets::bind_native_input_raw(ui, &r3, &mut state.bank_holder, "bank_holder", "Enter account holder name", 0, "Done", true, PURPLE);
                });
                ui.add_space(16.0);
            }

            // Summary card
            egui::Frame::new().fill(Color32::from_rgba_unmultiplied(255, 255, 255, 20)).corner_radius(16.0).inner_margin(20.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(bold_text("Summary", 16.0, Color32::WHITE));
                ui.add_space(12.0);
                sum_line(ui, if mode == TradeMode::Buy { "Amount" } else { "Amount to Sell" }, &format!("{disp_amt} QC"), Color32::WHITE);
                sum_line(ui, "Rate", "₹1.00 = 1 QC", Color32::WHITE);
                ui.add_space(6.0);
                ui.painter().line_segment([pos2(ui.min_rect().left(), ui.cursor().top()), pos2(ui.min_rect().left() + ui.available_width(), ui.cursor().top())], Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26)));
                ui.add_space(6.0);
                let inr_disp = disp_amt
                    .parse::<u64>()
                    .map(|v| format!("₹{}", crate::formatters::format_inr_commas(v)))
                    .unwrap_or_else(|_| format!("₹{disp_amt}"));
                sum_line(ui, if mode == TradeMode::Buy { "Total" } else { "You Receive" }, &inr_disp, PURPLE);
            });
            ui.add_space(18.0);

            // Purple Buy Now / Sell Now button
            let (br, bresp) = ui.allocate_exact_size(vec2(ui.available_width(), 54.0), Sense::click());
            ui.painter().rect_filled(br, CornerRadius::same(16), PURPLE);
            let lbl = if mode == TradeMode::Buy { "Buy Now" } else { "Sell Now" };
            let ic = if mode == TradeMode::Buy { Icon::Flash } else { Icon::TrendingDown };
            let galley = ui.painter().layout_no_wrap(lbl.to_owned(), bold_font(18.0), Color32::WHITE);
            let tw = 22.0 + 10.0 + galley.size().x;
            let sx = br.center().x - tw * 0.5;
            paint_icon(ui.painter(), ic, pos2(sx + 11.0, br.center().y), 22.0, Color32::WHITE);
            ui.painter().galley(pos2(sx + 32.0, br.center().y - galley.size().y * 0.5), galley, Color32::WHITE);
            if bresp.clicked() {
                match state.record_qwik_trade(mode) {
                    Ok(amt) => {
                        state.haptic(HapticEvent::Success);
                        let a_txt = format_commas(amt as u64);
                        state.trade_amount.clear();
                        state.success = Some(SuccessBanner {
                            title: if mode == TradeMode::Buy { "Purchase Complete!".to_owned() } else { "Sale Complete!".to_owned() },
                            subtitle: if mode == TradeMode::Buy { format!("{a_txt} QC added to your balance") } else { format!("{a_txt} QC sold successfully") },
                            started_at: Instant::now(),
                            auto_close_overlay: true,
                        });
                    }
                    Err(e) => {
                        state.haptic(HapticEvent::Error);
                        state.show_toast("Error", e, true);
                    }
                }
            }
            ui.add_space(18.0);

            // Benefits / Important Information card
            let info_rows: &[(Icon, &str, &str)] = if mode == TradeMode::Buy {
                &[
                    (Icon::Flash, "Instant Transfer", "Transfer funds instantly with no limits"),
                    (Icon::Cash, "Zero Fees", "No hidden charges or transaction fees"),
                    (Icon::Shield, "Secure", "256-bit encryption for maximum security"),
                    (Icon::Gift, "Rewards", "Earn rewards on every transaction"),
                ]
            } else {
                &[
                    (Icon::Flash, "Instant Transfer", "Receive funds instantly in your account"),
                    (Icon::TrendingUp, "Market Rate", "Get the best market rate for your Qwik"),
                    (Icon::Shield, "Secure", "256-bit encryption for maximum security"),
                    (Icon::Headset, "Support", "24/7 customer support available"),
                ]
            };
            egui::Frame::new().fill(Color32::from_rgba_unmultiplied(255, 255, 255, 20)).corner_radius(16.0).inner_margin(20.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(bold_text(if mode == TradeMode::Buy { "Benefits" } else { "Important Information" }, 16.0, Color32::WHITE));
                ui.add_space(12.0);
                for (ic, t, d) in info_rows {
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
                        ui.painter().circle_filled(ir.center(), 20.0, alpha(PURPLE, 51));
                        paint_icon(ui.painter(), *ic, ir.center(), 20.0, PURPLE);
                        ui.vertical(|ui| {
                            ui.label(bold_text(*t, 14.5, Color32::WHITE));
                            ui.label(RichText::new(*d).size(12.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 140)));
                        });
                    });
                    ui.add_space(12.0);
                }
            });
            ui.add_space(28.0 + bot_in);
        });
    });
}

fn sum_line(ui: &mut Ui, k: &str, v: &str, vc: Color32) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(k).size(14.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 178)));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(bold_text(v, 16.0, vc));
        });
    });
    ui.add_space(6.0);
}

/// Exact JS SendQwikScreen: #121212 bg, "Send QC", Available Balance card, icon-prefixed fields, blue #2196F3 Send button.
pub fn render_send_qwik(ui: &mut Ui, state: &mut AppState, _loader: &mut crate::image_loader::ImageLoader) {
    let full = ui.available_rect_before_wrap();
    ui.painter().rect_filled(full, CornerRadius::ZERO, BG);
    let hdr = crate::i18n::tr(state.data.selected_language).send_qc_header;
    let (back, _) = screen_header(ui, hdr, Color32::TRANSPARENT, Color32::WHITE, None, None);
    if back {
        state.haptic(HapticEvent::Light);
        state.close_overlay();
        return;
    }

    egui::Frame::new().inner_margin(20.0).show(ui, |ui| {
        egui::Frame::new().fill(Color32::from_rgba_unmultiplied(255, 255, 255, 20)).corner_radius(20.0).inner_margin(20.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("Available Balance").size(14.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 178)));
            ui.add_space(4.0);
            ui.label(bold_text(format!("{} QC", format_commas(state.data.qwik_balance.max(0) as u64)), 26.0, Color32::WHITE));
        });
        ui.add_space(22.0);

        ui.label(bold_text("Recipient's Wallet Address", 16.0, Color32::WHITE));
        ui.add_space(10.0);
        egui::Frame::new().fill(Color32::from_rgba_unmultiplied(255, 255, 255, 20)).corner_radius(16.0).inner_margin(12.0).show(ui, |ui| {
            ui.horizontal(|ui| {
                let (ir, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
                paint_icon(ui.painter(), Icon::Wallet, ir.center(), 22.0, Color32::from_rgba_unmultiplied(255, 255, 255, 128));
                let ra = ui.add(egui::TextEdit::singleline(&mut state.send_address).hint_text("Enter wallet address").frame(egui::Frame::NONE).text_color(Color32::WHITE).desired_width(f32::INFINITY));
                crate::ui::widgets::bind_native_input_raw(ui, &ra, &mut state.send_address, "send_address", "Enter wallet address", 0, "Done", true, BLUE);
            });
        });
        ui.add_space(20.0);

        ui.label(bold_text("Amount (QC)", 16.0, Color32::WHITE));
        ui.add_space(10.0);
        egui::Frame::new().fill(Color32::from_rgba_unmultiplied(255, 255, 255, 20)).corner_radius(16.0).inner_margin(12.0).show(ui, |ui| {
            ui.horizontal(|ui| {
                let (ir, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
                paint_icon(ui.painter(), Icon::Flash, ir.center(), 22.0, Color32::from_rgba_unmultiplied(255, 255, 255, 128));
                let r = ui.add(egui::TextEdit::singleline(&mut state.send_amount).hint_text("0.00").frame(egui::Frame::NONE).text_color(Color32::WHITE).desired_width(f32::INFINITY));
                crate::ui::widgets::bind_native_input_raw(ui, &r, &mut state.send_amount, "send_amount", "0.00", crate::platform::INPUT_NUMBER, "Done", true, BLUE);
                if r.changed() {
                    state.send_amount = state.send_amount.chars().filter(|c| c.is_ascii_digit() || *c == '.').take(10).collect();
                }
            });
        });
        ui.add_space(24.0);

        let (br, bresp) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::click());
        ui.painter().rect_filled(br, CornerRadius::same(16), BLUE);
        let galley = ui.painter().layout_no_wrap("Send".to_owned(), bold_font(18.0), Color32::WHITE);
        let tw = 22.0 + 10.0 + galley.size().x;
        let sx = br.center().x - tw * 0.5;
        paint_icon(ui.painter(), Icon::Flash, pos2(sx + 11.0, br.center().y), 22.0, Color32::WHITE);
        ui.painter().galley(pos2(sx + 32.0, br.center().y - galley.size().y * 0.5), galley, Color32::WHITE);
        if bresp.clicked() {
            match state.send_qwik() {
                Ok(amt) => {
                    state.haptic(HapticEvent::Success);
                    state.send_amount.clear();
                    state.send_address.clear();
                    state.success = Some(SuccessBanner {
                        title: "Transfer Complete!".to_owned(),
                        subtitle: format!("{amt} QC sent successfully"),
                        started_at: Instant::now(),
                        auto_close_overlay: true,
                    });
                }
                Err(e) => {
                    state.haptic(HapticEvent::Error);
                    state.show_toast("Error", e, true);
                }
            }
        }
    });
}

/// Exact JS TransactionHistoryScreen: #121212 bg, #1A1A1A header, purple group headings, cards with bottom Completed pill.
pub fn render_transaction_history(ui: &mut Ui, state: &mut AppState, _palette: &crate::theme::Palette) {
    let full = ui.available_rect_before_wrap();
    let bot_in = safe_bottom(ui);
    ui.painter().rect_filled(full, CornerRadius::ZERO, BG);
    let hdr = crate::i18n::tr(state.data.selected_language).tx_history_header;
    let (back, _) = screen_header(ui, hdr, Color32::from_rgb(26, 26, 26), Color32::WHITE, Some(Color32::from_rgba_unmultiplied(255, 255, 255, 26)), None);
    if back {
        state.haptic(HapticEvent::Light);
        state.close_overlay();
        return;
    }

    if state.data.qwik_transactions.is_empty() {
        ui.vertical_centered(|ui| {
            ui.add_space(120.0);
            let (ir, _) = ui.allocate_exact_size(vec2(56.0, 56.0), Sense::hover());
            paint_icon(ui.painter(), Icon::Receipt, ir.center(), 52.0, Color32::from_rgba_unmultiplied(255, 255, 255, 64));
            ui.add_space(12.0);
            ui.label(RichText::new("No Qwik transactions yet").size(16.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 153)));
        });
        return;
    }

    ScrollArea::vertical().id_salt("tx_hist_scroll").show(ui, |ui| {
        egui::Frame::new().inner_margin(20.0).show(ui, |ui| {
            let mut last_group = "";
            for tx in &state.data.qwik_transactions {
                let group = relative_group(tx.timestamp_secs);
                if group != last_group {
                    ui.add_space(8.0);
                    ui.label(bold_text(group, 18.0, PURPLE));
                    ui.add_space(10.0);
                    last_group = group;
                }
                let credit = tx.amount_delta > 0;
                let col = if credit { GREEN } else { ORANGE };
                let ic = if tx.description.starts_with("Purchase") {
                    Icon::Cart
                } else if credit {
                    Icon::ArrowDown
                } else {
                    Icon::ArrowUp
                };
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 13))
                    .corner_radius(16.0)
                    .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26)))
                    .inner_margin(18.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
                            ui.painter().circle_filled(ir.center(), 22.0, alpha(col, 51));
                            paint_icon(ui.painter(), ic, ir.center(), 22.0, col);
                            ui.vertical(|ui| {
                                ui.label(bold_text(&tx.description, 15.0, Color32::WHITE));
                                ui.label(RichText::new(relative_time(tx.timestamp_secs)).size(12.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 128)));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let txt = if credit { format!("+{} QC", tx.amount_delta.unsigned_abs()) } else { format!("-{} QC", tx.amount_delta.unsigned_abs()) };
                                ui.label(bold_text(txt, 17.0, col));
                            });
                        });
                        ui.add_space(10.0);
                        ui.painter().line_segment([pos2(ui.min_rect().left(), ui.cursor().top()), pos2(ui.min_rect().left() + ui.available_width(), ui.cursor().top())], Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26)));
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            let short = if tx.wallet_address.len() > 24 { format!("{}...", &tx.wallet_address[..24]) } else { tx.wallet_address.clone() };
                            ui.label(RichText::new(short).size(13.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 128)));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                egui::Frame::new().fill(alpha(GREEN, 51)).corner_radius(12.0).inner_margin(egui::Margin::symmetric(10, 4)).show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let (cr, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                                        paint_icon(ui.painter(), Icon::CheckCircle, cr.center(), 14.0, GREEN);
                                        ui.label(RichText::new("Completed").size(12.0).color(GREEN));
                                    });
                                });
                            });
                        });
                    });
                ui.add_space(12.0);
            }
            ui.add_space(20.0 + bot_in);
            let _ = Overlay::None;
        });
    });
}
