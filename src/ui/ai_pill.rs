use egui::{
    Align2, Color32, CornerRadius, FontId, Rect, RichText, ScrollArea, Sense, Stroke, Ui, pos2,
    vec2,
};

use crate::ai_agent::AgentToolTrace;
use crate::data::find_product;
use crate::formatters::format_inr;
use crate::image_loader::{ImageLoader, query_url};
use crate::platform::HapticEvent;
use crate::state::{AppState, Overlay};
use crate::theme::{Palette, alpha};
use crate::ui::icons::{Icon, paint_icon};
use crate::ui::widgets::{bind_native_input, bold_font, bold_text, paint_cached_image, safe_bottom, safe_top};

const SUGGESTIONS: [&str; 4] = [
    "Food under ₹70,000 with more than 300g protein",
    "Show Veg / Non-Veg symbol on product cards",
    "Switch to dark mode and Painting theme",
    "Use 2-column grid and sort by protein",
];

const SOFT_ERR: Color32 = Color32::from_rgb(220, 76, 76);

fn on_accent_fg(accent: Color32) -> Color32 {
    let lum = 0.299 * (accent.r() as f32) + 0.587 * (accent.g() as f32) + 0.114 * (accent.b() as f32);
    if lum > 182.0 { Color32::BLACK } else { Color32::WHITE }
}

fn summarize_traces(traces: &[AgentToolTrace]) -> (String, bool) {
    let all_ok = traces.iter().all(|t| t.ok);
    if traces.len() == 1 {
        let tr = &traces[0];
        let label = match tr.tool.as_str() {
            "build_nutrition_bundle" => format!("Bundle • {}", tr.result_summary),
            "add_to_cart" => format!("Cart • {}", tr.result_summary),
            "add_selected_to_cart" => format!("Added selected • {}", tr.result_summary),
            "remove_from_cart" => format!("Removed • {}", tr.result_summary),
            "clear_cart" => "Cleared cart".to_owned(),
            "update_card_config" => "Updated card style".to_owned(),
            "update_theme_settings" => "Updated theme".to_owned(),
            "update_layout" => "Updated layout".to_owned(),
            "set_catalog_filters" => "Updated filters".to_owned(),
            "open_screen" => format!("Opened {}", tr.result_summary),
            "compare_selected" => "Compared selected".to_owned(),
            _ => tr.result_summary.clone(),
        };
        let short: String = label.chars().take(42).collect();
        (short, tr.ok)
    } else {
        let ok_n = traces.iter().filter(|t| t.ok).count();
        if all_ok {
            (format!("{ok_n} actions applied"), true)
        } else {
            (format!("{ok_n}/{} actions applied", traces.len()), false)
        }
    }
}

pub fn render_ai_pill_and_sheet(
    ui: &mut Ui,
    full_rect: Rect,
    state: &mut AppState,
    loader: &mut ImageLoader,
    palette: &Palette,
    bottom_offset: f32,
) {
    if !state.data.show_ai_pill && !state.ai_pill_expanded {
        return;
    }

    let target = if state.ai_pill_expanded { 1.0 } else { 0.0 };
    state.ai_pill_expand_t += (target - state.ai_pill_expand_t) * 0.25;
    if (target - state.ai_pill_expand_t).abs() > 0.008 {
        ui.ctx().request_repaint();
    } else {
        state.ai_pill_expand_t = target;
    }

    if state.ai_pending.is_some() {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(60));
    }

    if state.ai_pill_expand_t < 0.02 && !state.ai_pill_expanded {
        render_collapsed_pill(ui, full_rect, state, palette, bottom_offset);
        return;
    }

    render_expanded_sheet(ui, full_rect, state, loader, palette);
}

