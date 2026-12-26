use egui::{Align2, Color32, CornerRadius, FontId, Rect, RichText, ScrollArea, Sense, Stroke, Ui, pos2, vec2};

use crate::data::DesignId;
use crate::data::constants::{APP_BUILD, APP_VERSION};
use crate::auth;
use crate::data::find_product;
use crate::formatters::now_secs;
use crate::i18n::tr;
use crate::image_loader::{ImageLoader, query_url};
use crate::platform::HapticEvent;
use crate::state::{AppState, LoginStep, Overlay, ProfileTab};
use crate::theme::{Palette, alpha};
use crate::ui::icons::{Icon, paint_icon};
use crate::ui::widgets::{
    bold_font, bold_text, paint_cached_image, paint_vertical_gradient, paint_vertical_gradient_3,
    safe_bottom, safe_top,
};

const GREEN: Color32 = Color32::from_rgb(76, 175, 80);
const RED: Color32 = Color32::from_rgb(244, 67, 54);
const ORANGE: Color32 = Color32::from_rgb(255, 87, 34);
const BLUE: Color32 = Color32::from_rgb(33, 150, 243);

pub fn render_profile(
    ui: &mut Ui,
    tab: ProfileTab,
    state: &mut AppState,
    loader: &mut ImageLoader,
    palette: &Palette,
) {
    let t = tr(state.data.selected_language);
    let full = ui.available_rect_before_wrap();
    let top_in = safe_top(ui);
    let bot_in = safe_bottom(ui);
    let sheet_base_bg = if palette.is_dark { Color32::from_rgb(26, 26, 26) } else { Color32::from_rgb(245, 245, 245) };
    ui.painter().rect_filled(full, CornerRadius::ZERO, sheet_base_bg);

    // Continuous full-height gradient from y=0 (behind status bar) through header and entire hero area!
    let grad_h = top_in + 54.0 + 210.0 + 20.0;
    let grad_r = Rect::from_min_size(full.min, vec2(full.width(), grad_h));
    if palette.def.id == DesignId::Farm {
        paint_vertical_gradient_3(
            ui.painter(),
            grad_r,
            Color32::from_rgb(255, 69, 0),
            Color32::from_rgb(255, 130, 0),
            Color32::from_rgb(255, 175, 64),
        );
    } else {
        let mid_c = Color32::from_rgb(
            ((palette.accent.r() as u16 * 65 + 26 * 35) / 100) as u8,
            ((palette.accent.g() as u16 * 65 + 26 * 35) / 100) as u8,
            ((palette.accent.b() as u16 * 65 + 26 * 35) / 100) as u8,
        );
        paint_vertical_gradient_3(
            ui.painter(),
            grad_r,
            palette.accent,
            mid_c,
            Color32::from_rgb(26, 26, 26),
        );
    }

    // Header row cleared below status bar inset: back arrow + centered Profile title
    let (full_hdr, _) = ui.allocate_exact_size(vec2(full.width(), top_in + 54.0), Sense::hover());
    let hdr_r = Rect::from_min_max(pos2(full_hdr.left(), full_hdr.top() + top_in), full_hdr.max);
    let back_r = Rect::from_center_size(pos2(hdr_r.left() + 28.0, hdr_r.center().y), vec2(44.0, 44.0));
    if ui.interact(back_r, ui.scope_id().with("prof_back"), Sense::click()).clicked() {
        state.haptic(HapticEvent::Light);
        state.close_overlay();
        return;
    }
    paint_icon(ui.painter(), Icon::Back, back_r.center(), 24.0, Color32::WHITE);
    ui.painter().text(hdr_r.center(), Align2::CENTER_CENTER, t.profile, bold_font(20.0), Color32::WHITE);

    // Hero banner area: transparent when no avatar photo so the continuous gradient shines cleanly with zero seam!
    let (hero_r, _) = ui.allocate_exact_size(vec2(full.width(), 210.0), Sense::hover());
    let has_avatar = state.data.avatar_url.as_ref().is_some_and(|u| !u.is_empty());
    if has_avatar {
        let url = state.data.avatar_url.as_deref().unwrap_or_default();
        paint_cached_image(ui, loader, url, hero_r, 0.0, 255, 480, Color32::TRANSPARENT);
        // Soft top blend scrim from transparent gradient into photo
        paint_vertical_gradient(
            ui.painter(),
            Rect::from_min_size(hero_r.min, vec2(hero_r.width(), 44.0)),
            alpha(palette.accent, 90),
            Color32::TRANSPARENT,
        );
    } else {
        let ic_c = pos2(hero_r.center().x, hero_r.center().y - 8.0);
        ui.painter().circle_filled(ic_c, 48.0, Color32::from_rgba_unmultiplied(255, 255, 255, 34));
        ui.painter().circle_stroke(ic_c, 48.0, Stroke::new(1.5, Color32::from_rgba_unmultiplied(255, 255, 255, 76)));
        paint_icon(ui.painter(), Icon::Person, ic_c, 50.0, Color32::from_rgba_unmultiplied(255, 255, 255, 225));
    }
    paint_vertical_gradient(
        ui.painter(),
        Rect::from_min_max(pos2(hero_r.left(), hero_r.bottom() - 96.0), hero_r.max),
        Color32::TRANSPARENT,
        Color32::from_rgba_unmultiplied(0, 0, 0, if has_avatar { 196 } else { 115 }),
    );

    // Floating top-right edit pencil circle (40x40 translucent dark glass)
    let edit_r = Rect::from_center_size(pos2(hero_r.right() - 36.0, hero_r.top() + 30.0), vec2(44.0, 44.0));
    ui.painter().circle_filled(edit_r.center(), 20.0, Color32::from_rgba_unmultiplied(0, 0, 0, 110));
    paint_icon(ui.painter(), Icon::Pencil, edit_r.center(), 20.0, Color32::WHITE);
    if ui.interact(edit_r, ui.scope_id().with("prof_edit"), Sense::click()).clicked() {
        state.haptic(HapticEvent::Light);
        state.edit_menu_open = true;
    }

    // Left-aligned bold 22px account name at bottom of hero
    let name_pos = pos2(hero_r.left() + 20.0, hero_r.bottom() - 28.0);
    if state.editing_name_inline {
        let ir = Rect::from_min_size(pos2(hero_r.left() + 20.0, hero_r.bottom() - 48.0), vec2(hero_r.width() - 40.0, 34.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(ir));
        let r = child.add(
            egui::TextEdit::singleline(&mut state.edit_name_buf)
                .font(bold_font(22.0))
                .text_color(Color32::WHITE)
                .desired_width(ir.width()),
        );
        let ns = crate::ui::widgets::bind_native_input(&child, &r, &mut state.edit_name_buf, "profile_inline_name", "Your name", 0, "Save", palette);
        if ns || r.lost_focus() {
            let trimmed = state.edit_name_buf.trim();
            if !trimmed.is_empty() {
                state.data.account_name = trimmed.to_owned();
                state.persist();
            }
            if ns || cfg!(not(target_os = "android")) {
                state.editing_name_inline = false;
            }
        }
    } else {
        ui.painter().text(name_pos, Align2::LEFT_CENTER, &state.data.account_name, bold_font(22.0), Color32::WHITE);
    }

    // Overlapping rounded sheet (marginTop: -10, borderTopRadius: 30, padding: 20)
    let sheet_rect = Rect::from_min_max(pos2(full.left(), hero_r.bottom() - 10.0), full.max);
    ui.painter().rect_filled(sheet_rect, CornerRadius { nw: 30, ne: 30, sw: 0, se: 0 }, palette.surface);

    ui.scope_builder(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(sheet_rect.left() + 20.0, sheet_rect.top() + 18.0), pos2(sheet_rect.right() - 20.0, sheet_rect.bottom()))), |ui| {
        // Segmented pill tab trough (#000 dark / #F5F5F5 light, radius 25, padding 5)
        let tab_h = 48.0;
        let (tr, _) = ui.allocate_exact_size(vec2(ui.available_width(), tab_h), Sense::hover());
        ui.painter().rect_filled(tr, CornerRadius::same(24), if palette.is_dark { Color32::BLACK } else { Color32::from_rgb(245, 245, 245) });
        let slot_w = (tr.width() - 10.0) / 3.0;
        for (i, (pt, lbl)) in [
            (ProfileTab::Orders, t.orders),
            (ProfileTab::Wishlist, t.wishlist),
            (ProfileTab::Account, t.account),
        ]
        .into_iter()
        .enumerate()
        {
            let active = tab == pt;
            let pr = Rect::from_min_size(pos2(tr.left() + 5.0 + i as f32 * slot_w, tr.top() + 5.0), vec2(slot_w, tab_h - 10.0));
            let resp = ui.interact(pr, ui.scope_id().with(("ptab", i)), Sense::click());
            if active {
                ui.painter().rect_filled(pr, CornerRadius::same(19), palette.accent);
            }
            let fg = if active {
                if palette.is_dark { Color32::BLACK } else { Color32::WHITE }
            } else if palette.is_dark {
                Color32::from_rgb(204, 204, 204)
            } else {
                Color32::from_rgb(51, 51, 51)
            };
            ui.painter().text(pr.center(), Align2::CENTER_CENTER, lbl, bold_font(14.0), fg);
            if resp.clicked() {
                state.haptic(HapticEvent::Selection);
                state.overlay = Overlay::Profile(pt);
            }
        }
        ui.add_space(16.0);

        ScrollArea::vertical().id_salt("profile_tab_scroll").show(ui, |ui| {
            match tab {
                ProfileTab::Orders => render_orders_tab(ui, state, loader, palette),
                ProfileTab::Wishlist => render_wishlist_tab(ui, state, loader, palette),
                ProfileTab::Account => render_account_tab(ui, state, loader, palette),
            }
            ui.add_space(28.0 + bot_in);
        });
    });

    // EditProfileSheet bottom sheet overlay with swipe-down-to-dismiss + safe_bottom
    if state.edit_menu_open {
        let backdrop = ui.interact(full, ui.scope_id().with("ep_bg"), Sense::click());
        let drag_id = egui::Id::unique("ep_drag_y");
        let mut drag_y = ui.ctx().data(|d| d.get_temp::<f32>(drag_id)).unwrap_or(0.0);
        let sh = 310.0 + bot_in;
        let base_top = full.bottom() - sh;
        let handle_band = Rect::from_min_size(pos2(full.left(), base_top + drag_y), vec2(full.width(), 56.0));
        let h_resp = ui.interact(handle_band, ui.scope_id().with("ep_drag"), Sense::drag());
        if h_resp.dragged() {
            drag_y = (drag_y + h_resp.drag_delta().y).max(0.0);
        }
        if h_resp.drag_stopped() {
            if drag_y > 80.0 {
                state.haptic(HapticEvent::Light);
                state.edit_menu_open = false;
                drag_y = 0.0;
            } else {
                drag_y = 0.0;
            }
        }
        ui.ctx().data_mut(|d| d.insert_temp(drag_id, drag_y));
        if !state.edit_menu_open {
            return;
        }

        let fade_a = (128.0 * (1.0 - (drag_y / sh).clamp(0.0, 0.8))) as u8;
        ui.painter().rect_filled(full, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(0, 0, 0, fade_a));
        let sr = Rect::from_min_max(pos2(full.left(), base_top + drag_y), pos2(full.right(), full.bottom() + drag_y));
        ui.painter().rect_filled(sr, CornerRadius { nw: 30, ne: 30, sw: 0, se: 0 }, palette.surface);
        if backdrop.clicked() && ui.input(|i| i.pointer.interact_pos().is_some_and(|p| p.y < sr.top())) {
            state.haptic(HapticEvent::Light);
            state.edit_menu_open = false;
            ui.ctx().data_mut(|d| d.insert_temp(drag_id, 0.0f32));
        }
        ui.scope_builder(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(sr.left() + 20.0, sr.top() + 20.0), pos2(sr.right() - 20.0, sr.bottom() - bot_in - 12.0))), |ui| {
            let (hr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 12.0), Sense::hover());
            ui.painter().rect_filled(Rect::from_center_size(hr.center(), vec2(40.0, 4.0)), CornerRadius::same(2), if palette.is_dark { Color32::from_rgb(51, 51, 51) } else { Color32::from_rgb(221, 221, 221) });
            ui.add_space(8.0);
            ui.label(bold_text("Edit Profile", 24.0, palette.text));
            ui.add_space(12.0);
            for (ic, title, sub, code) in [
                (Icon::TextAa, "Change Name", "Update your display name", 0u8),
                (Icon::Images, "Change Profile Picture", "Set an avatar image URL", 1u8),
                (Icon::Video, "Change Profile Video", "Upload a new profile video", 2u8),
            ] {
                let r = egui::Frame::new()
                    .fill(if palette.is_dark { Color32::from_rgb(42, 42, 42) } else { Color32::from_rgb(245, 245, 245) })
                    .corner_radius(15.0)
                    .inner_margin(14.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(vec2(46.0, 46.0), Sense::hover());
                            ui.painter().circle_filled(ir.center(), 23.0, palette.accent_tint20);
                            paint_icon(ui.painter(), ic, ir.center(), 22.0, palette.accent);
                            ui.vertical(|ui| {
                                ui.label(bold_text(title, 16.0, palette.text));
                                ui.label(RichText::new(sub).size(13.0).color(palette.text_subtle));
                            });
                        });
                    })
                    .response
                    .interact(Sense::click());
                if r.clicked() {
                    state.haptic(HapticEvent::Light);
                    state.edit_menu_open = false;
                    ui.ctx().data_mut(|d| d.insert_temp(drag_id, 0.0f32));
                    match code {
                        0 => {
                            state.edit_name_buf = state.data.account_name.clone();
                            state.editing_name_inline = true;
                        }
                        1 => state.open_overlay(Overlay::EditProfile),
                        _ => state.show_toast("Coming Soon", "Video avatars are coming soon on Rust native.", false),
                    }
                }
                ui.add_space(10.0);
            }
        });
    }
}

