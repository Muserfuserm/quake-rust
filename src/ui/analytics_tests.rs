use std::time::Instant;

use egui::{Align2, Color32, CornerRadius, FontId, RichText, ScrollArea, Sense, Shape, Stroke, Ui, pos2, vec2};

use crate::data::constants::{BLOCKCHAIN_INSIGHTS, GEO_NODE_DISTRIBUTION, MARKET_STATS, TOKEN_DISTRIBUTION};
use crate::formatters::time_from_secs;
use crate::state::{AppState, GraphPeriod, GraphTab};
use crate::theme::alpha;
use crate::ui::icons::{Icon, paint_icon};
use crate::ui::widgets::{metric_tile, paint_radial_circle, paint_vertical_gradient, pill_button, screen_header};

const BG_TOP: Color32 = Color32::from_rgb(24, 16, 46);
const BG_BOTTOM: Color32 = Color32::from_rgb(13, 13, 18);
const PURPLE: Color32 = Color32::from_rgb(139, 92, 246);
const GREEN: Color32 = Color32::from_rgb(76, 175, 80);
const RED: Color32 = Color32::from_rgb(244, 67, 54);
const BLUE: Color32 = Color32::from_rgb(33, 150, 243);
const AMBER: Color32 = Color32::from_rgb(255, 193, 7);

