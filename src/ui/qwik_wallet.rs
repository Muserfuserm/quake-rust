use egui::{Align2, Color32, CornerRadius, FontId, Rect, RichText, ScrollArea, Sense, Stroke, Ui, pos2, vec2};

use crate::data::constants::{
    BLOCKCHAIN_INSIGHTS, MARKET_STATS, QWIK_BENEFITS, QWIK_CONTACTS, TOKEN_UTILITIES,
};
use crate::formatters::format_commas;
use crate::i18n::tr;
use crate::image_loader::{ImageLoader, query_url};
use crate::state::{AppState, Overlay, TradeMode};
use crate::theme::alpha;
use crate::ui::icons::{Icon, paint_icon};
use crate::ui::widgets::{
    bold_font, bold_text, paint_cached_image, paint_diagonal_gradient, safe_bottom,
};

const PURPLE: Color32 = Color32::from_rgb(139, 92, 246);
const GREEN: Color32 = Color32::from_rgb(76, 175, 80);
const ORANGE: Color32 = Color32::from_rgb(255, 87, 34);
const AMBER: Color32 = Color32::from_rgb(255, 193, 7);

pub fn render_qwik_wallet(ui: &mut Ui, state: &mut AppState, loader: &mut ImageLoader) {
    let s = tr(state.data.selected_language);
    let bot_in = safe_bottom(ui);

    let scroll_out = ScrollArea::vertical().id_salt("qwik_scroll").show(ui, |ui| {
        egui::Frame::new().inner_margin(20.0).show(ui, |ui| {
            // Balance Card (exact RN glass card with diagonal blue/indigo/purple tint, radius 28)
            let bal_frame = egui::Frame::new()
                .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 20))
                .corner_radius(28.0)
                .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26)))
                .inner_margin(24.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    // Diagonal tint background
                    let card_r = ui.max_rect().expand(24.0);
                    paint_diagonal_gradient(
                        ui.painter(),
                        card_r,
                        Color32::from_rgba_unmultiplied(33, 150, 243, 38),
                        Color32::from_rgba_unmultiplied(63, 81, 181, 26),
                        Color32::from_rgba_unmultiplied(156, 39, 176, 13),
                        Color32::from_rgba_unmultiplied(63, 81, 181, 20),
                    );
                    let acfg = state.data.aurora_config.clone();
                    if state.aurora.is_active(&acfg, crate::animations::ids::GLOW_QWIK_CARD) {
                        let gw = state.aurora.ambient_wave(&acfg, crate::animations::ids::GLOW_QWIK_CARD, 3.2, 0.0);
                        crate::ui::widgets::paint_glow_border(ui.painter(), card_r, 28.0, Color32::from_rgb(0, 229, 195), gw * 0.9 * acfg.intensity.motion_scale().min(1.3));
                    }
                    let qcard_active = ui.rect_contains_pointer(card_r) && ui.input(|i| i.pointer.any_down() || i.pointer.hover_pos().is_some());
                    if let Some(ph) = state.aurora.per_card_shimmer(&acfg, crate::animations::ids::SHIMMER_CARD, 0x901C, qcard_active, 0.9) {
                        crate::ui::widgets::paint_shimmer_sweep(ui.painter(), card_r, 28.0, ph, 0.42 * acfg.intensity.motion_scale());
                    }

                    // Header row: flash badge + Qwik Balance + ellipsis btn
                    ui.horizontal(|ui| {
                        let (fr, _) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::hover());
                        ui.painter().rect_filled(fr, CornerRadius::same(16), Color32::from_rgba_unmultiplied(24, 12, 48, 86));
                        ui.painter().rect_stroke(fr, CornerRadius::same(16), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 42)), egui::StrokeKind::Inside);
                        paint_icon(ui.painter(), Icon::Flash, fr.center(), 24.0, Color32::from_rgb(233, 213, 255));
                        ui.add_space(6.0);
                        ui.label(bold_text(s.qwik_balance, 20.0, Color32::WHITE));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let (mr, mr_resp) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::click());
                            ui.painter().rect_filled(mr, CornerRadius::same(12), Color32::from_rgba_unmultiplied(255, 255, 255, 26));
                            paint_icon(ui.painter(), Icon::Ellipsis, mr.center(), 20.0, Color32::WHITE);
                            if mr_resp.clicked() {
                                state.haptic(crate::platform::HapticEvent::Light);
                                state.open_overlay(Overlay::QwikGraph);
                            }
                        });
                    });

                    ui.add_space(18.0);
                    ui.horizontal(|ui| {
                        ui.label(bold_text(format_commas(state.data.qwik_balance.max(0) as u64), 48.0, Color32::WHITE));
                        ui.label(RichText::new(" QC").size(26.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 178)));
                    });
                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                        let fiat = ((state.data.qwik_balance as f64) * state.qwik_value).max(0.0);
                        let fiat_whole = fiat.floor() as u64;
                        let fiat_frac = ((fiat - fiat.floor()) * 100.0).round() as u64;
                        ui.label(RichText::new(format!("~ ₹{}.{fiat_frac:02}", crate::formatters::format_inr_commas(fiat_whole))).size(16.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 178)));
                        ui.add_space(6.0);
                        let is_pos = state.qwik_change_pct >= 0.0;
                        let ch_c = if is_pos { GREEN } else { ORANGE };
                        let sign = if is_pos { "+" } else { "-" };
                        if ui
                            .add(
                                egui::Button::new(bold_text(format!("{sign}{:.1}%", state.qwik_change_pct.abs()), 13.0, ch_c))
                                    .fill(alpha(ch_c, 38))
                                    .corner_radius(12.0),
                            )
                            .clicked()
                        {
                            state.haptic(crate::platform::HapticEvent::Light);
                            state.open_overlay(Overlay::QwikGraph);
                        }
                    });

                    ui.add_space(22.0);
                    let is_dark = state.data.is_dark_theme;
                    let bw = ((ui.available_width() - 10.0) * 0.5).max(100.0);
                    let action_btn = |ui: &mut Ui, ic: Icon, label: &str, primary: bool| -> bool {
                        let (r, resp) = ui.allocate_exact_size(vec2(bw, 54.0), Sense::click());
                        if primary {
                            ui.painter().rect_filled(r.translate(vec2(0.0, 4.0)), CornerRadius::same(16), alpha(PURPLE, 70));
                            ui.painter().rect_filled(r, CornerRadius::same(16), PURPLE);
                        } else {
                            ui.painter().rect_filled(r, CornerRadius::same(16), Color32::from_rgba_unmultiplied(255, 255, 255, 26));
                            ui.painter().rect_stroke(r, CornerRadius::same(16), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 51)), egui::StrokeKind::Inside);
                        }
                        let galley = ui.painter().layout_no_wrap(label.to_owned(), bold_font(16.0), Color32::WHITE);
                        let total = 32.0 + 8.0 + galley.size().x;
                        let sx = r.center().x - total * 0.5;
                        let ir = Rect::from_center_size(pos2(sx + 16.0, r.center().y), vec2(32.0, 32.0));
                        ui.painter().rect_filled(ir, CornerRadius::same(12), Color32::from_rgba_unmultiplied(255, 255, 255, if is_dark { 38 } else { 56 }));
                        paint_icon(ui.painter(), ic, ir.center(), 18.0, Color32::WHITE);
                        ui.painter().galley(pos2(ir.right() + 8.0, r.center().y - galley.size().y * 0.5), galley, Color32::WHITE);
                        resp.clicked()
                    };

                    ui.horizontal(|ui| {
                        if action_btn(ui, Icon::Plus, s.buy, true) {
                            state.haptic(crate::platform::HapticEvent::Medium);
                            state.open_overlay(Overlay::TradeQwik(TradeMode::Buy));
                        }
                        ui.add_space(10.0);
                        if action_btn(ui, Icon::TrendingDown, s.sell, false) {
                            state.haptic(crate::platform::HapticEvent::Medium);
                            state.open_overlay(Overlay::TradeQwik(TradeMode::Sell));
                        }
                    });
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if action_btn(ui, Icon::ArrowUp, s.send, false) {
                            state.haptic(crate::platform::HapticEvent::Medium);
                            state.open_overlay(Overlay::SendQwik);
                        }
                        ui.add_space(10.0);
                        if action_btn(ui, Icon::ArrowDown, s.receive, false) {
                            state.haptic(crate::platform::HapticEvent::Light);
                            state.show_toast("Coming Soon", "Receive feature will be available soon!", false);
                        }
                    });
                });
            let _ = bal_frame;
            ui.add_space(20.0);

            // Contacts glassCard (radius 28, padding 24, 60x60 avatars with 2px purple border)
            glass_card(ui, |ui| {
                ui.label(bold_text(s.contacts, 18.0, Color32::WHITE));
                ui.add_space(14.0);
                ScrollArea::horizontal().id_salt("qwik_contacts").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = vec2(16.0, 0.0);
                        for (handle, img_q) in QWIK_CONTACTS {
                            let (cr, resp) = ui.allocate_exact_size(vec2(86.0, 88.0), Sense::click());
                            let av = Rect::from_center_size(pos2(cr.center().x, cr.top() + 30.0), vec2(60.0, 60.0));
                            paint_cached_image(ui, loader, &query_url(img_q, false), av, 30.0, 255, 160, Color32::from_rgba_unmultiplied(255, 255, 255, 26));
                            ui.painter().circle_stroke(av.center(), 30.0, Stroke::new(2.0, PURPLE));
                            ui.painter().text(pos2(cr.center().x, cr.bottom() - 10.0), Align2::CENTER_CENTER, handle, FontId::proportional(12.0), Color32::WHITE);
                            if resp.clicked() {
                                state.haptic(crate::platform::HapticEvent::Light);
                                state.send_address = (*handle).to_owned();
                                state.open_overlay(Overlay::SendQwik);
                            }
                        }
                    });
                });
            });
            ui.add_space(20.0);

            // Recent Activity glassCard
            glass_card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(bold_text(s.recent_activity, 18.0, Color32::WHITE));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(RichText::new(s.see_all).size(13.0).color(PURPLE))
                                    .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 26))
                                    .corner_radius(20.0),
                            )
                            .clicked()
                        {
                            state.haptic(crate::platform::HapticEvent::Light);
                            state.open_overlay(Overlay::TransactionHistory);
                        }
                    });
                });
                ui.add_space(12.0);
                if state.data.qwik_transactions.is_empty() {
                    ui.vertical_centered(|ui| {
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(crate::lang_packs::tx(state.data.selected_language, "No Qwik activity yet. Try buying, selling, or sending QC."))
                                .size(14.0)
                                .color(Color32::from_rgba_unmultiplied(255, 255, 255, 140)),
                        );
                        ui.add_space(8.0);
                    });
                } else {
                    let count = state.data.qwik_transactions.len().min(4);
                    for (i, tx) in state.data.qwik_transactions.iter().take(4).enumerate() {
                        let credit = tx.amount_delta > 0;
                        let col = if credit { GREEN } else { ORANGE };
                        let ic = if tx.description.starts_with("Purchase") {
                            Icon::Cart
                        } else if credit {
                            Icon::ArrowDown
                        } else {
                            Icon::ArrowUp
                        };
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::hover());
                            ui.painter().circle_filled(ir.center(), 24.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26));
                            paint_icon(ui.painter(), ic, ir.center(), 22.0, col);
                            ui.add_space(4.0);
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&tx.description).size(15.0).color(Color32::WHITE));
                                ui.label(RichText::new(&tx.date_label).size(12.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 128)));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let txt = if credit {
                                    format!("+{} QC", tx.amount_delta.unsigned_abs())
                                } else {
                                    format!("-{} QC", tx.amount_delta.unsigned_abs())
                                };
                                ui.label(bold_text(txt, 15.0, col));
                            });
                        });
                        if i + 1 < count {
                            ui.add_space(8.0);
                            ui.painter().line_segment(
                                [pos2(ui.min_rect().left(), ui.cursor().top()), pos2(ui.min_rect().left() + ui.available_width(), ui.cursor().top())],
                                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26)),
                            );
                            ui.add_space(8.0);
                        }
                    }
                }
            });
            ui.add_space(20.0);

            // Market Statistics outlineCard with DISTINCT per-metric Ionicons!
            let stat_icons = [
                Icon::TrendingUp,
                Icon::Analytics,
                Icon::Sync,
                Icon::Infinity,
                Icon::Trophy,
                Icon::People,
                Icon::Compare,
                Icon::Water,
                Icon::Podium,
                Icon::StatsChart,
                Icon::Analytics,
                Icon::PieChart,
            ];
            outline_card(ui, |ui| {
                ui.label(bold_text("Market Statistics", 20.0, Color32::WHITE));
                ui.add_space(14.0);
                let col_w = ((ui.available_width() - 10.0) * 0.5).max(120.0);
                for pair in (0..MARKET_STATS.len()).step_by(2) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                        for off in 0..2 {
                            let idx = pair + off;
                            if let Some(&(lbl, val)) = MARKET_STATS.get(idx) {
                                egui::Frame::new()
                                    .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 13))
                                    .corner_radius(12.0)
                                    .inner_margin(12.0)
                                    .show(ui, |ui| {
                                        ui.set_width((col_w - 24.0).max(80.0));
                                        ui.horizontal(|ui| {
                                            let (ir, _) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::hover());
                                            ui.painter().circle_filled(ir.center(), 19.0, Color32::from_rgba_unmultiplied(0, 0, 0, 51));
                                            paint_icon(ui.painter(), stat_icons[idx % stat_icons.len()], ir.center(), 20.0, PURPLE);
                                            ui.vertical(|ui| {
                                                ui.label(RichText::new(lbl).size(11.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 153)));
                                                ui.label(bold_text(val, 14.0, Color32::WHITE));
                                            });
                                        });
                                    });
                            }
                        }
                    });
                    ui.add_space(10.0);
                }
            });
            ui.add_space(20.0);

            // Blockchain Insights outlineCard
            let insight_icons = [
                Icon::Cash,
                Icon::Document,
                Icon::Cube,
                Icon::Speedometer,
                Icon::GitNetwork,
                Icon::Key,
                Icon::Shield,
                Icon::Code,
            ];
            outline_card(ui, |ui| {
                ui.horizontal(|ui| {
                    let (pr, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
                    paint_icon(ui.painter(), Icon::Pulse, pr.center(), 24.0, Color32::WHITE);
                    ui.label(bold_text("Blockchain Insights", 20.0, Color32::WHITE));
                });
                ui.add_space(14.0);

                // 3-column quick row with vertical separators
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 13))
                    .corner_radius(12.0)
                    .inner_margin(15.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let item_w = ((ui.available_width() - 16.0) / 3.0).max(70.0);
                        ui.horizontal(|ui| {
                            if quick_insight_item(ui, item_w, Icon::Timer, PURPLE, "<20ms", "Avg. Verification") {
                                state.haptic(crate::platform::HapticEvent::Light);
                                state.open_overlay(Overlay::VerificationTest);
                            }
                            v_sep(ui, 78.0);
                            if quick_insight_item(ui, item_w, Icon::CloudDone, GREEN, "Active", "Network Status") {
                                state.haptic(crate::platform::HapticEvent::Light);
                                state.open_overlay(Overlay::NetworkTest);
                            }
                            v_sep(ui, 78.0);
                            quick_insight_item(ui, item_w, Icon::Shield, AMBER, "99.9%", "Uptime");
                        });
                    });
                ui.add_space(12.0);

                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 13))
                    .corner_radius(12.0)
                    .inner_margin(14.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        for (i, (k, v)) in BLOCKCHAIN_INSIGHTS.iter().enumerate() {
                            egui::Frame::new()
                                .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 13))
                                .corner_radius(8.0)
                                .inner_margin(10.0)
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        let (ir, _) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::hover());
                                        ui.painter().circle_filled(ir.center(), 16.0, Color32::from_rgba_unmultiplied(0, 0, 0, 51));
                                        paint_icon(ui.painter(), insight_icons[i % insight_icons.len()], ir.center(), 18.0, PURPLE);
                                        ui.label(RichText::new(*k).size(13.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 178)));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            ui.label(bold_text(*v, 13.0, Color32::WHITE));
                                        });
                                    });
                                });
                            ui.add_space(8.0);
                        }

                        // Network Capacity 82% bar
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::hover());
                            ui.painter().circle_filled(ir.center(), 16.0, alpha(GREEN, 51));
                            paint_icon(ui.painter(), Icon::Analytics, ir.center(), 18.0, GREEN);
                            ui.label(RichText::new("Network Capacity").size(13.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 178)));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(bold_text("82%", 13.0, Color32::WHITE));
                            });
                        });
                        ui.add_space(6.0);
                        let (tr_r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
                        ui.painter().rect_filled(tr_r, CornerRadius::same(3), Color32::from_rgba_unmultiplied(255, 255, 255, 26));
                        ui.painter().rect_filled(Rect::from_min_size(tr_r.min, vec2(tr_r.width() * 0.82, 6.0)), CornerRadius::same(3), GREEN);
                        ui.add_space(10.0);

                        // Active Validators row
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::hover());
                            ui.painter().circle_filled(ir.center(), 16.0, Color32::from_rgba_unmultiplied(0, 0, 0, 51));
                            paint_icon(ui.painter(), Icon::People, ir.center(), 18.0, PURPLE);
                            ui.label(RichText::new("Active Validators").size(13.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 178)));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(bold_text("1,024", 13.0, Color32::WHITE));
                            });
                        });
                    });
            });
            ui.add_space(20.0);

            // Token Utility outlineCard
            let u_icons = [Icon::RefreshCircle, Icon::Flash, Icon::Shield, Icon::Cash];
            outline_card(ui, |ui| {
                ui.label(bold_text("Token Utility", 20.0, Color32::WHITE));
                ui.add_space(14.0);
                let col_w = ((ui.available_width() - 12.0) * 0.5).max(120.0);
                for pair in (0..TOKEN_UTILITIES.len()).step_by(2) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = vec2(12.0, 0.0);
                        for off in 0..2 {
                            let idx = pair + off;
                            if let Some(&(title, desc)) = TOKEN_UTILITIES.get(idx) {
                                egui::Frame::new()
                                    .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 13))
                                    .corner_radius(12.0)
                                    .inner_margin(15.0)
                                    .show(ui, |ui| {
                                        ui.set_width((col_w - 30.0).max(80.0));
                                        ui.vertical(|ui| {
                                            let (ir, _) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::hover());
                                            ui.painter().circle_filled(ir.center(), 24.0, Color32::from_rgba_unmultiplied(0, 0, 0, 51));
                                            paint_icon(ui.painter(), u_icons[idx % u_icons.len()], ir.center(), 24.0, PURPLE);
                                            ui.add_space(10.0);
                                            ui.label(bold_text(crate::lang_packs::tx(state.data.selected_language, title), 15.0, Color32::WHITE));
                                            ui.add_space(4.0);
                                            ui.label(RichText::new(desc).size(13.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 153)));
                                        });
                                    });
                            }
                        }
                    });
                    ui.add_space(12.0);
                }
            });
            ui.add_space(20.0);

            // Qwik Coin Benefits outlineCard
            let b_icons = [Icon::Flash, Icon::Wallet, Icon::TrendingUp, Icon::Lock];
            outline_card(ui, |ui| {
                ui.label(bold_text("Qwik Coin Benefits", 20.0, Color32::WHITE));
                ui.add_space(14.0);
                for (i, (title, desc)) in QWIK_BENEFITS.iter().enumerate() {
                    egui::Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 13))
                        .corner_radius(12.0)
                        .inner_margin(15.0)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let (ir, _) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::hover());
                                ui.painter().circle_filled(ir.center(), 24.0, Color32::from_rgba_unmultiplied(18, 18, 18, 76));
                                paint_icon(ui.painter(), b_icons[i % b_icons.len()], ir.center(), 24.0, PURPLE);
                                ui.add_space(4.0);
                                ui.vertical(|ui| {
                                    ui.label(bold_text(*title, 15.0, Color32::WHITE));
                                    ui.label(RichText::new(*desc).size(13.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 178)));
                                });
                            });
                        });
                    ui.add_space(12.0);
                }
            });
            ui.add_space(100.0 + bot_in);
        });
    });

    let cur_y = scroll_out.state.clamped_offset().y;
    let diff = cur_y - state.last_qwik_scroll_y;
    if cur_y <= 10.0 {
        state.bottom_bar_visible = true;
    } else if diff > 10.0 {
        state.bottom_bar_visible = false;
    } else if diff < -18.0 {
        state.bottom_bar_visible = true;
    }
    state.last_qwik_scroll_y = cur_y;
}

fn glass_card(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 20))
        .corner_radius(28.0)
        .inner_margin(24.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui);
        });
}

fn outline_card(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 26))
        .corner_radius(20.0)
        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 51)))
        .inner_margin(20.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui);
        });
}

fn quick_insight_item(ui: &mut Ui, w: f32, ic: Icon, color: Color32, val: &str, lbl: &str) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(w, 84.0), Sense::click());
    let cc = pos2(r.center().x, r.top() + 24.0);
    ui.painter().circle_filled(cc, 22.0, alpha(color, 51));
    paint_icon(ui.painter(), ic, cc, 24.0, color);
    ui.painter().text(pos2(r.center().x, r.top() + 58.0), Align2::CENTER_CENTER, val, bold_font(17.0), color);
    ui.painter().text(pos2(r.center().x, r.top() + 76.0), Align2::CENTER_CENTER, lbl, FontId::proportional(11.0), Color32::from_rgba_unmultiplied(255, 255, 255, 140));
    resp.clicked()
}

fn v_sep(ui: &mut Ui, h: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(1.0, h), Sense::hover());
    ui.painter().line_segment([pos2(r.center().x, r.top()), pos2(r.center().x, r.bottom())], Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26)));
}