fn render_orders_tab(ui: &mut Ui, state: &mut AppState, loader: &mut ImageLoader, palette: &Palette) {
    if state.data.orders.is_empty() {
        ui.vertical_centered(|ui| {
            ui.add_space(60.0);
            ui.label(bold_text(tr(state.data.selected_language).no_orders, 18.0, palette.text_subtle));
        });
        return;
    }
    let orders = state.data.orders.clone();
    for (idx, order) in orders.iter().enumerate() {
        let is_qwik = order.payment_method == crate::data::PaymentMethod::Qwik;
        let card_resp = egui::Frame::new()
            .fill(palette.surface)
            .corner_radius(20.0)
            .stroke(Stroke::new(1.0, palette.border))
            .inner_margin(18.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (ir, _) = ui.allocate_exact_size(vec2(46.0, 46.0), Sense::hover());
                    ui.painter().rect_filled(ir, CornerRadius::same(14), if is_qwik { Color32::from_rgb(227, 242, 253) } else { Color32::from_rgb(255, 243, 224) });
                    paint_icon(
                        ui.painter(),
                        if is_qwik { Icon::Flash } else if order.payment_method == crate::data::PaymentMethod::Crypto { Icon::Bitcoin } else { Icon::Card },
                        ir.center(),
                        22.0,
                        if is_qwik { BLUE } else { Color32::from_rgb(255, 152, 0) },
                    );
                    ui.vertical(|ui| {
                        ui.label(bold_text(format!("Order #{}", order.id), 16.0, palette.text));
                        ui.label(RichText::new(&order.date_label).size(13.0).color(palette.text_muted));
                    });
                });
                ui.add_space(12.0);
                // Horizontal thumbnail strip
                egui::Frame::new().fill(palette.surface_elevated).corner_radius(14.0).inner_margin(10.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ScrollArea::horizontal().id_salt(("ord_strip", idx)).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = vec2(12.0, 0.0);
                            for item in &order.items {
                                ui.allocate_ui(vec2(72.0, 68.0), |ui| {
                                    ui.vertical_centered(|ui| {
                                        let (tr, _) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::hover());
                                        paint_cached_image(ui, loader, &query_url(&item.image_query, palette.is_dark), tr, 10.0, 255, 160, Color32::WHITE);
                                        ui.add(egui::Label::new(RichText::new(crate::lang_packs::prod_name_by_id(state.data.selected_language, &item.product_id, &item.name)).size(11.0).color(palette.text_subtle)).truncate());
                                    });
                                });
                            }
                        });
                    });
                });
                ui.add_space(12.0);
                // Tinted footer bar with total + Details > pill
                egui::Frame::new()
                    .fill(if palette.is_dark { palette.accent_tint10 } else { palette.soft_bg })
                    .corner_radius(14.0)
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (wr, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
                            paint_icon(ui.painter(), Icon::Wallet, wr.center(), 18.0, palette.accent);
                            ui.label(bold_text(crate::formatters::format_inr(order.total), 18.0, palette.accent));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                egui::Frame::new().fill(palette.accent).corner_radius(12.0).inner_margin(egui::Margin::symmetric(12, 6)).show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(bold_text(tr(state.data.selected_language).details, 13.0, Color32::WHITE));
                                        let (cr, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                                        paint_icon(ui.painter(), Icon::ChevronRight, cr.center(), 14.0, Color32::WHITE);
                                    });
                                });
                            });
                        });
                    });
            })
            .response
            .interact(Sense::click());
        if card_resp.clicked() {
            state.haptic(HapticEvent::Light);
            state.open_overlay(Overlay::OrderDetails(idx));
        }
        ui.add_space(14.0);
    }
}