pub fn render_qwik_graph(ui: &mut Ui, state: &mut AppState) {
    let rect = ui.available_rect_before_wrap();
    paint_vertical_gradient(ui.painter(), rect, BG_TOP, BG_BOTTOM);

    let (back, _) = screen_header(
        ui,
        "Qwik Analytics",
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
            .inner_margin(egui::Margin::symmetric(16, 10))
            .show(ui, |ui| {
                // Live price readout
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Qwik Coin (QC)").size(13.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 165)));
                        ui.label(RichText::new(format!("₹{:.4}", state.qwik_value)).size(28.0).strong().color(Color32::WHITE));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let up = state.qwik_change_pct >= 0.0;
                        let badge_c = if up { GREEN } else { RED };
                        egui::Frame::new()
                            .fill(alpha(badge_c, 45))
                            .corner_radius(14.0)
                            .inner_margin(egui::Margin::symmetric(12, 6))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(format!("{:+.2}%", state.qwik_change_pct))
                                        .size(13.0)
                                        .strong()
                                        .color(badge_c),
                                );
                            });
                    });
                });

                ui.add_space(12.0);
                // Tab bar
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
                    let w = (ui.available_width() - 16.0) / 3.0;
                    for (tab, label) in [
                        (GraphTab::Overview, "Overview"),
                        (GraphTab::Analytics, "Analytics"),
                        (GraphTab::Network, "Network"),
                    ] {
                        let active = state.graph_tab == tab;
                        let bg = if active { PURPLE } else { Color32::from_rgba_unmultiplied(255, 255, 255, 16) };
                        if pill_button(ui, w, 36.0, bg, Color32::WHITE, None, None, label, 18.0).clicked() {
                            state.graph_tab = tab;
                        }
                    }
                });

                ui.add_space(14.0);
                match state.graph_tab {
                    GraphTab::Overview => {
                        let series = state.graph_series();
                        let (min_v, max_v) = series.iter().fold((f64::MAX, f64::MIN), |(lo, hi), (v, _)| (lo.min(*v), hi.max(*v)));
                        let span = (max_v - min_v).max(0.0001);

                        // Interactive chart card
                        egui::Frame::new()
                            .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 12))
                            .corner_radius(16.0)
                            .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 22)))
                            .inner_margin(12.0)
                            .show(ui, |ui| {
                                let chart_w = ui.available_width();
                                let chart_h = 190.0;
                                let (cr, resp) = ui.allocate_exact_size(vec2(chart_w, chart_h), Sense::click_and_drag());
                                let painter = ui.painter();

                                // Grid lines
                                for step in 0..=4 {
                                    let y = cr.top() + 14.0 + (step as f32 / 4.0) * (chart_h - 32.0);
                                    painter.line_segment(
                                        [pos2(cr.left(), y), pos2(cr.right(), y)],
                                        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 18)),
                                    );
                                }

                                let pts: Vec<egui::Pos2> = series
                                    .iter()
                                    .enumerate()
                                    .map(|(i, (val, _))| {
                                        let fx = i as f32 / (series.len().saturating_sub(1)).max(1) as f32;
                                        let fy = ((*val - min_v) / span) as f32;
                                        pos2(
                                            cr.left() + fx * chart_w,
                                            cr.bottom() - 18.0 - fy * (chart_h - 36.0),
                                        )
                                    })
                                    .collect();

                                // Area fill under curve
                                if pts.len() >= 2 {
                                    let mut mesh = egui::Mesh::default();
                                    let base_y = cr.bottom() - 16.0;
                                    for i in 0..(pts.len() - 1) {
                                        let b = mesh.vertices.len() as u32;
                                        mesh.colored_vertex(pts[i], alpha(PURPLE, 78));
                                        mesh.colored_vertex(pts[i + 1], alpha(PURPLE, 78));
                                        mesh.colored_vertex(pos2(pts[i + 1].x, base_y), alpha(PURPLE, 4));
                                        mesh.colored_vertex(pos2(pts[i].x, base_y), alpha(PURPLE, 4));
                                        mesh.add_triangle(b, b + 1, b + 2);
                                        mesh.add_triangle(b, b + 2, b + 3);
                                    }
                                    painter.add(Shape::mesh(mesh));
                                    painter.add(Shape::line(pts.clone(), Stroke::new(2.4, PURPLE)));
                                }

                                // Hover / drag / tap inspection
                                if resp.hovered() || resp.dragged() || resp.clicked() {
                                    if let Some(pos) = resp.interact_pointer_pos() {
                                        let fx = ((pos.x - cr.left()) / chart_w).clamp(0.0, 1.0);
                                        let idx = (fx * (series.len().saturating_sub(1)) as f32).round() as usize;
                                        state.graph_selected_idx = Some(idx.min(series.len().saturating_sub(1)));
                                    }
                                }

                                if let Some(sel_i) = state.graph_selected_idx.filter(|i| *i < pts.len()) {
                                    let sp = pts[sel_i];
                                    let (sv, sts) = series[sel_i];
                                    painter.line_segment(
                                        [pos2(sp.x, cr.top() + 8.0), pos2(sp.x, cr.bottom() - 16.0)],
                                        Stroke::new(1.0, alpha(Color32::WHITE, 90)),
                                    );
                                    painter.circle_filled(sp, 5.0, Color32::WHITE);
                                    painter.circle_stroke(sp, 7.0, Stroke::new(2.0, PURPLE));
                                    painter.text(
                                        pos2(cr.center().x, cr.top() + 6.0),
                                        Align2::CENTER_TOP,
                                        format!("₹{sv:.5}  •  {}", time_from_secs(sts)),
                                        FontId::proportional(11.0),
                                        Color32::WHITE,
                                    );
                                }
                            });

                        ui.add_space(10.0);
                        // Period selector
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
                            let w = (ui.available_width() - 24.0) / 5.0;
                            for p in GraphPeriod::ALL {
                                let active = state.graph_period == p;
                                let bg = if active { alpha(PURPLE, 90) } else { Color32::from_rgba_unmultiplied(255, 255, 255, 14) };
                                if pill_button(ui, w, 32.0, bg, Color32::WHITE, if active { Some(PURPLE) } else { None }, None, p.label(), 16.0).clicked() {
                                    state.graph_period = p;
                                    state.graph_selected_idx = None;
                                }
                            }
                        });

                        ui.add_space(16.0);
                        ui.label(RichText::new("Market Statistics").size(16.0).strong().color(Color32::WHITE));
                        ui.add_space(8.0);
                        ui.columns(2, |cols| {
                            for (i, (k, v)) in MARKET_STATS.iter().enumerate() {
                                let c = &mut cols[i % 2];
                                egui::Frame::new()
                                    .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 12))
                                    .corner_radius(12.0)
                                    .inner_margin(10.0)
                                    .show(c, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(RichText::new(*k).size(11.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 155)));
                                        ui.label(RichText::new(*v).size(14.0).strong().color(Color32::WHITE));
                                    });
                                c.add_space(8.0);
                            }
                        });
                    }
                    GraphTab::Analytics => {
                        ui.label(RichText::new("Token Distribution").size(16.0).strong().color(Color32::WHITE));
                        ui.add_space(8.0);
                        let colors = [PURPLE, BLUE, GREEN, AMBER, Color32::from_rgb(255, 105, 180)];
                        bar_card(ui, TOKEN_DISTRIBUTION, &colors);
                        ui.add_space(16.0);
                        ui.label(RichText::new("Blockchain Metrics").size(16.0).strong().color(Color32::WHITE));
                        ui.add_space(8.0);
                        for (k, v) in BLOCKCHAIN_INSIGHTS {
                            kv_row(ui, k, v);
                        }
                    }
                    GraphTab::Network => {
                        ui.label(RichText::new("Geographic Node Distribution").size(16.0).strong().color(Color32::WHITE));
                        ui.add_space(8.0);
                        let colors = [BLUE, PURPLE, GREEN, AMBER, RED, Color32::from_rgb(0, 188, 212)];
                        bar_card(ui, GEO_NODE_DISTRIBUTION, &colors);
                        ui.add_space(14.0);
                        ui.columns(2, |cols| {
                            let w = cols[0].available_width();
                            metric_tile(&mut cols[0], w, Icon::Pulse, GREEN, "1,245", "Active Nodes", true);
                            cols[0].add_space(8.0);
                            metric_tile(&mut cols[0], w, Icon::Shield, BLUE, "98/100", "Security Score", true);
                            metric_tile(&mut cols[1], w, Icon::Timer, PURPLE, "<20ms", "Finality", true);
                            cols[1].add_space(8.0);
                            metric_tile(&mut cols[1], w, Icon::CheckCircle, GREEN, "99.9%", "Uptime", true);
                        });
                    }
                }
                ui.add_space(28.0);
            });
    });
}

