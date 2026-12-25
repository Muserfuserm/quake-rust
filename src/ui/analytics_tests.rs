use std::time::Instant;

use egui::{Align2, Color32, CornerRadius, FontId, Rect, RichText, ScrollArea, Sense, Shape, Stroke, Ui, pos2, vec2};

use crate::data::constants::{GEO_NODE_DISTRIBUTION, TOKEN_DISTRIBUTION};
use crate::formatters::time_from_secs;
use crate::platform::HapticEvent;
use crate::state::{AppState, GraphPeriod, GraphTab};
use crate::theme::alpha;
use crate::ui::icons::{Icon, paint_icon};
use crate::ui::widgets::{
    bold_font, bold_text, paint_radial_circle, paint_vertical_gradient_3, safe_bottom, safe_top,
    screen_header,
};

const BG_GRAPH: Color32 = Color32::from_rgb(10, 10, 10);
const BG_DARK: Color32 = Color32::from_rgb(18, 18, 18);
const PURPLE: Color32 = Color32::from_rgb(139, 92, 246);
const GREEN: Color32 = Color32::from_rgb(76, 175, 80);
const ORANGE: Color32 = Color32::from_rgb(255, 87, 34);
const BLUE: Color32 = Color32::from_rgb(33, 150, 243);
const AMBER: Color32 = Color32::from_rgb(255, 152, 0);
const PINK: Color32 = Color32::from_rgb(236, 72, 153);
const CYAN: Color32 = Color32::from_rgb(0, 188, 212);