fn render_wishlist_tab(ui: &mut Ui, state: &mut AppState, loader: &mut ImageLoader, palette: &Palette) {
    if state.data.wishlist_ids.is_empty() {
        ui.vertical_centered(|ui| {
            ui.add_space(50.0);
            let (ir, _) = ui.allocate_exact_size(vec2(64.0, 64.0), Sense::hover());
            paint_icon(ui.painter(), Icon::HeartOutline, ir.center(), 58.0, if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 51) } else { Color32::from_rgb(221, 221, 221) });
            ui.add_space(12.0);
            ui.label(bold_text(tr(state.data.selected_language).empty_wishlist, 18.0, palette.text));
            ui.label(RichText::new(crate::lang_packs::tx(state.data.selected_language, "Add items to your wishlist by tapping the heart icon on products you love")).size(14.0).color(palette.text_subtle));
        });
        return;
    }
    let ids = state.data.wishlist_ids.clone();
    for id in ids {
        if let Some(p) = find_product(&id) {
            egui::Frame::new()
                .fill(palette.surface_elevated)
                .corner_radius(20.0)
                .stroke(Stroke::new(1.0, palette.border))
                .inner_margin(0.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let (ir, ir_resp) = ui.allocate_exact_size(vec2(ui.available_width(), 190.0), Sense::click());
                    paint_cached_image(ui, loader, &query_url(p.image_query, palette.is_dark), ir, 20.0, 255, 480, Color32::from_rgb(38, 38, 38));
                    if ir_resp.clicked() {
                        state.haptic(HapticEvent::Light);
                        state.open_overlay(Overlay::ProductDetails(p.id));
                    }
                    egui::Frame::new().inner_margin(14.0).show(ui, |ui| {
                        ui.label(bold_text(crate::lang_packs::prod_name(state.data.selected_language, p), 18.0, palette.text));
                        ui.add_space(4.0);
                        ui.label(bold_text(crate::formatters::format_inr(p.discounted_price()), 16.0, palette.accent));
                        ui.add_space(12.0);
                        let bw = ((ui.available_width() - 10.0) * 0.5).max(100.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                            if icon_pill(ui, bw, 42.0, if palette.is_dark { Color32::from_rgb(51, 51, 51) } else { Color32::from_rgb(245, 245, 245) }, ORANGE, None, Icon::HeartDislike, "Remove", 12.0) {
                                state.haptic(HapticEvent::Medium);
                                state.toggle_wishlist(p);
                            }
                            if icon_pill(ui, bw, 42.0, palette.accent, Color32::WHITE, None, Icon::Cart, "Move to Cart", 12.0) {
                                state.haptic(HapticEvent::Medium);
                                state.add_or_increment_cart(p);
                                state.toggle_wishlist(p);
                            }
                        });
                    });
                });
            ui.add_space(14.0);
        }
    }
}

