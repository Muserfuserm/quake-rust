use egui::{Align2, Color32, CornerRadius, FontId, RichText, ScrollArea, Sense, Stroke, Ui, pos2, vec2};

use crate::data::constants::{
    BLOCKCHAIN_INSIGHTS, MARKET_STATS, QWIK_BENEFITS, QWIK_CONTACTS, TOKEN_UTILITIES,
};
use crate::formatters::format_commas;
use crate::i18n::tr;
use crate::image_loader::{ImageLoader, query_url};
use crate::state::{AppState, Overlay, TradeMode};
use crate::theme::alpha;
use crate::ui::icons::{Icon, paint_icon};
use crate::ui::widgets::{paint_cached_image, paint_vertical_gradient, pill_button};

pub fn render_qwik_wallet(ui: &mut Ui, state: &mut AppState, loader: &mut ImageLoader) {
    let s = tr(state.data.selected_language);
    let purple = Color32::from_rgb(139, 92, 246);
    let dark_bg = Color32::from_rgb(18, 18, 18);

    let full = ui.available_rect_before_wrap();
    ui.painter().rect_filled(full, CornerRadius::ZERO, dark_bg);
    paint_vertical_gradient(
        ui.painter(),
        egui::Rect::from_min_size(full.min, vec2(full.width(), 220.0)),
        purple,
        dark_bg,
    );

    let scroll_out = ScrollArea::vertical().id_salt("qwik_wallet_scroll").show(ui, |ui| {
        egui::Frame::new().inner_margin(16.0).show(ui, |ui| {
            // Balance Card
            egui::Frame::new()
                .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 20))
                .corner_radius(26.0)
                .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 28)))
                .inner_margin(20.0)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
                        ui.painter().rect_filled(ir, CornerRadius::same(14), alpha(purple, 42));
                        paint_icon(ui.painter(), Icon::Flash, ir.center(), 22.0, purple);
                        ui.label(RichText::new(s.qwik_balance).size(19.0).strong().color(Color32::WHITE));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(egui::Button::new(RichText::new("•••").color(Color32::WHITE)).fill(Color32::from_rgba_unmultiplied(255, 255, 255, 25)).corner_radius(10.0))
                                .clicked()
                            {
                                state.open_overlay(Overlay::QwikGraph);
                            }
                        });
                    });
                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format_commas(state.data.qwik_balance.max(0) as u64))
                                .size(44.0)
                                .strong()
                                .color(Color32::WHITE),
                        );
                        ui.label(RichText::new("QC").size(24.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 175)));
                    });
                    ui.horizontal(|ui| {
                        let fiat = (state.data.qwik_balance as f64) * state.qwik_value;
                        ui.label(
                            RichText::new(format!("~ ₹{fiat:.2}"))
                                .size(15.0)
                                .color(Color32::from_rgba_unmultiplied(255, 255, 255, 175)),
                        );
                        let is_pos = state.qwik_change_pct >= 0.0;
                        let ch_color = if is_pos { Color32::from_rgb(76, 175, 80) } else { Color32::from_rgb(255, 87, 34) };
                        let sign = if is_pos { "+" } else { "-" };
                        if ui
                            .add(
                                egui::Button::new(RichText::new(format!("{sign}{:.1}%", state.qwik_change_pct.abs())).color(ch_color).strong())
                                    .fill(alpha(ch_color, 40))
                                    .corner_radius(12.0),
                            )
                            .clicked()
                        {
                            state.open_overlay(Overlay::QwikGraph);
                        }
                    });
                    ui.add_space(18.0);
                    let bw = ((ui.available_width() - 10.0) * 0.5).max(100.0);
                    ui.horizontal(|ui| {
                        if pill_button(ui, bw, 46.0, purple, Color32::WHITE, None, Some(Icon::Plus), s.buy, 14.0).clicked() {
                            state.open_overlay(Overlay::TradeQwik(TradeMode::Buy));
                        }
                        if pill_button(
                            ui, bw, 46.0,
                            Color32::from_rgba_unmultiplied(255, 255, 255, 25), Color32::WHITE,
                            Some(Color32::from_rgba_unmultiplied(255, 255, 255, 50)),
                            Some(Icon::TrendingDown), s.sell, 14.0,
                        ).clicked() {
                            state.open_overlay(Overlay::TradeQwik(TradeMode::Sell));
                        }
                    });
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if pill_button(
                            ui, bw, 46.0,
                            Color32::from_rgba_unmultiplied(255, 255, 255, 25), Color32::WHITE,
                            Some(Color32::from_rgba_unmultiplied(255, 255, 255, 50)),
                            Some(Icon::ArrowUp), s.send, 14.0,
                        ).clicked() {
                            state.open_overlay(Overlay::SendQwik);
                        }
                        if pill_button(
                            ui, bw, 46.0,
                            Color32::from_rgba_unmultiplied(255, 255, 255, 25), Color32::WHITE,
                            Some(Color32::from_rgba_unmultiplied(255, 255, 255, 50)),
                            Some(Icon::ArrowDown), s.receive, 14.0,
                        ).clicked() {
                            state.show_toast("Receive QC", "Share your wallet ID to receive QC (coming soon).", false);
                        }
                    });
                });

            ui.add_space(16.0);

            // Contacts
            dark_card(ui, |ui| {
                ui.label(RichText::new("Contacts").size(17.5).strong().color(Color32::WHITE));
                ui.add_space(10.0);
                ScrollArea::horizontal().id_salt("contacts_strip").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for (username, query) in QWIK_CONTACTS {
                            let url = query_url(query, false);
                            let (slot, resp) = ui.allocate_exact_size(vec2(86.0, 86.0), Sense::click());
                            let av = egui::Rect::from_center_size(pos2(slot.center().x, slot.top() + 30.0), vec2(56.0, 56.0));
                            paint_cached_image(ui, loader, &url, av, 28.0, 255, 160, Color32::from_rgb(45, 45, 45));
                            ui.painter().circle_stroke(av.center(), 28.0, Stroke::new(2.0, purple));
                            ui.painter().text(
                                pos2(slot.center().x, slot.bottom() - 12.0),
                                Align2::CENTER_CENTER,
                                username,
                                FontId::proportional(11.5),
                                Color32::WHITE,
                            );
                            if resp.clicked() {
                                state.send_address = (*username).to_owned();
                                state.open_overlay(Overlay::SendQwik);
                            }
                        }
                    });
                });
            });

            ui.add_space(16.0);

            // Recent Activity
            dark_card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(s.recent_activity).size(17.5).strong().color(Color32::WHITE));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(RichText::new(s.see_all).size(12.5).color(purple))
                                    .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 24))
                                    .corner_radius(16.0),
                            )
                            .clicked()
                        {
                            state.open_overlay(Overlay::TransactionHistory);
                        }
                    });
                });
                ui.add_space(10.0);
                if state.data.qwik_transactions.is_empty() {
                    ui.label(
                        RichText::new("No Qwik activity yet. Buy, sell, or send QC to get started.")
                            .size(13.5)
                            .color(Color32::from_rgba_unmultiplied(255, 255, 255, 140)),
                    );
                } else {
                    for tx in state.data.qwik_transactions.iter().take(4) {
                        let credit = tx.amount_delta >= 0;
                        let tc = if credit { Color32::from_rgb(76, 175, 80) } else { Color32::from_rgb(255, 87, 34) };
                        let ic = if tx.description.starts_with("Purchase") {
                            Icon::Cart
                        } else if credit {
                            Icon::ArrowDown
                        } else {
                            Icon::ArrowUp
                        };
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(vec2(42.0, 42.0), Sense::hover());
                            ui.painter().circle_filled(ir.center(), 21.0, Color32::from_rgba_unmultiplied(255, 255, 255, 22));
                            paint_icon(ui.painter(), ic, ir.center(), 20.0, tc);
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&tx.description).strong().color(Color32::WHITE));
                                ui.label(RichText::new(&tx.date_label).size(11.5).color(Color32::from_rgba_unmultiplied(255, 255, 255, 130)));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let sign = if credit { "+" } else { "-" };
                                ui.label(RichText::new(format!("{sign}{} QC", format_commas(tx.amount_delta.unsigned_abs()))).strong().color(tc));
                            });
                        });
                        ui.add_space(10.0);
                    }
                }
            });

            ui.add_space(16.0);

            // Market Statistics (reconciled, 2-column wrapping cleanly)
            dark_outline_card(ui, |ui| {
                ui.label(RichText::new("Market Statistics").size(19.0).strong().color(Color32::WHITE));
                ui.add_space(10.0);
                let col_w = ((ui.available_width() - 10.0) * 0.5).max(120.0);
                for pair in MARKET_STATS.chunks(2) {
                    ui.horizontal(|ui| {
                        for (i, (label, value)) in pair.iter().enumerate() {
                            egui::Frame::new()
                                .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 14))
                                .corner_radius(12.0)
                                .inner_margin(10.0)
                                .show(ui, |ui| {
                                    ui.set_width((col_w - 20.0).max(80.0));
                                    ui.horizontal(|ui| {
                                        let (ir, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
                                        ui.painter().circle_filled(ir.center(), 17.0, Color32::from_rgba_unmultiplied(0, 0, 0, 60));
                                        paint_icon(ui.painter(), Icon::Analytics, ir.center(), 17.0, purple);
                                        ui.vertical(|ui| {
                                            ui.label(RichText::new(*label).size(11.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 160)));
                                            ui.label(RichText::new(*value).size(13.5).strong().color(Color32::WHITE));
                                        });
                                    });
                                });
                            if i == 0 {
                                ui.add_space(10.0);
                            }
                        }
                    });
                    ui.add_space(8.0);
                }
            });

            ui.add_space(16.0);

            // Blockchain Insights
            dark_outline_card(ui, |ui| {
                ui.horizontal(|ui| {
                    let (ir, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
                    paint_icon(ui.painter(), Icon::Pulse, ir.center(), 22.0, Color32::WHITE);
                    ui.label(RichText::new("Blockchain Insights").size(19.0).strong().color(Color32::WHITE));
                });
                ui.add_space(12.0);
                ui.columns(3, |cols| {
                    if quick_insight(&mut cols[0], Icon::Timer, purple, "<20ms", "Avg. Verification") {
                        state.open_overlay(Overlay::VerificationTest);
                    }
                    if quick_insight(&mut cols[1], Icon::CheckCircle, Color32::from_rgb(76, 175, 80), "Active", "Network Status") {
                        state.open_overlay(Overlay::NetworkTest);
                    }
                    quick_insight(&mut cols[2], Icon::Shield, Color32::from_rgb(255, 193, 7), "99.9%", "Uptime");
                });
                ui.add_space(12.0);
                for (label, value) in BLOCKCHAIN_INSIGHTS {
                    egui::Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 14))
                        .corner_radius(8.0)
                        .inner_margin(10.0)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(*label).size(13.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 180)));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(RichText::new(*value).size(13.0).strong().color(Color32::WHITE));
                                });
                            });
                        });
                    ui.add_space(6.0);
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Network Capacity").size(13.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 180)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new("82%").strong().color(Color32::WHITE));
                    });
                });
                let (track, _) = ui.allocate_exact_size(vec2(ui.available_width(), 7.0), Sense::hover());
                ui.painter().rect_filled(track, CornerRadius::same(4), Color32::from_rgba_unmultiplied(255, 255, 255, 28));
                let fill = egui::Rect::from_min_size(track.min, vec2(track.width() * 0.82, 7.0));
                ui.painter().rect_filled(fill, CornerRadius::same(4), Color32::from_rgb(76, 175, 80));
            });

            ui.add_space(16.0);

            // Token Utility
            dark_outline_card(ui, |ui| {
                ui.label(RichText::new("Token Utility").size(19.0).strong().color(Color32::WHITE));
                ui.add_space(10.0);
                let col_w = ((ui.available_width() - 10.0) * 0.5).max(120.0);
                let u_icons = [Icon::Pulse, Icon::Flash, Icon::Shield, Icon::Cash];
                for (ci, pair) in TOKEN_UTILITIES.chunks(2).enumerate() {
                    ui.horizontal(|ui| {
                        for (i, (t, d)) in pair.iter().enumerate() {
                            egui::Frame::new()
                                .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 14))
                                .corner_radius(12.0)
                                .inner_margin(12.0)
                                .show(ui, |ui| {
                                    ui.set_width((col_w - 24.0).max(80.0));
                                    let (ir, _) = ui.allocate_exact_size(vec2(42.0, 42.0), Sense::hover());
                                    ui.painter().circle_filled(ir.center(), 21.0, Color32::from_rgba_unmultiplied(0, 0, 0, 60));
                                    paint_icon(ui.painter(), u_icons[(ci * 2 + i) % 4], ir.center(), 22.0, purple);
                                    ui.add_space(6.0);
                                    ui.label(RichText::new(*t).strong().color(Color32::WHITE));
                                    ui.label(RichText::new(*d).size(12.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 160)));
                                });
                            if i == 0 {
                                ui.add_space(10.0);
                            }
                        }
                    });
                    ui.add_space(8.0);
                }
            });

            ui.add_space(16.0);

            // Benefits
            dark_outline_card(ui, |ui| {
                ui.label(RichText::new("Qwik Coin Benefits").size(19.0).strong().color(Color32::WHITE));
                ui.add_space(10.0);
                let b_icons = [Icon::Flash, Icon::Wallet, Icon::Pulse, Icon::Lock];
                for (i, (t, d)) in QWIK_BENEFITS.iter().enumerate() {
                    egui::Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 14))
                        .corner_radius(12.0)
                        .inner_margin(12.0)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (ir, _) = ui.allocate_exact_size(vec2(42.0, 42.0), Sense::hover());
                                ui.painter().circle_filled(ir.center(), 21.0, Color32::from_rgba_unmultiplied(18, 18, 18, 90));
                                paint_icon(ui.painter(), b_icons[i % 4], ir.center(), 22.0, purple);
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(*t).strong().color(Color32::WHITE));
                                    ui.label(RichText::new(*d).size(12.5).color(Color32::from_rgba_unmultiplied(255, 255, 255, 175)));
                                });
                            });
                        });
                    ui.add_space(8.0);
                }
            });

            ui.add_space(100.0);
        });
    });

    let cur_y = scroll_out.state.clamped_offset().y;
    let diff = cur_y - state.last_qwik_scroll_y;
    if cur_y <= 12.0 {
        state.bottom_bar_visible = true;
    } else if diff > 10.0 {
        state.bottom_bar_visible = false;
    } else if diff < -12.0 {
        state.bottom_bar_visible = true;
    }
    state.last_qwik_scroll_y = cur_y;
}

fn dark_card(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 20))
        .corner_radius(24.0)
        .inner_margin(18.0)
        .show(ui, add);
}

fn dark_outline_card(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 24))
        .corner_radius(20.0)
        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 45)))
        .inner_margin(18.0)
        .show(ui, add);
}

fn quick_insight(ui: &mut Ui, icon: Icon, color: Color32, val: &str, lbl: &str) -> bool {
    let mut clicked = false;
    ui.vertical_centered(|ui| {
        let (ir, resp) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::click());
        ui.painter().circle_filled(ir.center(), 22.0, alpha(color, 46));
        paint_icon(ui.painter(), icon, ir.center(), 22.0, color);
        if ui.label(RichText::new(val).size(15.5).strong().color(color)).clicked() || resp.clicked() {
            clicked = true;
        }
        ui.label(RichText::new(lbl).size(11.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 145)));
    });
    clicked
}