/// Native sibling of `toast_pill_overlay`: quiet matte glass capsule with theme accent sparkle icon.
fn render_collapsed_pill(
    ui: &mut Ui,
    full_rect: Rect,
    state: &mut AppState,
    palette: &Palette,
    bottom_offset: f32,
) {
    let sel_count = state.ai_selected_product_ids.len();
    let label = if sel_count > 0 {
        format!("Ask AI • {sel_count} selected")
    } else {
        "Ask AI".to_owned()
    };

    let fg = if palette.is_dark { Color32::WHITE } else { palette.text_strong };
    let t_gal = ui.painter().layout_no_wrap(label.clone(), bold_font(13.0), fg);
    let max_w = (full_rect.width() - 56.0).min(256.0);
    let pw = (t_gal.size().x + 68.0).clamp(118.0, max_w);
    let ph = 42.0;
    let cy = full_rect.bottom() - bottom_offset - ph * 0.5;
    let pill_r = Rect::from_center_size(pos2(full_rect.center().x, cy), vec2(pw, ph));

    let resp = ui.interact(pill_r, ui.scope_id().with("ai_pill_btn"), Sense::click());
    let sc = if resp.is_pointer_button_down_on() { 0.965 } else { 1.0 };
    let draw_r = Rect::from_center_size(pill_r.center(), pill_r.size() * sc);

    let p = ui.painter();
    let cr = CornerRadius::same(21);
    p.rect_filled(draw_r.translate(vec2(0.0, 5.0)), cr, Color32::from_rgba_unmultiplied(0, 0, 0, if palette.is_dark { 88 } else { 32 }));
    p.rect_filled(draw_r.translate(vec2(0.0, 1.5)), cr, Color32::from_rgba_unmultiplied(0, 0, 0, if palette.is_dark { 46 } else { 18 }));

    let pill_bg = if palette.is_dark {
        Color32::from_rgba_unmultiplied(18, 20, 26, 240)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 246)
    };
    let pill_edge = if sel_count > 0 {
        alpha(palette.accent, 115)
    } else if palette.is_dark {
        Color32::from_rgba_unmultiplied(255, 255, 255, 36)
    } else {
        Color32::from_rgba_unmultiplied(0, 0, 0, 22)
    };
    p.rect_filled(draw_r, cr, pill_bg);
    p.rect_stroke(draw_r, cr, Stroke::new(1.0, pill_edge), egui::StrokeKind::Inside);

    let icon_c = pos2(draw_r.left() + 21.0, draw_r.center().y);
    p.circle_filled(icon_c, 12.0, palette.accent_tint20);
    paint_icon(p, Icon::Sparkles, icon_c, 12.5, palette.accent);

    let tx = draw_r.left() + 40.0;
    p.with_clip_rect(Rect::from_min_max(pos2(tx, draw_r.top()), pos2(draw_r.right() - 26.0, draw_r.bottom()))).text(
        pos2(tx, draw_r.center().y),
        Align2::LEFT_CENTER,
        label,
        bold_font(13.0),
        fg,
    );

    let chev_c = pos2(draw_r.right() - 16.0, draw_r.center().y);
    paint_icon(p, Icon::ArrowUp, chev_c, 12.0, palette.text_muted);

    if resp.clicked() {
        state.haptic(HapticEvent::Medium);
        state.ai_pill_expanded = true;
        state.ai_pill_drag_y = 0.0;
    }
}