fn render_account_tab(ui: &mut Ui, state: &mut AppState, loader: &mut ImageLoader, palette: &Palette) {
    let t = tr(state.data.selected_language);
    ui.label(bold_text(t.account_info, 20.0, palette.text));
    ui.add_space(14.0);

    // Exact JS Account Information card (matches final_step_60.png!)
    let card_w = (ui.available_width() - 42.0).max(180.0);
    egui::Frame::new()
        .fill(palette.surface)
        .corner_radius(22.0)
        .stroke(Stroke::new(1.0, palette.border))
        .inner_margin(20.0)
        .show(ui, |ui| {
            ui.set_width(card_w);
            ui.horizontal(|ui| {
                let (ar, _) = ui.allocate_exact_size(vec2(80.0, 80.0), Sense::hover());
                ui.painter().circle_filled(ar.center(), 40.0, if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 26) } else { Color32::from_rgb(245, 245, 245) });
                if let Some(ref url) = state.data.avatar_url {
                    if !url.is_empty() {
                        paint_cached_image(ui, loader, url, ar, 40.0, 255, 160, Color32::from_rgb(48, 48, 48));
                    } else {
                        paint_icon(ui.painter(), Icon::Person, ar.center(), 38.0, palette.icon_muted);
                    }
                } else {
                    paint_icon(ui.painter(), Icon::Person, ar.center(), 38.0, palette.icon_muted);
                }
                ui.painter().circle_stroke(ar.center(), 40.0, Stroke::new(3.0, palette.accent));
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.set_max_width((card_w - 96.0).max(100.0));
                    ui.label(bold_text(&state.data.account_name, 22.0, palette.text));
                    ui.horizontal(|ui| {
                        let (mr, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                        paint_icon(ui.painter(), Icon::Mail, mr.center(), 15.0, palette.text_subtle);
                        let email_txt = if state.data.account_email.is_empty() { "No email set" } else { &state.data.account_email };
                        ui.add(egui::Label::new(RichText::new(email_txt).size(14.0).color(palette.text_subtle)).wrap());
                    });
                });
            });
            ui.add_space(16.0);
            ui.painter().line_segment(
                [pos2(ui.min_rect().left(), ui.cursor().top()), pos2(ui.min_rect().left() + card_w, ui.cursor().top())],
                Stroke::new(1.0, palette.border),
            );
            ui.add_space(14.0);
            let sw = card_w / 3.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                for (lbl, cnt) in [
                    ("Orders", state.data.orders.len()),
                    ("Wishlist", state.data.wishlist_ids.len()),
                    ("Transactions", state.data.qwik_transactions.len()),
                ] {
                    ui.allocate_ui(vec2(sw, 44.0), |ui| {
                        ui.vertical_centered(|ui| {
                            ui.label(bold_text(cnt.to_string(), 20.0, palette.text));
                            ui.label(RichText::new(lbl).size(13.0).color(palette.text_subtle));
                        });
                    });
                }
            });
        });
    ui.add_space(16.0);

    // Exact JS Login or Sign Up card (matches final_step_60.png!)
    egui::Frame::new()
        .fill(palette.surface)
        .corner_radius(22.0)
        .stroke(Stroke::new(1.0, palette.border))
        .inner_margin(20.0)
        .show(ui, |ui| {
            ui.set_width(card_w);
            ui.label(bold_text(crate::lang_packs::tx(state.data.selected_language, "Login or Sign Up"), 19.0, palette.text));
            ui.add_space(14.0);
            let bw = ((card_w - 12.0) * 0.5).max(100.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(12.0, 0.0);
                if icon_pill(ui, bw, 48.0, palette.accent, Color32::WHITE, None, Icon::LogIn, "Login", 12.0) {
                    state.haptic(HapticEvent::Medium);
                    state.login_step = LoginStep::Email;
                    state.auth_is_signup = false;
                    state.login_password.clear();
                    state.login_password_confirm.clear();
                    state.auth_last_error.clear();
                    state.open_overlay(Overlay::EmailLogin);
                }
                if icon_pill(
                    ui,
                    bw,
                    48.0,
                    if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 26) } else { Color32::from_rgb(245, 245, 245) },
                    palette.accent,
                    Some(palette.accent),
                    Icon::PersonAdd,
                    "Sign Up",
                    12.0,
                ) {
                    state.haptic(HapticEvent::Medium);
                    state.open_overlay(Overlay::Signup);
                }
            });
        });
    ui.add_space(16.0);

    // Exact JS Account Settings card (5 rows with tinted pill badges!)
    let notif_badge = if state.data.account_email.is_empty() { "Setup Email" } else { "Active" };
    let sec_badge = if let Some(ref sess) = state.auth_session {
        if sess.email_verified { "Verified" } else { "Verify Email" }
    } else if state.data.account_email == "guest@quake.local" {
        "Guest Local"
    } else if state.auth_config.is_configured() {
        "Ready"
    } else {
        "Setup Auth"
    };
    let rows = [
        (Icon::Person, "Edit Profile", "Change your name and profile picture", "Basic Info", 0u8),
        (Icon::Bell, t.notifications, "Manage your notification preferences", notif_badge, 1u8),
        (Icon::Lock, "Security", "Email login, verification & provider keys", sec_badge, 2u8),
        (Icon::Language, t.language_label, "Change app language", state.data.selected_language.label(), 3u8),
        (Icon::Shield, "Privacy", "Manage your privacy settings", "Standard", 4u8),
    ];
    egui::Frame::new()
        .fill(palette.surface)
        .corner_radius(22.0)
        .stroke(Stroke::new(1.0, palette.border))
        .inner_margin(20.0)
        .show(ui, |ui| {
            ui.set_width(card_w);
            ui.label(bold_text(t.account_settings, 19.0, palette.text));
            ui.add_space(12.0);
            let row_inner_w = (card_w - 30.0).max(150.0);
            let txt_w = (row_inner_w - 44.0 - 24.0 - 16.0).max(80.0);
            for (ic, title, sub, badge, code) in rows {
                let resp = egui::Frame::new()
                    .fill(if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 8) } else { Color32::from_rgb(248, 248, 248) })
                    .corner_radius(16.0)
                    .stroke(Stroke::new(1.0, palette.border))
                    .inner_margin(14.0)
                    .show(ui, |ui| {
                        ui.set_width(row_inner_w);
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
                            ui.painter().circle_filled(ir.center(), 22.0, palette.accent_tint15);
                            paint_icon(ui.painter(), ic, ir.center(), 22.0, palette.accent);
                            ui.allocate_ui(vec2(txt_w, 44.0), |ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(txt_w);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(bold_text(crate::lang_packs::tx(state.data.selected_language, title), 15.0, palette.text));
                                        egui::Frame::new()
                                            .fill(palette.accent_tint15)
                                            .corner_radius(10.0)
                                            .inner_margin(egui::Margin::symmetric(8, 2))
                                            .show(ui, |ui| {
                                                ui.label(bold_text(crate::lang_packs::tx(state.data.selected_language, badge), 11.0, palette.accent));
                                            });
                                    });
                                    ui.add(egui::Label::new(RichText::new(crate::lang_packs::tx(state.data.selected_language, sub)).size(12.0).color(palette.text_subtle)).wrap());
                                });
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let (cr, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
                                paint_icon(ui.painter(), Icon::ChevronRight, cr.center(), 18.0, alpha(palette.accent, 178));
                            });
                        });
                    })
                    .response
                    .interact(Sense::click());
                if resp.clicked() {
                    state.haptic(HapticEvent::Light);
                    match code {
                        0 => state.edit_menu_open = true,
                        1 => state.open_overlay(Overlay::Notifications),
                        2 => state.open_overlay(Overlay::Security),
                        3 => state.open_overlay(Overlay::Language),
                        _ => state.show_toast("Privacy", "Local-first storage with 0600 private session files.", false),
                    }
                }
                ui.add_space(10.0);
            }
        });
    ui.add_space(16.0);

    // App Information card + live Rust image cache metrics
    let stats = loader.stats();
    let hit_rate = if stats.hits + stats.misses > 0 {
        (stats.hits as f64 / (stats.hits + stats.misses) as f64) * 100.0
    } else {
        100.0
    };
    egui::Frame::new()
        .fill(palette.surface_subtle)
        .corner_radius(15.0)
        .inner_margin(15.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(bold_text(t.app_info, 16.0, palette.text));
            ui.add_space(6.0);
            info_row(ui, "Version", APP_VERSION, palette, true);
            info_row(ui, "Build", APP_BUILD, palette, true);
            info_row(ui, "Device ID", &state.data.device_id, palette, true);
            info_row(ui, "Engine", "Pure Rust (egui/eframe)", palette, true);
            info_row(
                ui,
                "Image Cache",
                &format!("{} L1 | {} L2 ({:.1} MB, {:.0}% hit)", stats.memory_textures, stats.disk_files, stats.disk_bytes as f64 / (1024.0 * 1024.0), hit_rate),
                palette,
                false,
            );
            ui.add_space(10.0);
            let bw = ((ui.available_width() - 10.0) * 0.5).max(100.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                if icon_pill(ui, bw, 36.0, palette.accent_tint10, palette.accent, Some(palette.accent), Icon::Sparkles, "Retry Failed", 10.0) {
                    state.haptic(HapticEvent::Light);
                    loader.retry_failed();
                    state.show_toast("Image Loader", "Queued failed images for retry.", false);
                }
                if icon_pill(ui, bw, 36.0, alpha(RED, 28), RED, Some(RED), Icon::Trash, "Clear Cache", 10.0) {
                    state.haptic(HapticEvent::Medium);
                    loader.clear_cache();
                    state.show_toast("Cache Cleared", "Freed L1 GPU and L2 disk caches.", false);
                }
            });
        });
    ui.add_space(16.0);

    // Soft-red Logout button
    if icon_pill(
        ui,
        ui.available_width(),
        48.0,
        if palette.is_dark { alpha(RED, 31) } else { Color32::from_rgb(255, 235, 238) },
        RED,
        None,
        Icon::Logout,
        t.logout,
        15.0,
    ) {
        state.haptic(HapticEvent::Strong);
        state.open_overlay(Overlay::LogoutConfirm);
    }
}

fn info_row(ui: &mut Ui, k: &str, v: &str, palette: &Palette, divider: bool) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(k).size(13.0).color(palette.text_subtle));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(bold_text(v, 13.0, palette.text));
        });
    });
    if divider {
        ui.add_space(4.0);
        ui.painter().line_segment(
            [pos2(ui.min_rect().left(), ui.cursor().top()), pos2(ui.min_rect().left() + ui.available_width(), ui.cursor().top())],
            Stroke::new(1.0, palette.border),
        );
        ui.add_space(4.0);
    }
}

fn icon_pill(
    ui: &mut Ui,
    w: f32,
    h: f32,
    bg: Color32,
    fg: Color32,
    border: Option<Color32>,
    ic: Icon,
    label: &str,
    radius: f32,
) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    ui.painter().rect_filled(r, CornerRadius::same(radius as u8), bg);
    if let Some(bc) = border {
        ui.painter().rect_stroke(r, CornerRadius::same(radius as u8), Stroke::new(2.0, bc), egui::StrokeKind::Inside);
    }
    let galley = ui.painter().layout_no_wrap(label.to_owned(), bold_font(15.0), fg);
    let tw = 20.0 + 8.0 + galley.size().x;
    let sx = r.center().x - tw * 0.5;
    paint_icon(ui.painter(), ic, pos2(sx + 10.0, r.center().y), 19.0, fg);
    ui.painter().galley(pos2(sx + 28.0, r.center().y - galley.size().y * 0.5), galley, fg);
    resp.clicked()
}

pub fn render_edit_profile(ui: &mut Ui, state: &mut AppState, palette: &Palette) {
    let full = ui.available_rect_before_wrap();
    ui.painter().rect_filled(full, CornerRadius::ZERO, palette.bg);
    let (back, _) = crate::ui::widgets::screen_header(ui, tr(state.data.selected_language).edit_profile, palette.surface, palette.text_strong, Some(palette.border_strong), None);
    if back {
        state.haptic(HapticEvent::Light);
        state.close_overlay();
        return;
    }
    egui::Frame::new().inner_margin(20.0).show(ui, |ui| {
        ui.label(RichText::new(crate::lang_packs::tx(state.data.selected_language, "Display Name")).size(13.0).color(palette.text_muted));
        ui.add_space(4.0);
        let nr = ui.add(egui::TextEdit::singleline(&mut state.edit_name_buf).hint_text("Your name").desired_width(f32::INFINITY));
        crate::ui::widgets::bind_native_input(ui, &nr, &mut state.edit_name_buf, "edit_prof_name", "Your name", 0, "Done", palette);
        ui.add_space(14.0);
        ui.label(RichText::new("Avatar Image URL (optional)").size(13.0).color(palette.text_muted));
        ui.add_space(4.0);
        let ar = ui.add(egui::TextEdit::singleline(&mut state.edit_avatar_buf).hint_text("https://...").desired_width(f32::INFINITY));
        crate::ui::widgets::bind_native_input(ui, &ar, &mut state.edit_avatar_buf, "edit_prof_avatar", "https://...", 0, "Done", palette);
        ui.add_space(22.0);
        if icon_pill(ui, ui.available_width(), 48.0, palette.accent, Color32::WHITE, None, Icon::Check, "Save Changes", 14.0) {
            let name = state.edit_name_buf.trim();
            if name.is_empty() {
                state.haptic(HapticEvent::Error);
                state.show_toast("Invalid Name", "Display name cannot be empty.", true);
            } else {
                state.haptic(HapticEvent::Success);
                state.data.account_name = name.to_owned();
                let av = state.edit_avatar_buf.trim();
                state.data.avatar_url = if av.is_empty() { None } else { Some(av.to_owned()) };
                state.persist();
                state.show_toast("Saved", "Profile updated.", false);
                state.close_overlay();
            }
        }
    });
}