/// Exact JS QwikGraphScreen: #0A0A0A bg, rounded-bottom headerPanel, Overview/Analytics/Network tabs.
pub fn render_qwik_graph(ui: &mut Ui, state: &mut AppState) {
    let full = ui.available_rect_before_wrap();
    let top_in = safe_top(ui);
    let bot_in = safe_bottom(ui);
    ui.painter().rect_filled(full, CornerRadius::ZERO, BG_GRAPH);

    // Header panel with rounded bottom corners cleared below status bar
    let (hdr_panel, _) = ui.allocate_exact_size(vec2(full.width(), top_in + 126.0), Sense::hover());
    ui.painter().rect_filled(
        hdr_panel,
        CornerRadius { nw: 0, ne: 0, sw: 28, se: 28 },
        Color32::from_rgba_unmultiplied(255, 255, 255, 10),
    );
    let hdr_row_y = hdr_panel.top() + top_in + 36.0;
    let back_r = Rect::from_center_size(pos2(hdr_panel.left() + 36.0, hdr_row_y), vec2(44.0, 44.0));
    ui.painter().circle_filled(back_r.center(), 20.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26));
    paint_icon(ui.painter(), Icon::Back, back_r.center(), 22.0, Color32::WHITE);
    if ui.interact(back_r, ui.scope_id().with("qg_back"), Sense::click()).clicked() {
        state.haptic(HapticEvent::Light);
        state.close_overlay();
        return;
    }
    ui.painter().text(pos2(hdr_panel.center().x, hdr_row_y), Align2::CENTER_CENTER, "Qwik Analytics", bold_font(22.0), Color32::WHITE);

    let sh_r = Rect::from_center_size(pos2(hdr_panel.right() - 36.0, hdr_row_y), vec2(44.0, 44.0));
    ui.painter().circle_filled(sh_r.center(), 20.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26));
    paint_icon(ui.painter(), Icon::Share, sh_r.center(), 20.0, Color32::WHITE);
    if ui.interact(sh_r, ui.scope_id().with("qg_share"), Sense::click()).clicked() {
        state.haptic(HapticEvent::Light);
        ui.ctx().copy_text(format!("Qwik Coin (QC) live price: ₹{:.5}", state.qwik_value));
        state.show_toast("Copied", "Qwik price copied to clipboard.", false);
    }

    // Tab bar inside header panel
    let tb_r = Rect::from_min_max(pos2(hdr_panel.left() + 20.0, hdr_panel.bottom() - 56.0), pos2(hdr_panel.right() - 20.0, hdr_panel.bottom() - 12.0));
    ui.painter().rect_filled(tb_r, CornerRadius::same(18), Color32::from_rgba_unmultiplied(255, 255, 255, 13));
    let tw = (tb_r.width() - 8.0) / 3.0;
    for (i, (tab, lbl)) in [
        (GraphTab::Overview, "Overview"),
        (GraphTab::Analytics, "Analytics"),
        (GraphTab::Network, "Network"),
    ]
    .into_iter()
    .enumerate()
    {
        let active = state.graph_tab == tab;
        let pr = Rect::from_min_size(pos2(tb_r.left() + 4.0 + i as f32 * tw, tb_r.top() + 4.0), vec2(tw, tb_r.height() - 8.0));
        if active {
            ui.painter().rect_filled(pr, CornerRadius::same(14), PURPLE);
        }
        ui.painter().text(
            pr.center(),
            Align2::CENTER_CENTER,
            lbl,
            if active { bold_font(14.0) } else { FontId::proportional(14.0) },
            if active { Color32::WHITE } else { Color32::from_rgba_unmultiplied(255, 255, 255, 153) },
        );
        if ui.interact(pr, ui.scope_id().with(("qgt", i)), Sense::click()).clicked() {
            state.haptic(HapticEvent::Selection);
            state.graph_tab = tab;
        }
    }

    ScrollArea::vertical().id_salt("qg_scroll").show(ui, |ui| {
        egui::Frame::new().inner_margin(18.0).show(ui, |ui| {
            // Chart card shown in Overview & Analytics
            if matches!(state.graph_tab, GraphTab::Overview | GraphTab::Analytics) {
                let series = state.graph_series();
                let sel_pt = state.graph_selected_idx.and_then(|i| series.get(i).copied());
                let disp_price = sel_pt.map(|(v, _)| v).unwrap_or(state.qwik_value);

                graph_card(ui, |ui| {
                    ui.label(RichText::new("Current Price").size(13.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 178)));
                    ui.label(bold_text(format!("₹{disp_price:.5}"), 32.0, Color32::WHITE));
                    let sub = sel_pt
                        .map(|(_, ts)| time_from_secs(ts))
                        .unwrap_or_else(|| "Tap any point on the chart to inspect".to_owned());
                    ui.label(RichText::new(sub).size(12.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 115)));
                    ui.add_space(12.0);

                    ScrollArea::horizontal().id_salt("qg_periods").show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                            for p in GraphPeriod::ALL {
                                let active = state.graph_period == p;
                                if ui
                                    .add(
                                        egui::Button::new(if active { bold_text(p.label(), 13.0, Color32::WHITE) } else { RichText::new(p.label()).size(13.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 178)) })
                                            .fill(if active { PURPLE } else { Color32::from_rgba_unmultiplied(255, 255, 255, 26) })
                                            .corner_radius(20.0)
                                            .min_size(vec2(54.0, 34.0)),
                                    )
                                    .clicked()
                                {
                                    state.haptic(HapticEvent::Selection);
                                    state.graph_period = p;
                                    state.graph_selected_idx = None;
                                }
                            }
                        });
                    });
                    ui.add_space(14.0);

                    // SVG-exact chart with horizontal + vertical grid lines
                    let chart_w = ui.available_width();
                    let chart_h = 220.0;
                    let (cr, resp) = ui.allocate_exact_size(vec2(chart_w, chart_h), Sense::click_and_drag());
                    let painter = ui.painter();
                    for i in 1..=6 {
                        let y = cr.top() + (i as f32 / 7.0) * chart_h;
                        painter.line_segment([pos2(cr.left(), y), pos2(cr.right(), y)], Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 20)));
                    }
                    for i in 1..=5 {
                        let x = cr.left() + (i as f32 / 6.0) * chart_w;
                        painter.line_segment([pos2(x, cr.top()), pos2(x, cr.bottom())], Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 20)));
                    }

                    let (min_v, max_v) = series.iter().fold((f64::MAX, f64::MIN), |(lo, hi), (v, _)| (lo.min(*v), hi.max(*v)));
                    let min_p = min_v - 0.00004;
                    let span = ((max_v + 0.00004) - min_p).max(0.0001);
                    let pts: Vec<egui::Pos2> = series
                        .iter()
                        .enumerate()
                        .map(|(i, (val, _))| {
                            let fx = i as f32 / series.len().saturating_sub(1).max(1) as f32;
                            let fy = ((*val - min_p) / span) as f32;
                            pos2(cr.left() + fx * chart_w, cr.bottom() - 12.0 - fy * (chart_h - 24.0))
                        })
                        .collect();

                    if pts.len() >= 2 {
                        let mut mesh = egui::Mesh::default();
                        for i in 0..(pts.len() - 1) {
                            let b = mesh.vertices.len() as u32;
                            mesh.colored_vertex(pts[i], alpha(PURPLE, 96));
                            mesh.colored_vertex(pts[i + 1], alpha(PURPLE, 96));
                            mesh.colored_vertex(pos2(pts[i + 1].x, cr.bottom()), Color32::TRANSPARENT);
                            mesh.colored_vertex(pos2(pts[i].x, cr.bottom()), Color32::TRANSPARENT);
                            mesh.add_triangle(b, b + 1, b + 2);
                            mesh.add_triangle(b, b + 2, b + 3);
                        }
                        painter.add(Shape::mesh(mesh));
                        painter.add(Shape::line(pts.clone(), Stroke::new(2.5, PURPLE)));
                    }

                    if (resp.clicked() || resp.dragged() || resp.hovered()) && resp.interact_pointer_pos().is_some() {
                        if let Some(pos) = resp.interact_pointer_pos() {
                            let fx = ((pos.x - cr.left()) / chart_w).clamp(0.0, 1.0);
                            let new_idx = (fx * (series.len().saturating_sub(1)) as f32).round() as usize;
                            if (resp.clicked() || resp.dragged()) && state.graph_selected_idx != Some(new_idx) {
                                state.haptic(HapticEvent::Tick);
                            }
                            state.graph_selected_idx = Some(new_idx);
                        }
                    }
                    if let Some(si) = state.graph_selected_idx.filter(|i| *i < pts.len()) {
                        let sp = pts[si];
                        painter.line_segment([pos2(sp.x, cr.top()), pos2(sp.x, cr.bottom())], Stroke::new(1.0, alpha(PURPLE, 128)));
                        painter.circle_filled(sp, 6.0, PURPLE);
                        painter.circle_stroke(sp, 6.0, Stroke::new(2.0, Color32::WHITE));
                    }

                    ui.add_space(16.0);
                    // 4-column miniRow summary
                    egui::Frame::new().fill(Color32::from_rgba_unmultiplied(255, 255, 255, 13)).corner_radius(14.0).inner_margin(12.0).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let mw = ui.available_width() / 4.0;
                        ui.horizontal(|ui| {
                            for (lbl, val) in [("Volume 24h", "₹1.2M"), ("Market Cap", "₹125M"), ("Volatility", "3.2%"), ("Holders", "52,345")] {
                                ui.allocate_ui(vec2(mw, 36.0), |ui| {
                                    ui.vertical_centered(|ui| {
                                        ui.label(RichText::new(lbl).size(10.5).color(Color32::from_rgba_unmultiplied(255, 255, 255, 128)));
                                        ui.label(bold_text(val, 13.0, Color32::WHITE));
                                    });
                                });
                            }
                        });
                    });
                });
                ui.add_space(15.0);

                // Advanced Market Insights
                graph_card(ui, |ui| {
                    ui.label(bold_text("Advanced Market Insights", 18.0, Color32::WHITE));
                    ui.add_space(12.0);
                    for (ic, lbl, val, col) in [
                        (Icon::SwapHorizontal, "Trading Pairs", "18", BLUE),
                        (Icon::Cash, "Avg Transaction Size", "₹1,250", GREEN),
                        (Icon::Podium, "Circulating Supply", "125M QC", AMBER),
                        (Icon::Trophy, "All-Time High", "₹1.00", Color32::from_rgb(156, 39, 176)),
                    ] {
                        egui::Frame::new().fill(Color32::from_rgba_unmultiplied(255, 255, 255, 13)).corner_radius(12.0).inner_margin(12.0).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let (ir, _) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::hover());
                                ui.painter().circle_filled(ir.center(), 19.0, alpha(col, 34));
                                paint_icon(ui.painter(), ic, ir.center(), 19.0, col);
                                ui.label(RichText::new(lbl).size(14.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 178)));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(bold_text(val, 14.0, Color32::WHITE));
                                });
                            });
                        });
                        ui.add_space(8.0);
                    }
                });
                ui.add_space(15.0);
            }

            if state.graph_tab == GraphTab::Analytics {
                let colors = [PURPLE, BLUE, GREEN, AMBER, PINK];
                graph_bar_card(ui, "Token Distribution", TOKEN_DISTRIBUTION, &colors);
                ui.add_space(15.0);
            }

            if matches!(state.graph_tab, GraphTab::Overview | GraphTab::Network) {
                graph_card(ui, |ui| {
                    ui.label(bold_text("Network Statistics", 18.0, Color32::WHITE));
                    ui.add_space(8.0);
                    let mut lines = vec![
                        ("Network Status", "Operational", GREEN),
                        ("Response Time", "12ms", Color32::WHITE),
                        ("Packet Loss", "0.001%", Color32::WHITE),
                        ("Node Count", "1,245", Color32::WHITE),
                        ("Network Load", "42%", Color32::WHITE),
                    ];
                    if state.graph_tab == GraphTab::Network {
                        lines.extend([
                            ("Block Time", "3s", Color32::WHITE),
                            (crate::lang_packs::tx(state.data.selected_language, "Uptime"), "99.99%", GREEN),
                            ("Consensus", "Proof of Stake (PoS)", Color32::WHITE),
                            ("Hash Rate", "128.5 TH/s", Color32::WHITE),
                            ("Validators", "1,024", Color32::WHITE),
                        ]);
                    }
                    let len = lines.len();
                    for (i, (k, v, c)) in lines.into_iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(k).size(14.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 178)));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(bold_text(v, 14.0, c));
                            });
                        });
                        if i + 1 < len {
                            ui.add_space(8.0);
                            ui.painter().line_segment([pos2(ui.min_rect().left(), ui.cursor().top()), pos2(ui.min_rect().left() + ui.available_width(), ui.cursor().top())], Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26)));
                            ui.add_space(8.0);
                        }
                    }
                });
                ui.add_space(15.0);
            }

            if state.graph_tab == GraphTab::Network {
                let colors = [PURPLE, BLUE, GREEN, AMBER, PINK, CYAN];
                graph_bar_card(ui, "Geographic Node Distribution", GEO_NODE_DISTRIBUTION, &colors);
            }
            ui.add_space(28.0 + bot_in);
        });
    });
}