fn bar_card(ui: &mut Ui, rows: &[(&str, u32)], colors: &[Color32]) {
    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 12))
        .corner_radius(16.0)
        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 20)))
        .inner_margin(14.0)
        .show(ui, |ui| {
            for (i, (label, pct)) in rows.iter().enumerate() {
                let c = colors[i % colors.len()];
                ui.horizontal(|ui| {
                    ui.label(RichText::new(*label).size(13.0).color(Color32::WHITE));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format!("{pct}%")).size(13.0).strong().color(c));
                    });
                });
                let (bar_r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 8.0), Sense::hover());
                ui.painter().rect_filled(bar_r, CornerRadius::same(4), Color32::from_rgba_unmultiplied(255, 255, 255, 22));
                let fill_r = egui::Rect::from_min_size(bar_r.min, vec2(bar_r.width() * (*pct as f32 / 100.0), 8.0));
                ui.painter().rect_filled(fill_r, CornerRadius::same(4), c);
                ui.add_space(10.0);
            }
        });
}

fn kv_row(ui: &mut Ui, k: &str, v: &str) {
    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 10))
        .corner_radius(10.0)
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(k).size(13.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 165)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(v).size(13.0).strong().color(Color32::WHITE));
                });
            });
        });
    ui.add_space(6.0);
}