/// Exact JS LogoutModal: centered card, "Are you sure you want to logout?", Yes (accent) / No (muted).
pub fn render_logout_confirm(ui: &mut Ui, state: &mut AppState, palette: &Palette) {
    let full = ui.available_rect_before_wrap();
    ui.painter().rect_filled(full, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(0, 0, 0, 128));
    let card_r = Rect::from_center_size(full.center(), vec2((full.width() - 40.0).min(400.0), 184.0));
    ui.painter().rect_filled(card_r, CornerRadius::same(20), palette.surface);

    ui.scope_builder(egui::UiBuilder::new().max_rect(card_r.shrink(20.0)), |ui| {
        ui.vertical_centered(|ui| {
            ui.label(bold_text(crate::lang_packs::tx(state.data.selected_language, "Are you sure you want to logout?"), 20.0, palette.text));
            ui.add_space(10.0);
            ui.label(RichText::new(crate::lang_packs::tx(state.data.selected_language, "This will clear your email and account settings.")).size(14.0).color(palette.text_subtle));
            ui.add_space(20.0);
            let bw = ((ui.available_width() - 12.0) * 0.5).max(90.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(12.0, 0.0);
                if ui.add(egui::Button::new(bold_text(crate::lang_packs::tx(state.data.selected_language, "Yes"), 15.0, Color32::WHITE)).fill(palette.accent).corner_radius(10.0).min_size(vec2(bw, 44.0))).clicked() {
                    state.haptic(HapticEvent::Strong);
                    state.logout();
                    state.overlay = Overlay::None;
                    state.overlay_stack.clear();
                }
                if ui.add(egui::Button::new(bold_text(crate::lang_packs::tx(state.data.selected_language, "No"), 15.0, palette.text)).fill(if palette.is_dark { Color32::from_rgb(51, 51, 51) } else { Color32::from_rgb(240, 240, 240) }).corner_radius(10.0).min_size(vec2(bw, 44.0))).clicked() {
                    state.haptic(HapticEvent::Light);
                    state.close_overlay();
                }
            });
        });
    });
}

/// Exact JS SignupOverlay: clean surface, 80x80 icon circle, Create Account 32px, Google/Email/Phone cards, divider "or", Continue as Guest.
pub fn render_signup(ui: &mut Ui, state: &mut AppState, palette: &Palette) {
    let full = ui.available_rect_before_wrap();
    let top_in = safe_top(ui);
    ui.painter().rect_filled(full, CornerRadius::ZERO, palette.surface);

    let close_r = Rect::from_center_size(pos2(full.right() - 32.0, full.top() + top_in + 28.0), vec2(44.0, 44.0));
    ui.painter().circle_filled(close_r.center(), 20.0, if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 26) } else { Color32::from_rgba_unmultiplied(0, 0, 0, 15) });
    paint_icon(ui.painter(), Icon::Close, close_r.center(), 22.0, palette.text);
    if ui.interact(close_r, ui.scope_id().with("su_close"), Sense::click()).clicked() {
        state.haptic(HapticEvent::Light);
        state.close_overlay();
        return;
    }

    ui.scope_builder(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(full.left() + 28.0, full.top() + top_in + 24.0), pos2(full.right() - 28.0, full.bottom() - 24.0))), |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(56.0);
            let (ir, _) = ui.allocate_exact_size(vec2(80.0, 80.0), Sense::hover());
            ui.painter().circle_filled(ir.center(), 40.0, palette.accent_tint20);
            paint_icon(ui.painter(), Icon::PersonAdd, ir.center(), 38.0, palette.accent);
            ui.add_space(24.0);
            ui.label(bold_text("Create Account", 32.0, palette.text));
            ui.add_space(8.0);
            ui.label(RichText::new("Join our community and discover amazing products").size(16.0).color(palette.text_muted));
            ui.add_space(32.0);

            let opt_w = ui.available_width().min(320.0);
            for (ic, col, lbl, code) in [
                (Icon::Google, Color32::from_rgb(219, 68, 55), "Continue with Google", 0u8),
                (Icon::Mail, BLUE, "Continue with Email", 1u8),
                (Icon::Phone, GREEN, "Continue with Phone", 2u8),
            ] {
                let (or, resp) = ui.allocate_exact_size(vec2(opt_w, 64.0), Sense::click());
                ui.painter().rect_filled(or, CornerRadius::same(16), if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 13) } else { Color32::WHITE });
                ui.painter().rect_stroke(or, CornerRadius::same(16), Stroke::new(1.0, palette.border), egui::StrokeKind::Inside);
                let ic_c = pos2(or.left() + 36.0, or.center().y);
                ui.painter().circle_filled(ic_c, 20.0, alpha(col, 24));
                paint_icon(ui.painter(), ic, ic_c, 20.0, col);
                ui.painter().text(pos2(or.left() + 68.0, or.center().y), Align2::LEFT_CENTER, lbl, bold_font(16.0), palette.text);
                paint_icon(ui.painter(), Icon::ChevronRight, pos2(or.right() - 22.0, or.center().y), 18.0, if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 76) } else { Color32::from_rgb(153, 153, 153) });
                if resp.clicked() {
                    state.haptic(HapticEvent::Medium);
                    match code {
                        1 => {
                            state.login_step = LoginStep::Email;
                            state.auth_is_signup = true;
                            state.login_password.clear();
                            state.login_password_confirm.clear();
                            state.auth_last_error.clear();
                            state.open_overlay(Overlay::EmailLogin);
                        }
                        0 => state.show_toast("Coming Soon", "Google sign up will be available soon!", false),
                        _ => state.show_toast("Coming Soon", "Phone number sign up will be available soon!", false),
                    }
                }
                ui.add_space(12.0);
            }

            // "or" divider
            let (dr, _) = ui.allocate_exact_size(vec2(opt_w, 32.0), Sense::hover());
            ui.painter().line_segment([pos2(dr.left(), dr.center().y), pos2(dr.center().x - 20.0, dr.center().y)], Stroke::new(1.0, palette.border));
            ui.painter().text(dr.center(), Align2::CENTER_CENTER, "or", FontId::proportional(14.0), palette.text_subtle);
            ui.painter().line_segment([pos2(dr.center().x + 20.0, dr.center().y), pos2(dr.right(), dr.center().y)], Stroke::new(1.0, palette.border));
            ui.add_space(10.0);

            if icon_pill(ui, opt_w, 54.0, palette.accent, Color32::WHITE, None, Icon::Person, "Continue as Guest", 16.0) {
                state.haptic(HapticEvent::Success);
                state.data.account_name = "Guest".to_owned();
                state.data.account_email = "guest@quake.local".to_owned();
                state.persist();
                state.show_toast("Guest Mode", "Browsing locally without cloud account sync.", false);
                state.overlay = Overlay::None;
                state.overlay_stack.clear();
            }
            ui.add_space(24.0);
            ui.label(
                RichText::new("By continuing, you agree to our Terms of Service and acknowledge that you have read our Privacy Policy")
                    .size(13.0)
                    .color(palette.text_subtle),
            );
        });
    });
}