fn graph_card(ui: &mut Ui, body: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 13))
        .corner_radius(20.0)
        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26)))
        .inner_margin(18.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            body(ui);
        });
}

fn graph_bar_card(ui: &mut Ui, title: &str, rows: &[(&str, u32)], colors: &[Color32]) {
    graph_card(ui, |ui| {
        ui.label(bold_text(title, 18.0, Color32::WHITE));
        ui.add_space(12.0);
        for (i, (lbl, pct)) in rows.iter().enumerate() {
            let c = colors[i % colors.len()];
            ui.horizontal(|ui| {
                ui.label(RichText::new(*lbl).size(14.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 178)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(bold_text(format!("{pct}%"), 14.0, Color32::WHITE));
                });
            });
            ui.add_space(4.0);
            let (tr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 8.0), Sense::hover());
            ui.painter().rect_filled(tr, CornerRadius::same(4), Color32::from_rgba_unmultiplied(255, 255, 255, 26));
            ui.painter().rect_filled(Rect::from_min_size(tr.min, vec2(tr.width() * (*pct as f32 / 100.0), 8.0)), CornerRadius::same(4), c);
            ui.add_space(10.0);
        }
    });
}

/// Exact JS VerificationTestScreen: seamless eased purple 3-stop gradient from y=0, 200x200 radial circle, Test Metrics, History, Network Status, About.
pub fn render_verification_test(ui: &mut Ui, state: &mut AppState) {
    let full = ui.available_rect_before_wrap();
    let top_in = safe_top(ui);
    let bot_in = safe_bottom(ui);
    ui.painter().rect_filled(full, CornerRadius::ZERO, BG_DARK);
    paint_vertical_gradient_3(
        ui.painter(),
        Rect::from_min_size(full.min, vec2(full.width(), top_in + 360.0)),
        PURPLE,
        Color32::from_rgb(88, 38, 172),
        BG_DARK,
    );

    let hdr = crate::i18n::tr(state.data.selected_language).verification_test_header;
    let (back, hist) = screen_header(ui, hdr, Color32::TRANSPARENT, Color32::WHITE, None, Some(Icon::Clock));
    if back {
        state.haptic(HapticEvent::Light);
        state.close_overlay();
        return;
    }
    if hist {
        state.haptic(HapticEvent::Selection);
        state.verif_show_history = !state.verif_show_history;
    }

    ScrollArea::vertical().id_salt("vt_scroll").show(ui, |ui| {
        egui::Frame::new().inner_margin(20.0).show(ui, |ui| {
            // Center card with 200x200 radial gradient circle button
            egui::Frame::new().fill(Color32::from_rgba_unmultiplied(255, 255, 255, 20)).corner_radius(28.0).inner_margin(24.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    let (cr, resp) = ui.allocate_exact_size(vec2(200.0, 200.0), Sense::click());
                    let (inner, outer) = match &state.verif_last_run {
                        Some(r) if r.success => (GREEN, Color32::from_rgb(129, 199, 132)),
                        Some(_) => (ORANGE, Color32::from_rgb(216, 67, 21)),
                        None => (PURPLE, Color32::from_rgb(109, 40, 217)),
                    };
                    let acfg = state.data.aurora_config.clone();
                    if state.aurora.is_active(&acfg, crate::animations::ids::PARTICLES_VERIF) {
                        crate::ui::widgets::paint_aurora_particles(ui.painter(), cr.expand(42.0), state.aurora.now(), 16, 0.9 * acfg.intensity.motion_scale());
                        let gw = state.aurora.ambient_wave(&acfg, crate::animations::ids::GLOW_CTA, 2.4, 0.0);
                        ui.painter().circle_stroke(cr.center(), 106.0 + gw * 8.0, Stroke::new(2.5, alpha(inner, (55.0 + gw * 90.0) as u8)));
                    }
                    paint_radial_circle(ui.painter(), cr.center(), 100.0, inner, outer);
                    ui.painter().circle_stroke(cr.center(), 99.0, Stroke::new(2.0, inner));
                    let ic = match &state.verif_last_run {
                        Some(r) if r.success => Icon::CheckCircle,
                        Some(_) => Icon::CloseCircle,
                        None => Icon::Timer,
                    };
                    paint_icon(ui.painter(), ic, pos2(cr.center().x, cr.center().y - 18.0), 48.0, Color32::WHITE);
                    let lbl = state.verif_last_run.as_ref().map(|r| format!("{:.2}ms", r.total_ms)).unwrap_or_else(|| crate::lang_packs::tx(state.data.selected_language, "Run Test").to_owned());
                    ui.painter().text(pos2(cr.center().x, cr.center().y + 30.0), Align2::CENTER_CENTER, lbl, bold_font(20.0), Color32::WHITE);
                    if resp.clicked() {
                        state.haptic(HapticEvent::Strong);
                        state.run_verification_test();
                        if let Some(ref r) = state.verif_last_run {
                            state.haptic(if r.success { HapticEvent::Success } else { HapticEvent::Error });
                        }
                    }
                    if let Some(ref r) = state.verif_last_run {
                        ui.add_space(16.0);
                        ui.label(bold_text(if r.success { "Verification passed target threshold" } else { "Above 20ms threshold — try again" }, 15.0, if r.success { GREEN } else { ORANGE }));
                    }
                });
            });
            ui.add_space(18.0);

            if !state.verif_history.is_empty() {
                let n = state.verif_history.len();
                let avg = state.verif_history.iter().map(|r| r.total_ms).sum::<f64>() / n as f64;
                let fast = state.verif_history.iter().map(|r| r.total_ms).fold(f64::MAX, f64::min);
                let ok_pct = (state.verif_history.iter().filter(|r| r.success).count() as f64 / n as f64) * 100.0;
                egui::Frame::new().fill(Color32::from_rgba_unmultiplied(255, 255, 255, 20)).corner_radius(24.0).inner_margin(20.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(bold_text("Test Metrics", 18.0, Color32::WHITE));
                    ui.add_space(12.0);
                    let cw = ((ui.available_width() - 10.0) * 0.5).max(100.0);
                    for pair in [
                        [("Average Time", format!("{avg:.2}ms"), Icon::Speedometer, PURPLE), ("Fastest", format!("{fast:.2}ms"), Icon::Flash, GREEN)],
                        [(crate::lang_packs::tx(state.data.selected_language, "Success Rate"), format!("{ok_pct:.1}%"), Icon::CheckCircle, BLUE), ("Total Tests", n.to_string(), Icon::Analytics, Color32::from_rgb(156, 39, 176))],
                    ] {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                            for (lbl, val, ic, col) in pair {
                                egui::Frame::new().fill(Color32::from_rgba_unmultiplied(255, 255, 255, 13)).corner_radius(16.0).stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26))).inner_margin(14.0).show(ui, |ui| {
                                    ui.set_width((cw - 28.0).max(76.0));
                                    ui.vertical(|ui| {
                                        let (ir, _) = ui.allocate_exact_size(vec2(42.0, 42.0), Sense::hover());
                                        ui.painter().circle_filled(ir.center(), 21.0, alpha(col, 34));
                                        paint_icon(ui.painter(), ic, ir.center(), 22.0, col);
                                        ui.add_space(6.0);
                                        ui.label(bold_text(val, 20.0, col));
                                        ui.label(RichText::new(lbl).size(13.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 178)));
                                    });
                                });
                            }
                        });
                        ui.add_space(10.0);
                    }
                });
                ui.add_space(18.0);
            }

            if state.verif_show_history && !state.verif_history.is_empty() {
                egui::Frame::new().fill(Color32::from_rgba_unmultiplied(255, 255, 255, 20)).corner_radius(24.0).inner_margin(20.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(bold_text("Test History", 18.0, Color32::WHITE));
                    ui.add_space(10.0);
                    for r in state.verif_history.iter().take(25) {
                        let c = if r.success { GREEN } else { ORANGE };
                        egui::Frame::new().fill(Color32::from_rgba_unmultiplied(255, 255, 255, 13)).corner_radius(12.0).inner_margin(12.0).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let (dr, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
                                ui.painter().circle_filled(dr.center(), 4.0, c);
                                ui.label(RichText::new(&r.time_label).size(13.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 178)));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(bold_text(format!("{:.2}ms", r.total_ms), 13.0, c));
                                });
                            });
                            ui.label(RichText::new(format!("Base: {:.2}ms  |  Net: {:.2}ms  |  Proc: {:.2}ms", r.base_ms, r.network_ms, r.processing_ms)).size(11.5).color(Color32::from_rgba_unmultiplied(255, 255, 255, 128)));
                        });
                        ui.add_space(8.0);
                    }
                });
                ui.add_space(18.0);
            }

            // Network Status 2x3 grid
            egui::Frame::new().fill(Color32::from_rgba_unmultiplied(255, 255, 255, 20)).corner_radius(24.0).inner_margin(20.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(bold_text(crate::lang_packs::tx(state.data.selected_language, "Network Status"), 18.0, Color32::WHITE));
                ui.add_space(12.0);
                let cw = ((ui.available_width() - 10.0) * 0.5).max(100.0);
                let status = [
                    (crate::lang_packs::tx(state.data.selected_language, "Active Nodes"), "1,245", Icon::GitNetwork),
                    (crate::lang_packs::tx(state.data.selected_language, "Uptime"), "99.99%", Icon::Clock),
                    (crate::lang_packs::tx(state.data.selected_language, "Latency"), "12ms", Icon::Flash),
                    (crate::lang_packs::tx(state.data.selected_language, "Success Rate"), "99.999%", Icon::CheckCircle),
                    (crate::lang_packs::tx(state.data.selected_language, "Current Load"), "38%", Icon::Pulse),
                    (crate::lang_packs::tx(state.data.selected_language, "Error Rate"), "0.001%", Icon::Warning),
                ];
                for pair in (0..status.len()).step_by(2) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                        for off in 0..2 {
                            if let Some(&(lbl, val, ic)) = status.get(pair + off) {
                                egui::Frame::new().fill(Color32::from_rgba_unmultiplied(255, 255, 255, 13)).corner_radius(12.0).inner_margin(14.0).show(ui, |ui| {
                                    ui.set_width((cw - 28.0).max(76.0));
                                    ui.vertical(|ui| {
                                        ui.horizontal(|ui| {
                                            let (ir, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                                            paint_icon(ui.painter(), ic, ir.center(), 15.0, PURPLE);
                                            ui.label(RichText::new(lbl).size(12.5).color(Color32::from_rgba_unmultiplied(255, 255, 255, 178)));
                                        });
                                        ui.add_space(4.0);
                                        ui.label(bold_text(val, 18.0, Color32::WHITE));
                                    });
                                });
                            }
                        }
                    });
                    ui.add_space(10.0);
                }
            });
            ui.add_space(18.0);

            egui::Frame::new().fill(Color32::from_rgba_unmultiplied(255, 255, 255, 20)).corner_radius(24.0).inner_margin(20.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(bold_text(crate::lang_packs::tx(state.data.selected_language, "About This Test"), 18.0, Color32::WHITE));
                ui.add_space(8.0);
                ui.label(RichText::new(crate::lang_packs::tx(state.data.selected_language, "This test simulates a micro-transaction where two accounts exchange 0.0000001 Qwik.\nThe timer measures three components:\n• Base transaction time\n• Network latency\n• Processing time\n\nFor optimal performance, total verification should complete within 20ms.")).size(14.5).color(Color32::from_rgba_unmultiplied(255, 255, 255, 184)));
            });
            ui.add_space(28.0 + bot_in);
        });
    });
}