pub fn render_verification_test(ui: &mut Ui, state: &mut AppState) {
    let rect = ui.available_rect_before_wrap();
    paint_vertical_gradient(ui.painter(), rect, BG_TOP, BG_BOTTOM);

    let (back, hist) = screen_header(
        ui,
        "Verification Speed Test",
        Color32::TRANSPARENT,
        Color32::WHITE,
        Some(Color32::from_rgba_unmultiplied(255, 255, 255, 20)),
        Some(Icon::Clock),
    );
    if back {
        state.close_overlay();
        return;
    }
    if hist {
        state.verif_show_history = !state.verif_show_history;
    }

    ScrollArea::vertical().show(ui, |ui| {
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(16, 12))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("Target Finality: < 20.0 ms")
                            .size(13.0)
                            .color(Color32::from_rgba_unmultiplied(255, 255, 255, 165)),
                    );
                    ui.add_space(18.0);
                    let (cr, resp) = ui.allocate_exact_size(vec2(170.0, 170.0), Sense::click());
                    let pulse = 0.5 + 0.5 * (ui.input(|i| i.time) as f32 * 2.4).sin();
                    let ring_color = match &state.verif_last_run {
                        Some(r) if r.success => GREEN,
                        Some(_) => RED,
                        None => PURPLE,
                    };
                    paint_radial_circle(
                        ui.painter(),
                        cr.center(),
                        82.0,
                        alpha(ring_color, 195),
                        alpha(ring_color, (45.0 + pulse * 30.0) as u8),
                    );
                    ui.painter().circle_stroke(cr.center(), 72.0, Stroke::new(2.0, alpha(Color32::WHITE, 90)));
                    let main_txt = state
                        .verif_last_run
                        .as_ref()
                        .map(|r| format!("{:.1} ms", r.total_ms))
                        .unwrap_or_else(|| "RUN".to_owned());
                    ui.painter().text(
                        pos2(cr.center().x, cr.center().y - 6.0),
                        Align2::CENTER_CENTER,
                        main_txt,
                        FontId::proportional(26.0),
                        Color32::WHITE,
                    );
                    ui.painter().text(
                        pos2(cr.center().x, cr.center().y + 20.0),
                        Align2::CENTER_CENTER,
                        "Tap to benchmark",
                        FontId::proportional(11.0),
                        Color32::from_rgba_unmultiplied(255, 255, 255, 210),
                    );
                    if resp.clicked() {
                        state.run_verification_test();
                    }
                });

                ui.add_space(20.0);
                if let Some(ref run) = state.verif_last_run {
                    let status = if run.success { "PASSED (<20ms)" } else { "SPIKE (>20ms)" };
                    let sc = if run.success { GREEN } else { AMBER };
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new(status).size(15.0).strong().color(sc));
                    });
                    ui.add_space(10.0);
                    ui.columns(3, |cols| {
                        let w = cols[0].available_width();
                        metric_tile(&mut cols[0], w, Icon::Flash, PURPLE, &format!("{:.2}ms", run.base_ms), "Verify", true);
                        metric_tile(&mut cols[1], w, Icon::Globe, BLUE, &format!("{:.2}ms", run.network_ms), "Network", true);
                        metric_tile(&mut cols[2], w, Icon::Timer, GREEN, &format!("{:.2}ms", run.processing_ms), "Commit", true);
                    });
                }

                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("Recent Runs ({})", state.verif_history.len()))
                            .size(15.0)
                            .strong()
                            .color(Color32::WHITE),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.link(if state.verif_show_history { "Compact" } else { "Expand" }).clicked() {
                            state.verif_show_history = !state.verif_show_history;
                        }
                    });
                });
                ui.add_space(8.0);
                let take_n = if state.verif_show_history { 25 } else { 5 };
                for run in state.verif_history.iter().take(take_n) {
                    let c = if run.success { GREEN } else { AMBER };
                    egui::Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 12))
                        .corner_radius(10.0)
                        .inner_margin(10.0)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(&run.time_label).size(12.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 155)));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(RichText::new(format!("{:.2} ms", run.total_ms)).size(13.0).strong().color(c));
                                });
                            });
                        });
                    ui.add_space(6.0);
                }
            });
    });
}

pub fn render_network_test(ui: &mut Ui, state: &mut AppState) {
    let rect = ui.available_rect_before_wrap();
    paint_vertical_gradient(ui.painter(), rect, BG_TOP, BG_BOTTOM);

    let (back, _) = screen_header(
        ui,
        "Network Status Check",
        Color32::TRANSPARENT,
        Color32::WHITE,
        Some(Color32::from_rgba_unmultiplied(255, 255, 255, 20)),
        None,
    );
    if back {
        state.close_overlay();
        return;
    }

    let running = state.net_test_running_since.is_some();
    if running {
        ui.ctx().request_repaint();
    }

    ui.vertical_centered(|ui| {
        ui.add_space(56.0);
        let (ir, _) = ui.allocate_exact_size(vec2(120.0, 120.0), Sense::hover());
        let (color, ic, headline, sub) = if running {
            (BLUE, Icon::Pulse, "Scanning Network...", "Checking validator quorum & RPC latency")
        } else {
            match state.net_test_result {
                Some(true) => (GREEN, Icon::CheckCircle, "Network Healthy", "All 1,245 nodes synced • 99.9% uptime"),
                Some(false) => (RED, Icon::Warning, "Degraded Latency", "1 validator cluster reported transient delay"),
                None => (PURPLE, Icon::Globe, "Ready to Diagnose", "Run a quick check across Qwik validator nodes"),
            }
        };
        paint_radial_circle(ui.painter(), ir.center(), 56.0, alpha(color, 110), alpha(color, 16));
        paint_icon(ui.painter(), ic, ir.center(), 44.0, color);

        ui.add_space(20.0);
        ui.label(RichText::new(headline).size(22.0).strong().color(Color32::WHITE));
        ui.add_space(6.0);
        ui.label(RichText::new(sub).size(13.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 165)));
        ui.add_space(28.0);

        let label = if running { "Checking..." } else { "Run Network Test" };
        if pill_button(ui, 220.0, 48.0, PURPLE, Color32::WHITE, None, Some(Icon::Pulse), label, 24.0).clicked() && !running {
            state.net_test_running_since = Some(Instant::now());
            state.net_test_result = None;
        }
    });
}