fn render_provider_config_card(ui: &mut Ui, state: &mut AppState, fw: f32, palette: &Palette) {
    let configured = state.auth_config.is_configured();
    let status_col = if configured { GREEN } else { Color32::from_rgb(245, 158, 11) };
    let status_text = if configured {
        "Live Firebase Auth Connected (HTTPS)"
    } else {
        "Auth Provider Not Connected"
    };
    let proj_info = state.auth_config.effective_project_id();

    egui::Frame::new()
        .fill(alpha(status_col, 24))
        .corner_radius(14.0)
        .stroke(Stroke::new(1.0, alpha(status_col, 90)))
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.set_width((fw - 24.0).max(160.0));
            ui.horizontal(|ui| {
                let (ir, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                paint_icon(ui.painter(), if configured { Icon::Shield } else { Icon::Warning }, ir.center(), 16.0, status_col);
                ui.vertical(|ui| {
                    ui.label(bold_text(status_text, 12.5, status_col));
                    if configured {
                        let detail = match proj_info {
                            Some(ref pid) => format!("Project: {pid} • DB: {} • Enumeration protection & password policy enforced.", state.auth_config.effective_firestore_db()),
                            None => "Custom HTTPS Auth provider active.".to_owned(),
                        };
                        ui.add(egui::Label::new(RichText::new(detail).size(11.0).color(palette.text_muted)).wrap());
                    } else {
                        ui.add(egui::Label::new(RichText::new("Real verification links & login require a Firebase Web API Key (saved privately with 0600 permissions). No fake OTPs are used.").size(11.0).color(palette.text_muted)).wrap());
                    }
                });
            });
            ui.add_space(6.0);
            let toggle_lbl = if state.auth_show_config { "Hide Provider Setup" } else if configured { "Override Provider Key" } else { "Configure Firebase Web API Key" };
            if ui.add(egui::Button::new(bold_text(toggle_lbl, 11.5, palette.accent)).fill(Color32::TRANSPARENT).stroke(Stroke::new(1.0, alpha(palette.accent, 110))).corner_radius(8.0)).clicked() {
                state.haptic(HapticEvent::Selection);
                state.auth_show_config = !state.auth_show_config;
            }
            if state.auth_show_config {
                ui.add_space(8.0);
                let ak = ui.add(egui::TextEdit::singleline(&mut state.auth_api_key_draft).password(true).hint_text("Firebase Web API Key (AIza...)").desired_width(fw - 28.0).margin(vec2(10.0, 9.0)));
                crate::ui::widgets::bind_native_input(ui, &ak, &mut state.auth_api_key_draft, "auth_api_key", "Firebase Web API Key (AIza...)", crate::platform::INPUT_PASSWORD, "Done", palette);
                ui.add_space(6.0);
                let ab = ui.add(egui::TextEdit::singleline(&mut state.auth_base_url_draft).hint_text("Optional HTTPS Auth Base URL").desired_width(fw - 28.0).margin(vec2(10.0, 9.0)));
                crate::ui::widgets::bind_native_input(ui, &ab, &mut state.auth_base_url_draft, "auth_base_url", "Optional HTTPS Auth Base URL", 0, "Done", palette);
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.add(egui::Button::new(bold_text("Save Config", 12.0, Color32::WHITE)).fill(palette.accent).corner_radius(8.0).min_size(vec2(108.0, 32.0))).clicked() {
                        let base_trim = state.auth_base_url_draft.trim().to_owned();
                        if !base_trim.is_empty() && !base_trim.starts_with("https://") {
                            state.haptic(HapticEvent::Error);
                            state.show_toast("HTTPS Required", "Auth endpoint must start with https://", true);
                        } else {
                            let cfg = auth::AuthConfig {
                                api_key: state.auth_api_key_draft.trim().to_owned(),
                                custom_base_url: base_trim,
                            };
                            auth::save_config(&cfg);
                            let ready = cfg.is_configured();
                            state.auth_config = cfg;
                            state.auth_show_config = false;
                            state.haptic(HapticEvent::Success);
                            state.show_toast(
                                if ready { "Provider Saved" } else { "Provider Cleared" },
                                if ready { "Saved privately (0600). Live email auth enabled." } else { "Removed runtime Auth key." },
                                false,
                            );
                        }
                    }
                    if configured && ui.add(egui::Button::new(bold_text("Clear", 12.0, Color32::from_rgb(248, 113, 113))).fill(Color32::TRANSPARENT).stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(248, 113, 113, 120))).corner_radius(8.0).min_size(vec2(72.0, 32.0))).clicked() {
                        let cfg = auth::AuthConfig::default();
                        auth::save_config(&cfg);
                        state.auth_config = cfg;
                        state.auth_api_key_draft.clear();
                        state.auth_base_url_draft.clear();
                        state.show_toast("Cleared", "Auth provider configuration removed.", false);
                    }
                });
            }
        });
}