/// Exact JS NetworkTestScreen: #121212 bg, "Network Test", centered 200x200 blue-bordered circle.
pub fn render_network_test(ui: &mut Ui, state: &mut AppState) {
    let full = ui.available_rect_before_wrap();
    ui.painter().rect_filled(full, CornerRadius::ZERO, BG_DARK);
    let hdr = crate::i18n::tr(state.data.selected_language).network_test_header;
    let (back, _) = screen_header(ui, hdr, Color32::TRANSPARENT, Color32::WHITE, None, None);
    if back {
        state.haptic(HapticEvent::Light);
        state.close_overlay();
        return;
    }

    let running = state.net_test_running_since.is_some();
    if running {
        ui.ctx().request_repaint();
    }

    ui.vertical_centered(|ui| {
        ui.add_space((full.height() * 0.24).max(80.0));
        let (cr, resp) = ui.allocate_exact_size(vec2(200.0, 200.0), Sense::click());
        // Outer glow + solid #121212 + 2px #2196F3 ring
        let pulse = 0.5 + 0.5 * (ui.input(|i| i.time) as f32 * 3.0).sin();
        paint_radial_circle(ui.painter(), cr.center(), 116.0, alpha(BLUE, if running { (60.0 + pulse * 40.0) as u8 } else { 42 }), Color32::TRANSPARENT);
        ui.painter().circle_filled(cr.center(), 100.0, BG_DARK);
        ui.painter().circle_stroke(cr.center(), 100.0, Stroke::new(2.0, BLUE));

        let (ic, col, lbl) = if running {
            (Icon::Pulse, BLUE, "Testing...")
        } else {
            match state.net_test_result {
                Some(true) => (Icon::CheckCircle, GREEN, "Network Active"),
                Some(false) => (Icon::CloseCircle, ORANGE, "Network Error"),
                None => (Icon::Pulse, BLUE, "Start Test"),
            }
        };
        paint_icon(ui.painter(), ic, pos2(cr.center().x, cr.center().y - 18.0), 48.0, col);
        ui.painter().text(pos2(cr.center().x, cr.center().y + 30.0), Align2::CENTER_CENTER, lbl, bold_font(16.0), Color32::WHITE);
        if resp.clicked() && !running {
            state.haptic(HapticEvent::Medium);
            state.net_test_running_since = Some(Instant::now());
            state.net_test_result = None;
        }

        if let Some(ok) = state.net_test_result {
            ui.add_space(28.0);
            ui.label(
                bold_text(
                    if ok { "Network is functioning properly" } else { "Network test failed. Please try again." },
                    18.0,
                    if ok { GREEN } else { ORANGE },
                ),
            );
        }
    });
}