fn render_expanded_sheet(
    ui: &mut Ui,
    full_rect: Rect,
    state: &mut AppState,
    loader: &mut ImageLoader,
    palette: &Palette,
) {
    let t = state.ai_pill_expand_t;
    let eased = 1.0 - (1.0 - t).powi(3);
    let top_in = safe_top(ui);
    let bot_in = safe_bottom(ui);
    let accent_fg = on_accent_fg(palette.accent);

    // Subtle dimmed backdrop matching native modal sheets
    let bg_alpha = (118.0 * eased) as u8;
    let bg_resp = ui.interact(full_rect, ui.scope_id().with("ai_sheet_bg"), Sense::click());
    ui.painter().rect_filled(full_rect, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(0, 0, 0, bg_alpha));

    // Automatically adapts to shrunk usable_rect when soft keyboard is open!
    let max_avail_h = (full_rect.height() - top_in - 8.0).max(240.0);
    let sheet_h = (full_rect.height() * 0.88).clamp(240.0, 720.0).min(max_avail_h);
    let slide_y = (1.0 - eased) * (sheet_h * 0.55) + state.ai_pill_drag_y;
    let sheet_w = full_rect.width().min(480.0);
    let sheet_r = Rect::from_min_max(
        pos2(full_rect.center().x - sheet_w * 0.5, full_rect.bottom() - sheet_h + slide_y),
        pos2(full_rect.center().x + sheet_w * 0.5, full_rect.bottom() + slide_y),
    );

    if bg_resp.clicked() && ui.input(|i| i.pointer.interact_pos().is_some_and(|p| p.y < sheet_r.top())) {
        state.haptic(HapticEvent::Light);
        state.ai_pill_expanded = false;
        state.ai_pill_drag_y = 0.0;
        return;
    }

    let handle_band = Rect::from_min_size(sheet_r.min, vec2(sheet_w, 28.0));
    let h_resp = ui.interact(handle_band, ui.scope_id().with("ai_sheet_drag"), Sense::drag());
    if h_resp.dragged() {
        state.ai_pill_drag_y = (state.ai_pill_drag_y + h_resp.drag_delta().y).max(0.0);
    }
    if h_resp.drag_stopped() {
        if state.ai_pill_drag_y > 85.0 {
            state.haptic(HapticEvent::Light);
            state.ai_pill_expanded = false;
        }
        state.ai_pill_drag_y = 0.0;
    }

    let sheet_cr = CornerRadius { nw: 28, ne: 28, sw: 0, se: 0 };
    let p = ui.painter();
    p.rect_filled(sheet_r.translate(vec2(0.0, -4.0)), sheet_cr, Color32::from_rgba_unmultiplied(0, 0, 0, (48.0 * eased) as u8));
    p.rect_filled(sheet_r, sheet_cr, palette.surface);
    p.rect_stroke(sheet_r, sheet_cr, Stroke::new(1.0, palette.border), egui::StrokeKind::Inside);

    let handle_c = if palette.is_dark {
        Color32::from_rgba_unmultiplied(255, 255, 255, 58)
    } else {
        Color32::from_rgba_unmultiplied(0, 0, 0, 38)
    };
    p.rect_filled(Rect::from_center_size(pos2(sheet_r.center().x, sheet_r.top() + 11.0), vec2(40.0, 4.0)), CornerRadius::same(2), handle_c);

    let inner = Rect::from_min_max(
        pos2(sheet_r.left() + 16.0, sheet_r.top() + 20.0),
        pos2(sheet_r.right() - 16.0, sheet_r.bottom() - bot_in - 10.0),
    );
    let mut sui = ui.new_child(egui::UiBuilder::new().max_rect(inner));

    // Clean native header row
    sui.horizontal(|ui| {
        let (orb_r, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
        ui.painter().circle_filled(orb_r.center(), 17.0, palette.accent_tint15);
        paint_icon(ui.painter(), Icon::Sparkles, orb_r.center(), 16.0, palette.accent);
        ui.add_space(2.0);
        ui.vertical(|ui| {
            ui.label(bold_text("Quake AI", 15.5, palette.text_strong));
            ui.label(RichText::new(state.ai_config.badge_label()).size(10.6).color(palette.text_muted));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
            let (cl_r, cl_resp) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
            ui.painter().circle_filled(cl_r.center(), 16.0, palette.surface_subtle);
            paint_icon(ui.painter(), Icon::Close, cl_r.center(), 15.0, palette.text);
            if cl_resp.clicked() {
                state.haptic(HapticEvent::Light);
                state.ai_pill_expanded = false;
            }
            if !state.ai_chat.is_empty() {
                let (tr_r, tr_resp) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
                ui.painter().circle_filled(tr_r.center(), 16.0, palette.surface_subtle);
                paint_icon(ui.painter(), Icon::Trash, tr_r.center(), 14.0, palette.text_muted);
                if tr_resp.clicked() {
                    state.haptic(HapticEvent::Light);
                    state.ai_chat.clear();
                }
            }
        });
    });

    sui.add_space(8.0);
    sui.separator();
    sui.add_space(8.0);

    // Selected-products context bar
    if !state.ai_selected_product_ids.is_empty() {
        let mut to_remove: Option<&'static str> = None;
        let mut quick_cmd: Option<&'static str> = None;
        ScrollArea::horizontal().id_salt("ai_sel_bar").show(&mut sui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
                ui.label(bold_text("Selected", 11.0, palette.text_muted));
                for &id in &state.ai_selected_product_ids {
                    let name = find_product(id).map(|p| p.name).unwrap_or(id);
                    let short: String = name.chars().take(16).collect();
                    let lbl = format!("{short} ×");
                    let tw = ui.painter().layout_no_wrap(lbl.clone(), bold_font(10.8), accent_fg).size().x + 18.0;
                    let (cr, resp) = ui.allocate_exact_size(vec2(tw, 26.0), Sense::click());
                    ui.painter().rect_filled(cr, CornerRadius::same(13), palette.accent);
                    ui.painter().text(cr.center(), Align2::CENTER_CENTER, lbl, bold_font(10.8), accent_fg);
                    if resp.clicked() {
                        to_remove = Some(id);
                    }
                }
                for (qlbl, cmd) in [("Compare", "compare selected"), ("+ Cart", "add selected to cart")] {
                    let tw = ui.painter().layout_no_wrap(qlbl.to_owned(), bold_font(10.8), palette.accent).size().x + 18.0;
                    let (cr, resp) = ui.allocate_exact_size(vec2(tw, 26.0), Sense::click());
                    ui.painter().rect_filled(cr, CornerRadius::same(13), palette.accent_tint15);
                    ui.painter().text(cr.center(), Align2::CENTER_CENTER, qlbl, bold_font(10.8), palette.accent);
                    if resp.clicked() {
                        quick_cmd = Some(cmd);
                    }
                }
            });
        });
        if let Some(id) = to_remove {
            state.haptic(HapticEvent::Tick);
            state.toggle_ai_select(id);
        }
        if let Some(cmd) = quick_cmd {
            state.haptic(HapticEvent::Selection);
            state.submit_agent_prompt(cmd.to_owned());
        }
        sui.add_space(6.0);
    }

    let composer_total_h = 84.0;
    let chat_h = (sui.available_height() - composer_total_h).max(64.0);
    let mut queued_prompt: Option<String> = None;
    let mut retry_harder_prompt: Option<String> = None;
    let mut undo_idx: Option<usize> = None;
    let mut open_prod_id: Option<&'static str> = None;

    sui.allocate_ui(vec2(sui.available_width(), chat_h), |ui| {
        ScrollArea::vertical()
            .id_salt("ai_chat_scroll")
            .stick_to_bottom(true)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if state.ai_chat.is_empty() {
                    ui.add_space(6.0);
                    ui.label(bold_text("How can I help?", 18.0, palette.text_strong));
                    ui.add_space(2.0);
                    ui.label(RichText::new("Koa Decisions handles fast actions in one call. Tap Think harder anytime for Mistral 5 Nano.").size(12.0).color(palette.text_muted));
                    ui.add_space(14.0);
                    for s_txt in SUGGESTIONS {
                        let resp = egui::Frame::new()
                            .fill(palette.surface_subtle)
                            .corner_radius(16.0)
                            .inner_margin(egui::Margin::symmetric(14, 11))
                            .show(ui, |ui| {
                                ui.set_width((ui.available_width() - 28.0).max(120.0));
                                ui.horizontal(|ui| {
                                    let (ir, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
                                    ui.painter().circle_filled(ir.center(), 11.0, palette.accent_tint15);
                                    paint_icon(ui.painter(), Icon::Sparkles, ir.center(), 11.5, palette.accent);
                                    ui.add_space(4.0);
                                    ui.add(egui::Label::new(RichText::new(s_txt).size(12.6).color(palette.text)).wrap());
                                });
                            })
                            .response
                            .interact(Sense::click());
                        if resp.clicked() {
                            queued_prompt = Some(s_txt.to_owned());
                        }
                        ui.add_space(8.0);
                    }
                } else {
                    let chat_len = state.ai_chat.len();
                    let mut last_user_prompt = String::new();
                    for idx in 0..chat_len {
                        let msg = state.ai_chat[idx].clone();
                        if msg.is_user {
                            last_user_prompt = msg.text.clone();
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                                egui::Frame::new()
                                    .fill(palette.accent)
                                    .corner_radius(CornerRadius { nw: 18, ne: 18, sw: 4, se: 18 })
                                    .inner_margin(egui::Margin::symmetric(14, 10))
                                    .show(ui, |ui| {
                                        ui.set_max_width((inner.width() * 0.78).max(140.0));
                                        ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                                            ui.add(egui::Label::new(RichText::new(&msg.text).size(13.0).color(accent_fg)).wrap());
                                        });
                                    });
                            });
                        } else {
                            let details_id = ui.scope_id().with(("ai_trace_open", idx));
                            let mut show_details = ui.data(|d| d.get_temp::<bool>(details_id).unwrap_or(false));
                            let retry_src = last_user_prompt.clone();

                            egui::Frame::new()
                                .fill(palette.surface_subtle)
                                .corner_radius(CornerRadius { nw: 18, ne: 18, sw: 18, se: 4 })
                                .inner_margin(13.0)
                                .show(ui, |ui| {
                                    ui.set_max_width((inner.width() * 0.94).max(180.0));

                                    // Quiet collapsible action summary + Undo + Think harder link
                                    if !msg.traces.is_empty() || msg.engine_label.is_some() {
                                        let (summary, all_ok) = if msg.traces.is_empty() {
                                            (msg.engine_label.clone().unwrap_or_else(|| "Quake AI".to_owned()), true)
                                        } else {
                                            summarize_traces(&msg.traces)
                                        };
                                        let dot_col = if all_ok { palette.accent } else { SOFT_ERR };
                                        ui.horizontal_wrapped(|ui| {
                                            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                                            let (ir, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                                            ui.painter().circle_filled(ir.center(), 7.0, alpha(dot_col, 36));
                                            paint_icon(ui.painter(), if all_ok { Icon::Check } else { Icon::Warning }, ir.center(), 9.0, dot_col);
                                            ui.label(bold_text(&summary, 11.2, palette.text_muted));

                                            if !msg.traces.is_empty() {
                                                let dlbl = if show_details { "Hide" } else { "Details" };
                                                let dtw = ui.painter().layout_no_wrap(dlbl.to_owned(), bold_font(10.8), palette.accent).size().x + 4.0;
                                                let (dr, dresp) = ui.allocate_exact_size(vec2(dtw, 18.0), Sense::click());
                                                ui.painter().text(dr.left_center(), Align2::LEFT_CENTER, dlbl, bold_font(10.8), palette.accent);
                                                if dresp.clicked() {
                                                    show_details = !show_details;
                                                    ui.data_mut(|d| d.insert_temp(details_id, show_details));
                                                }
                                            }

                                            if msg.undo.is_some() {
                                                if msg.undone {
                                                    ui.label(RichText::new("• Reverted").size(10.8).color(palette.text_subtle));
                                                } else {
                                                    let ulbl = "• Undo";
                                                    let utw = ui.painter().layout_no_wrap(ulbl.to_owned(), bold_font(10.8), palette.text_strong).size().x + 4.0;
                                                    let (ur, uresp) = ui.allocate_exact_size(vec2(utw, 18.0), Sense::click());
                                                    ui.painter().text(ur.left_center(), Align2::LEFT_CENTER, ulbl, bold_font(10.8), palette.text_strong);
                                                    if uresp.clicked() {
                                                        undo_idx = Some(idx);
                                                    }
                                                }
                                            }

                                            if msg.can_think_harder && !retry_src.is_empty() {
                                                let tlbl = "• Think harder";
                                                let ttw = ui.painter().layout_no_wrap(tlbl.to_owned(), bold_font(10.6), palette.accent).size().x + 4.0;
                                                let (tr_r, tr_resp) = ui.allocate_exact_size(vec2(ttw, 18.0), Sense::click());
                                                ui.painter().text(tr_r.left_center(), Align2::LEFT_CENTER, tlbl, bold_font(10.6), palette.accent);
                                                if tr_resp.clicked() && state.ai_pending.is_none() {
                                                    retry_harder_prompt = Some(retry_src.clone());
                                                }
                                            }
                                        });

                                        if show_details && !msg.traces.is_empty() {
                                            ui.add_space(6.0);
                                            egui::Frame::new()
                                                .fill(palette.surface)
                                                .corner_radius(10.0)
                                                .inner_margin(egui::Margin::symmetric(10, 7))
                                                .show(ui, |ui| {
                                                    if let Some(ref el) = msg.engine_label {
                                                        ui.label(RichText::new(format!("Engine: {el}")).size(10.0).color(palette.text_subtle));
                                                    }
                                                    for tr in &msg.traces {
                                                        let tc = if tr.ok { palette.accent } else { SOFT_ERR };
                                                        ui.horizontal_wrapped(|ui| {
                                                            ui.spacing_mut().item_spacing = vec2(5.0, 2.0);
                                                            ui.label(bold_text(&tr.tool, 10.2, tc));
                                                            if !tr.args_summary.is_empty() {
                                                                ui.label(RichText::new(&tr.args_summary).size(10.0).color(palette.text_subtle));
                                                            }
                                                            ui.label(RichText::new(format!("• {}", tr.result_summary)).size(10.0).color(palette.text_muted));
                                                        });
                                                    }
                                                });
                                        }
                                        ui.add_space(7.0);
                                    }

                                    ui.add(egui::Label::new(RichText::new(&msg.text).size(12.8).color(palette.text)).wrap());

                                    if !msg.product_chips.is_empty() {
                                        ui.add_space(10.0);
                                        ScrollArea::horizontal().id_salt(("ai_pchips", idx)).show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
                                                for ch in &msg.product_chips {
                                                    let card_w = 232.0;
                                                    let card_h = 62.0;
                                                    let (cr, resp) = ui.allocate_exact_size(vec2(card_w, card_h), Sense::click());
                                                    ui.painter().rect_filled(cr, CornerRadius::same(12), palette.surface);
                                                    ui.painter().rect_stroke(cr, CornerRadius::same(12), Stroke::new(1.0, palette.border), egui::StrokeKind::Inside);

                                                    let thumb_r = Rect::from_min_size(pos2(cr.left() + 7.0, cr.top() + 7.0), vec2(48.0, 48.0));
                                                    let prod_opt = find_product(&ch.id);
                                                    if let Some(prod) = prod_opt {
                                                        paint_cached_image(ui, loader, &query_url(prod.image_query, palette.is_dark), thumb_r, 9.0, 255, 160, palette.surface_subtle);
                                                    } else {
                                                        ui.painter().rect_filled(thumb_r, CornerRadius::same(9), palette.surface_subtle);
                                                        paint_icon(ui.painter(), Icon::Sparkles, thumb_r.center(), 16.0, palette.text_muted);
                                                    }

                                                    let text_r = Rect::from_min_max(pos2(thumb_r.right() + 9.0, cr.top() + 8.0), pos2(cr.right() - 8.0, cr.bottom() - 8.0));
                                                    let mut cui = ui.new_child(egui::UiBuilder::new().max_rect(text_r));
                                                    cui.vertical(|ui| {
                                                        ui.spacing_mut().item_spacing = vec2(0.0, 1.0);
                                                        let name_short = if ch.name.chars().count() > 22 {
                                                            let s: String = ch.name.chars().take(19).collect();
                                                            format!("{s}...")
                                                        } else {
                                                            ch.name.clone()
                                                        };
                                                        ui.label(bold_text(name_short, 11.2, palette.text_strong));
                                                        ui.label(bold_text(format_inr(ch.price), 11.0, palette.accent));
                                                        let sub_short = if ch.subtitle.chars().count() > 27 {
                                                            let s: String = ch.subtitle.chars().take(24).collect();
                                                            format!("{s}...")
                                                        } else {
                                                            ch.subtitle.clone()
                                                        };
                                                        ui.label(RichText::new(sub_short).size(9.5).color(palette.text_subtle));
                                                    });

                                                    if resp.clicked() {
                                                        if let Some(p) = prod_opt {
                                                            open_prod_id = Some(p.id);
                                                        }
                                                    }
                                                }
                                            });
                                        });
                                    }
                                });
                        }
                        ui.add_space(10.0);
                    }

                    if let Some(ref pend) = state.ai_pending {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(pend.started_label).size(12.0).color(palette.text_muted));
                        });
                        ui.add_space(8.0);
                    }
                }
            });
    });

    if let Some(idx) = undo_idx {
        state.undo_agent_message(idx);
    }
    if let Some(pid) = open_prod_id {
        state.haptic(HapticEvent::Light);
        state.ai_pill_expanded = false;
        state.open_overlay(Overlay::ProductDetails(pid));
        return;
    }
    if let Some(rp) = retry_harder_prompt {
        state.haptic(HapticEvent::Medium);
        state.retry_prompt_think_harder(rp);
    }
    if let Some(qp) = queued_prompt {
        state.haptic(HapticEvent::Medium);
        state.submit_agent_prompt(qp);
    }

    // Sleek Think harder toggle chip row (Off = Koa Decisions default; On = OpenRouter Mistral 5 Nano)
    sui.add_space(4.0);
    sui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
        let th_on = state.ai_think_harder;
        let lbl = if th_on { "Think harder • Mistral 5 Nano" } else { "Think harder" };
        let tw = ui.painter().layout_no_wrap(lbl.to_owned(), bold_font(11.0), if th_on { accent_fg } else { palette.text_muted }).size().x + 28.0;
        let (tr_r, tr_resp) = ui.allocate_exact_size(vec2(tw, 24.0), Sense::click());
        ui.painter().rect_filled(tr_r, CornerRadius::same(12), if th_on { palette.accent } else { palette.surface_subtle });
        paint_icon(ui.painter(), Icon::Sparkles, pos2(tr_r.left() + 13.0, tr_r.center().y), 11.5, if th_on { accent_fg } else { palette.accent });
        ui.painter().text(pos2(tr_r.left() + 23.0, tr_r.center().y), Align2::LEFT_CENTER, lbl, bold_font(11.0), if th_on { accent_fg } else { palette.text_muted });
        if tr_resp.clicked() {
            state.haptic(HapticEvent::Selection);
            state.ai_think_harder = !state.ai_think_harder;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let mode_txt = if th_on { "OpenRouter" } else { "Default: Koa" };
            ui.label(RichText::new(mode_txt).size(10.2).color(palette.text_subtle));
        });
    });

    // Bottom 48px pill composer matching SearchBanner
    sui.add_space(5.0);
    let busy = state.ai_pending.is_some();
    egui::Frame::new()
        .fill(palette.surface_subtle)
        .corner_radius(24.0)
        .stroke(Stroke::new(1.0, if state.ai_think_harder { palette.accent } else { palette.border }))
        .inner_margin(egui::Margin::symmetric(14, 6))
        .show(&mut sui, |ui| {
            ui.set_min_height(36.0);
            ui.horizontal(|ui| {
                let tw = (ui.available_width() - 42.0).max(120.0);
                let hint_txt = if state.ai_think_harder { "Ask Mistral 5 Nano..." } else { "Ask anything..." };
                let te = ui.add(
                    egui::TextEdit::singleline(&mut state.ai_input)
                        .frame(egui::Frame::NONE)
                        .font(FontId::proportional(14.0))
                        .hint_text(hint_txt)
                        .text_color(palette.text_strong)
                        .desired_width(tw),
                );
                let native_send = bind_native_input(
                    ui,
                    &te,
                    &mut state.ai_input,
                    "ai_composer",
                    hint_txt,
                    crate::platform::INPUT_SUBMIT_SEND,
                    "Send",
                    palette,
                );
                let send_hit = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::click());
                let can_send = !busy && !state.ai_input.trim().is_empty();
                let send_bg = if can_send { palette.accent } else { palette.border };
                let send_fg = if can_send { accent_fg } else { palette.text_muted };
                ui.painter().circle_filled(send_hit.0.center(), 17.0, send_bg);
                paint_icon(ui.painter(), Icon::Send, send_hit.0.center(), 15.5, send_fg);
                let enter = native_send || (te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                if can_send && (send_hit.1.clicked() || enter) {
                    let q = state.ai_input.clone();
                    state.haptic(HapticEvent::Medium);
                    state.submit_agent_prompt(q);
                }
            });
        });
}