/// Hardened HTTPS Email Login & Registration screen (no fake OTP codes).
pub fn render_email_login(ui: &mut Ui, state: &mut AppState, palette: &Palette) {
    let full = ui.available_rect_before_wrap();
    let top_in = safe_top(ui);
    let bot_in = safe_bottom(ui);
    ui.painter().rect_filled(full, CornerRadius::ZERO, palette.surface);

    let back_r = Rect::from_center_size(pos2(full.left() + 32.0, full.top() + top_in + 28.0), vec2(44.0, 44.0));
    ui.painter().circle_filled(back_r.center(), 20.0, if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 26) } else { Color32::from_rgba_unmultiplied(0, 0, 0, 13) });
    paint_icon(ui.painter(), Icon::Back, back_r.center(), 22.0, palette.text);
    if ui.interact(back_r, ui.scope_id().with("el_back"), Sense::click()).clicked() {
        state.haptic(HapticEvent::Light);
        state.login_password.clear();
        state.login_password_confirm.clear();
        state.close_overlay();
        return;
    }

    let pending_label = state.auth_pending.as_ref().map(|p| p.label);
    if pending_label.is_some() {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(60));
    }
    let now = now_secs();
    let lockout_secs = state.auth_limiter.remaining_lockout_secs(now);
    if lockout_secs > 0 {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
    }

    let area = Rect::from_min_max(pos2(full.left() + 24.0, full.top() + top_in + 56.0), pos2(full.right() - 24.0, full.bottom() - bot_in - 16.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
        ScrollArea::vertical().id_salt("el_scroll").show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(16.0);
                let fw = ui.available_width().min(340.0);
                match state.login_step {
                    LoginStep::Email => {
                        let (ir, _) = ui.allocate_exact_size(vec2(72.0, 72.0), Sense::hover());
                        ui.painter().circle_filled(ir.center(), 36.0, palette.accent_tint20);
                        paint_icon(ui.painter(), Icon::Mail, ir.center(), 34.0, palette.accent);
                        ui.add_space(16.0);
                        ui.label(bold_text(if state.auth_is_signup { "Create Account" } else { "Sign In" }, 28.0, palette.text));
                        ui.add_space(4.0);
                        ui.label(RichText::new("Secure HTTPS email authentication").size(14.0).color(palette.text_muted));
                        ui.add_space(14.0);

                        // Sign In / Create Account segmented toggle
                        ui.allocate_ui(vec2(fw, 40.0), |ui| {
                            egui::Frame::new()
                                .fill(if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 12) } else { Color32::from_rgb(240, 240, 244) })
                                .corner_radius(12.0)
                                .inner_margin(3.0)
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let hw = (fw - 10.0) * 0.5;
                                        for (is_su, lbl) in [(false, "Sign In"), (true, "Create Account")] {
                                            let active = state.auth_is_signup == is_su;
                                            let fill = if active { palette.accent } else { Color32::TRANSPARENT };
                                            let fg = if active { Color32::WHITE } else { palette.text_muted };
                                            if ui.add(egui::Button::new(bold_text(lbl, 13.0, fg)).fill(fill).corner_radius(9.0).min_size(vec2(hw, 32.0))).clicked() {
                                                state.haptic(HapticEvent::Selection);
                                                state.auth_is_signup = is_su;
                                                state.auth_last_error.clear();
                                            }
                                        }
                                    });
                                });
                        });
                        ui.add_space(12.0);
                        render_provider_config_card(ui, state, fw, palette);
                        ui.add_space(12.0);

                        if lockout_secs > 0 {
                            egui::Frame::new()
                                .fill(Color32::from_rgba_unmultiplied(239, 68, 68, 30))
                                .corner_radius(12.0)
                                .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(239, 68, 68, 120)))
                                .inner_margin(10.0)
                                .show(ui, |ui| {
                                    ui.set_width(fw - 20.0);
                                    ui.label(bold_text(format!("Too many failed attempts. Locked for {lockout_secs}s."), 12.5, Color32::from_rgb(248, 113, 113)));
                                });
                            ui.add_space(10.0);
                        }

                        if !state.auth_last_error.is_empty() {
                            ui.add(egui::Label::new(RichText::new(&state.auth_last_error).size(12.0).color(Color32::from_rgb(248, 113, 113))).wrap());
                            ui.add_space(8.0);
                        }

                        ui.allocate_ui(vec2(fw, 320.0), |ui| {
                            if state.auth_is_signup {
                                let ln = ui.add(egui::TextEdit::singleline(&mut state.login_name).hint_text("Full name (optional)").desired_width(fw).margin(vec2(14.0, 12.0)));
                                crate::ui::widgets::bind_native_input(ui, &ln, &mut state.login_name, "login_name", "Full name (optional)", 0, "Done", palette);
                                ui.add_space(10.0);
                            }
                            let le = ui.add(egui::TextEdit::singleline(&mut state.login_email).hint_text("Email address").desired_width(fw).margin(vec2(14.0, 12.0)));
                            crate::ui::widgets::bind_native_input(ui, &le, &mut state.login_email, "login_email", "Email address", crate::platform::INPUT_EMAIL, "Done", palette);
                            ui.add_space(10.0);
                            let lp = ui.add(egui::TextEdit::singleline(&mut state.login_password).password(true).hint_text("Password").desired_width(fw).margin(vec2(14.0, 12.0)));
                            crate::ui::widgets::bind_native_input(ui, &lp, &mut state.login_password, "login_password", "Password", crate::platform::INPUT_PASSWORD, "Done", palette);

                            if state.auth_is_signup {
                                ui.add_space(6.0);
                                let (score, lbl) = auth::password_strength_score(&state.login_password);
                                let bar_col = match score {
                                    0..=1 => Color32::from_rgb(248, 113, 113),
                                    2..=3 => Color32::from_rgb(251, 191, 36),
                                    _ => GREEN,
                                };
                                ui.horizontal(|ui| {
                                    let (br, _) = ui.allocate_exact_size(vec2((fw - 88.0).max(80.0), 5.0), Sense::hover());
                                    ui.painter().rect_filled(br, CornerRadius::same(3), Color32::from_rgba_unmultiplied(255, 255, 255, 24));
                                    let frac = (score as f32 / 5.0).clamp(0.0, 1.0);
                                    ui.painter().rect_filled(Rect::from_min_size(br.min, vec2(br.width() * frac, br.height())), CornerRadius::same(3), bar_col);
                                    ui.label(bold_text(lbl, 11.0, bar_col));
                                });
                                ui.add_space(8.0);
                                let lc = ui.add(egui::TextEdit::singleline(&mut state.login_password_confirm).password(true).hint_text("Confirm password").desired_width(fw).margin(vec2(14.0, 12.0)));
                                crate::ui::widgets::bind_native_input(ui, &lc, &mut state.login_password_confirm, "login_password_confirm", "Confirm password", crate::platform::INPUT_PASSWORD, "Done", palette);
                            }
                            ui.add_space(14.0);

                            let btn_lbl = if let Some(lbl) = pending_label {
                                lbl
                            } else if state.auth_is_signup {
                                "Create Account"
                            } else {
                                "Sign In"
                            };
                            let disabled = pending_label.is_some() || lockout_secs > 0;
                            let btn_col = if disabled { Color32::from_rgb(90, 96, 110) } else { palette.accent };
                            if icon_pill(ui, fw, 52.0, btn_col, Color32::WHITE, None, Icon::LogIn, btn_lbl, 15.5) && !disabled {
                                match auth::validate_email(&state.login_email) {
                                    Err(m) => {
                                        state.haptic(HapticEvent::Error);
                                        state.auth_last_error = m.to_owned();
                                        state.show_toast("Invalid Email", m, true);
                                    }
                                    Ok(email) => {
                                        if !state.auth_config.is_configured() {
                                            state.haptic(HapticEvent::Error);
                                            state.auth_show_config = true;
                                            state.auth_last_error = "Connect a Firebase Web API Key above to enable live email login.".to_owned();
                                            state.show_toast("Setup Required", "Add a Firebase Web API Key to sign in.", true);
                                        } else if state.auth_is_signup {
                                            if let Err(m) = auth::validate_password_strong(&state.login_password) {
                                                state.haptic(HapticEvent::Error);
                                                state.auth_last_error = m.to_owned();
                                                state.show_toast("Weak Password", m, true);
                                            } else if !auth::constant_time_eq(state.login_password.as_bytes(), state.login_password_confirm.as_bytes()) {
                                                state.haptic(HapticEvent::Error);
                                                state.auth_last_error = "Passwords do not match.".to_owned();
                                                state.show_toast("Mismatch", "Passwords do not match.", true);
                                            } else {
                                                let pw = std::mem::take(&mut state.login_password);
                                                state.login_password_confirm.clear();
                                                let nm = state.login_name.trim().to_owned();
                                                state.login_email = email.clone();
                                                state.auth_last_error.clear();
                                                state.auth_pending = Some(auth::spawn_sign_up(state.auth_config.clone(), email, pw, nm));
                                            }
                                        } else if let Err(m) = auth::validate_password_login(&state.login_password) {
                                            state.haptic(HapticEvent::Error);
                                            state.auth_last_error = m.to_owned();
                                            state.show_toast("Password Required", m, true);
                                        } else {
                                            let pw = std::mem::take(&mut state.login_password);
                                            state.login_email = email.clone();
                                            state.auth_last_error.clear();
                                            state.auth_pending = Some(auth::spawn_sign_in(state.auth_config.clone(), email, pw));
                                        }
                                    }
                                }
                            }

                            if !state.auth_is_signup {
                                ui.add_space(10.0);
                                ui.vertical_centered(|ui| {
                                    if ui.add(egui::Button::new(RichText::new("Forgot password? Send reset link").size(12.5).color(palette.accent)).fill(Color32::TRANSPARENT)).clicked() && pending_label.is_none() {
                                        match auth::validate_email(&state.login_email) {
                                            Err(m) => {
                                                state.show_toast("Enter Email First", m, true);
                                            }
                                            Ok(email) => {
                                                if !state.auth_config.is_configured() {
                                                    state.auth_show_config = true;
                                                    state.show_toast("Setup Required", "Configure your Firebase Web API Key first.", true);
                                                } else {
                                                    state.haptic(HapticEvent::Light);
                                                    state.auth_pending = Some(auth::spawn_password_reset(state.auth_config.clone(), email));
                                                }
                                            }
                                        }
                                    }
                                });
                            }
                        });
                    }
                    LoginStep::VerifyEmail => {
                        let (ir, _) = ui.allocate_exact_size(vec2(80.0, 80.0), Sense::hover());
                        ui.painter().circle_filled(ir.center(), 40.0, palette.accent_tint20);
                        paint_icon(ui.painter(), Icon::Mail, ir.center(), 38.0, palette.accent);
                        ui.add_space(20.0);
                        ui.label(bold_text("Verify Your Email", 28.0, palette.text));
                        ui.add_space(8.0);
                        ui.add(egui::Label::new(RichText::new(format!("We sent a verification link to {}. Open it in your inbox, then tap Check Status below.", state.data.account_email)).size(14.0).color(palette.text_muted)).wrap());
                        ui.add_space(24.0);
                        if icon_pill(ui, fw, 52.0, palette.accent, Color32::WHITE, None, Icon::CheckCircle, pending_label.unwrap_or("I've Verified — Check Status"), 15.0) && pending_label.is_none() {
                            if let Some(sess) = state.auth_session.clone() {
                                state.haptic(HapticEvent::Medium);
                                state.auth_pending = Some(auth::spawn_refresh_account(state.auth_config.clone(), sess));
                            }
                        }
                        ui.add_space(12.0);
                        if icon_pill(ui, fw, 46.0, Color32::TRANSPARENT, palette.accent, Some(palette.accent), Icon::Mail, "Resend Verification Email", 14.0) && pending_label.is_none() {
                            if let Some(sess) = state.auth_session.clone() {
                                state.haptic(HapticEvent::Light);
                                state.auth_pending = Some(auth::spawn_send_verification(state.auth_config.clone(), sess.id_token, sess.email));
                            }
                        }
                        ui.add_space(10.0);
                        if ui.add(egui::Button::new(RichText::new("Sign out & use another email").size(12.5).color(palette.text_subtle)).fill(Color32::TRANSPARENT)).clicked() {
                            state.logout();
                            state.login_step = LoginStep::Email;
                        }
                    }
                    LoginStep::Setup => {
                        let (ir, _) = ui.allocate_exact_size(vec2(108.0, 108.0), Sense::hover());
                        ui.painter().circle_filled(ir.center(), 54.0, palette.accent_tint20);
                        ui.painter().circle_stroke(ir.center(), 54.0, Stroke::new(2.0, palette.accent));
                        paint_icon(ui.painter(), Icon::Camera, ir.center(), 36.0, palette.accent);
                        ui.add_space(20.0);
                        ui.label(bold_text("Complete Profile", 28.0, palette.text));
                        ui.add_space(6.0);
                        ui.label(RichText::new("Email verified! Choose your display name.").size(14.0).color(GREEN));
                        ui.add_space(20.0);
                        ui.allocate_ui(vec2(fw, 180.0), |ui| {
                            let sn = ui.add(egui::TextEdit::singleline(&mut state.login_name).hint_text("Enter your name").desired_width(fw).margin(vec2(14.0, 13.0)));
                            crate::ui::widgets::bind_native_input(ui, &sn, &mut state.login_name, "signup_name", "Enter your name", 0, "Done", palette);
                            ui.add_space(12.0);
                            let sa = ui.add(egui::TextEdit::singleline(&mut state.login_avatar_url).hint_text("Avatar URL (optional)").desired_width(fw).margin(vec2(14.0, 13.0)));
                            crate::ui::widgets::bind_native_input(ui, &sa, &mut state.login_avatar_url, "signup_avatar", "Avatar URL (optional)", 0, "Done", palette);
                            ui.add_space(15.0);
                            if icon_pill(ui, fw, 52.0, palette.accent, Color32::WHITE, None, Icon::Check, "Finish Setup", 15.5) {
                                if state.login_name.trim().is_empty() {
                                    state.haptic(HapticEvent::Error);
                                    state.show_toast("Error", "Please enter your name", true);
                                } else {
                                    state.haptic(HapticEvent::Success);
                                    state.data.account_name = state.login_name.trim().to_owned();
                                    let av = state.login_avatar_url.trim();
                                    state.data.avatar_url = if av.is_empty() { None } else { Some(av.to_owned()) };
                                    state.persist();
                                    if state.auth_session.as_ref().is_some_and(|s| s.email_verified) {
                                        state.sync_cloud_profile();
                                    }
                                    state.show_toast_with_details(
                                        "Welcome!",
                                        "",
                                        false,
                                        vec![
                                            ("Name".to_owned(), state.data.account_name.clone()),
                                            ("Email".to_owned(), state.data.account_email.clone()),
                                            ("Status".to_owned(), "Verified".to_owned()),
                                        ],
                                    );
                                    state.overlay = Overlay::None;
                                    state.overlay_stack.clear();
                                }
                            }
                        });
                    }
                }
            });
        });
    });
}

/// Dedicated Security & Session console reachable from Profile -> Account Settings -> Security.
pub fn render_security_screen(ui: &mut Ui, state: &mut AppState, palette: &Palette) {
    let full = ui.available_rect_before_wrap();
    let top_in = safe_top(ui);
    let bot_in = safe_bottom(ui);
    ui.painter().rect_filled(full, CornerRadius::ZERO, palette.bg);

    let hdr = Rect::from_min_size(full.min, vec2(full.width(), top_in + 62.0));
    paint_vertical_gradient(ui.painter(), hdr, palette.accent, palette.bg);
    let back_r = Rect::from_center_size(pos2(hdr.left() + 30.0, hdr.top() + top_in + 31.0), vec2(40.0, 40.0));
    paint_icon(ui.painter(), Icon::Back, back_r.center(), 22.0, Color32::WHITE);
    if ui.interact(back_r, ui.scope_id().with("sec_back"), Sense::click()).clicked() {
        state.haptic(HapticEvent::Light);
        state.close_overlay();
        return;
    }
    ui.painter().text(pos2(hdr.left() + 58.0, hdr.top() + top_in + 31.0), Align2::LEFT_CENTER, "Account Security", bold_font(20.0), Color32::WHITE);

    let area = Rect::from_min_max(pos2(full.left() + 18.0, hdr.bottom() + 14.0), pos2(full.right() - 18.0, full.bottom() - bot_in - 16.0));
    let fw = area.width().min(420.0);
    let pending_busy = state.auth_pending.is_some();
    if pending_busy {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(60));
    }

    ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
        ScrollArea::vertical().id_salt("sec_scroll").show(ui, |ui| {
            // Live Session Status Card
            egui::Frame::new()
                .fill(palette.surface)
                .corner_radius(18.0)
                .stroke(Stroke::new(1.0, palette.border))
                .inner_margin(18.0)
                .show(ui, |ui| {
                    ui.set_width((fw - 36.0).max(160.0));
                    ui.label(bold_text("Authentication Status", 16.0, palette.text));
                    ui.add_space(10.0);
                    if let Some(ref sess) = state.auth_session {
                        let s_col = if sess.email_verified { GREEN } else { Color32::from_rgb(245, 158, 11) };
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Account:").size(13.0).color(palette.text_muted));
                            ui.label(bold_text(&sess.email, 13.0, palette.text));
                        });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Verification:").size(13.0).color(palette.text_muted));
                            ui.label(bold_text(if sess.email_verified { "Verified" } else { "Pending Inbox Verification" }, 13.0, s_col));
                        });
                        ui.add_space(12.0);
                        let is_verified = sess.email_verified;
                        let email_addr = sess.email.clone();
                        let sess_clone = sess.clone();
                        if !is_verified && icon_pill(ui, fw - 40.0, 44.0, palette.accent, Color32::WHITE, None, Icon::CheckCircle, "Check Verification Status", 13.5) && !pending_busy {
                            state.auth_pending = Some(auth::spawn_refresh_account(state.auth_config.clone(), sess_clone.clone()));
                        }
                        if !is_verified {
                            ui.add_space(8.0);
                            if icon_pill(ui, fw - 40.0, 42.0, Color32::TRANSPARENT, palette.accent, Some(palette.accent), Icon::Mail, "Resend Verification Email", 13.0) && !pending_busy {
                                state.auth_pending = Some(auth::spawn_send_verification(state.auth_config.clone(), sess_clone.id_token, email_addr.clone()));
                            }
                        } else if icon_pill(ui, fw - 40.0, 44.0, palette.accent, Color32::WHITE, None, Icon::Shield, if pending_busy { "Syncing…" } else { "Sync Profile & Preferences" }, 13.5) && !pending_busy {
                            state.haptic(HapticEvent::Medium);
                            state.sync_cloud_profile();
                        }
                        ui.add_space(8.0);
                        if icon_pill(ui, fw - 40.0, 42.0, Color32::TRANSPARENT, palette.text, Some(palette.border), Icon::Key, "Send Password Reset Email", 13.0) && !pending_busy {
                            state.auth_pending = Some(auth::spawn_password_reset(state.auth_config.clone(), email_addr));
                        }
                        ui.add_space(8.0);
                        if icon_pill(ui, fw - 40.0, 42.0, Color32::from_rgba_unmultiplied(239, 68, 68, 28), Color32::from_rgb(248, 113, 113), Some(Color32::from_rgba_unmultiplied(248, 113, 113, 120)), Icon::Logout, "Sign Out & Revoke Session", 13.0) {
                            state.logout();
                        }
                    } else {
                        let mode = if state.data.account_email == "guest@quake.local" {
                            "Guest Mode (Local Browsing Only)"
                        } else {
                            "Not Signed In"
                        };
                        ui.label(bold_text(mode, 13.5, palette.text_muted));
                        ui.add_space(10.0);
                        if icon_pill(ui, fw - 40.0, 46.0, palette.accent, Color32::WHITE, None, Icon::LogIn, "Sign In with Email", 14.0) {
                            state.login_step = LoginStep::Email;
                            state.auth_is_signup = false;
                            state.open_overlay(Overlay::EmailLogin);
                        }
                    }
                });

            ui.add_space(14.0);
            render_provider_config_card(ui, state, fw, palette);
            ui.add_space(14.0);

            // Security Architecture Summary
            egui::Frame::new()
                .fill(palette.surface)
                .corner_radius(18.0)
                .stroke(Stroke::new(1.0, palette.border))
                .inner_margin(16.0)
                .show(ui, |ui| {
                    ui.set_width((fw - 32.0).max(160.0));
                    ui.label(bold_text("Security Safeguards", 15.0, palette.text));
                    ui.add_space(6.0);
                    for bullet in [
                        "• HTTPS-only auth endpoints (plaintext HTTP rejected)",
                        "• Zero plaintext passwords saved or cached",
                        "• Zero fake or demo OTP bypasses",
                        "• Email Enumeration Protection & Password Policy enforced server-side",
                        "• Firestore Enterprise rules: default-deny, verified-owner, server-only orders",
                        "• Android allowBackup=false & 0600 private session files",
                        "• Exponential lockout (5 failed tries -> 60s/120s/300s)",
                    ] {
                        ui.add(egui::Label::new(RichText::new(bullet).size(12.0).color(palette.text_muted)).wrap());
                        ui.add_space(3.0);
                    }
                });
        });
    });
}
