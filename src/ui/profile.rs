use egui::{Align2, Color32, CornerRadius, FontId, Rect, RichText, ScrollArea, Sense, Stroke, Ui, pos2, vec2};

use crate::data::DesignId;
use crate::data::constants::{APP_BUILD, APP_VERSION};
use crate::data::find_product;
use crate::email_service::generate_otp;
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
        if r.lost_focus() {
            let trimmed = state.edit_name_buf.trim();
            if !trimmed.is_empty() {
                state.data.account_name = trimmed.to_owned();
                state.persist();
            }
            state.editing_name_inline = false;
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
                    state.login_otp_input.clear();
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
    let rows = [
        (Icon::Person, "Edit Profile", "Change your name and profile picture", "Basic Info", 0u8),
        (Icon::Bell, t.notifications, "Manage your notification preferences", notif_badge, 1u8),
        (Icon::Lock, "Security", "Password and authentication settings", "Protected", 2u8),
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
                        2 => state.show_toast("Security", "Account security settings are protected.", false),
                        3 => state.open_overlay(Overlay::Language),
                        _ => state.show_toast("Privacy", "Standard privacy policy active.", false),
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
        ui.add(egui::TextEdit::singleline(&mut state.edit_name_buf).hint_text("Your name").desired_width(f32::INFINITY));
        ui.add_space(14.0);
        ui.label(RichText::new("Avatar Image URL (optional)").size(13.0).color(palette.text_muted));
        ui.add_space(4.0);
        ui.add(egui::TextEdit::singleline(&mut state.edit_avatar_buf).hint_text("https://...").desired_width(f32::INFINITY));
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
                            state.login_otp_input.clear();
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
                state.show_toast("Welcome!", "Signed in as Guest.", false);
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

/// Exact JS EmailLoginScreen: clean surface, circular back btn, 80x80 icon circle, 32px bold title, 54px inputs/buttons.
pub fn render_email_login(ui: &mut Ui, state: &mut AppState, palette: &Palette) {
    let full = ui.available_rect_before_wrap();
    let top_in = safe_top(ui);
    ui.painter().rect_filled(full, CornerRadius::ZERO, palette.surface);

    let back_r = Rect::from_center_size(pos2(full.left() + 32.0, full.top() + top_in + 28.0), vec2(44.0, 44.0));
    ui.painter().circle_filled(back_r.center(), 20.0, if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 26) } else { Color32::from_rgba_unmultiplied(0, 0, 0, 13) });
    paint_icon(ui.painter(), Icon::Back, back_r.center(), 22.0, palette.text);
    if ui.interact(back_r, ui.scope_id().with("el_back"), Sense::click()).clicked() {
        state.haptic(HapticEvent::Light);
        state.close_overlay();
        return;
    }

    ui.scope_builder(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(full.left() + 28.0, full.top() + top_in + 24.0), pos2(full.right() - 28.0, full.bottom() - 24.0))), |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(76.0);
            let fw = ui.available_width().min(320.0);
            match state.login_step {
                LoginStep::Email => {
                    let (ir, _) = ui.allocate_exact_size(vec2(80.0, 80.0), Sense::hover());
                    ui.painter().circle_filled(ir.center(), 40.0, palette.accent_tint20);
                    paint_icon(ui.painter(), Icon::Mail, ir.center(), 38.0, palette.accent);
                    ui.add_space(24.0);
                    ui.label(bold_text("Welcome", 32.0, palette.text));
                    ui.add_space(8.0);
                    ui.label(RichText::new("Sign up with your email to continue").size(16.0).color(palette.text_muted));
                    ui.add_space(28.0);
                    ui.allocate_ui(vec2(fw, 140.0), |ui| {
                        ui.add(egui::TextEdit::singleline(&mut state.login_email).hint_text("Email address").desired_width(fw).margin(vec2(16.0, 15.0)));
                        ui.add_space(15.0);
                        if icon_pill(ui, fw, 54.0, palette.accent, Color32::WHITE, None, Icon::LogIn, "Sign Up", 16.0) {
                            if !state.login_email.contains('@') || !state.login_email.contains('.') {
                                state.haptic(HapticEvent::Error);
                                state.show_toast("Error", "Please enter a valid email address", true);
                            } else {
                                state.haptic(HapticEvent::Medium);
                                let code = generate_otp();
                                state.login_otp_expected = code.clone();
                                state.login_step = LoginStep::Otp;
                                state.show_toast("OTP Sent", format!("Demo mode OTP: {code}"), false);
                            }
                        }
                    });
                }
                LoginStep::Otp => {
                    let (ir, _) = ui.allocate_exact_size(vec2(80.0, 80.0), Sense::hover());
                    ui.painter().circle_filled(ir.center(), 40.0, palette.accent_tint20);
                    paint_icon(ui.painter(), Icon::Key, ir.center(), 38.0, palette.accent);
                    ui.add_space(24.0);
                    ui.label(bold_text("Enter OTP", 32.0, palette.text));
                    ui.add_space(8.0);
                    ui.label(RichText::new(format!("Please enter the OTP sent to {} (Demo: {})", state.login_email, state.login_otp_expected)).size(14.0).color(palette.text_muted));
                    ui.add_space(28.0);
                    ui.allocate_ui(vec2(fw, 140.0), |ui| {
                        ui.add(egui::TextEdit::singleline(&mut state.login_otp_input).hint_text("Enter OTP").desired_width(fw).margin(vec2(16.0, 15.0)));
                        ui.add_space(15.0);
                        if icon_pill(ui, fw, 54.0, palette.accent, Color32::WHITE, None, Icon::ChevronRight, "Verify OTP", 16.0) {
                            if state.login_otp_input.trim() == state.login_otp_expected {
                                state.haptic(HapticEvent::Success);
                                state.login_step = LoginStep::Setup;
                            } else {
                                state.haptic(HapticEvent::Error);
                                state.show_toast("Error", "Invalid OTP. Please try again.", true);
                            }
                        }
                    });
                }
                LoginStep::Setup => {
                    let (ir, _) = ui.allocate_exact_size(vec2(120.0, 120.0), Sense::hover());
                    ui.painter().circle_filled(ir.center(), 60.0, palette.accent_tint20);
                    ui.painter().circle_stroke(ir.center(), 60.0, Stroke::new(2.0, palette.accent));
                    paint_icon(ui.painter(), Icon::Camera, ir.center(), 40.0, palette.accent);
                    ui.add_space(22.0);
                    ui.label(bold_text("Setup Page", 32.0, palette.text));
                    ui.add_space(8.0);
                    ui.label(RichText::new("Choose a name and profile picture").size(16.0).color(palette.text_muted));
                    ui.add_space(24.0);
                    ui.allocate_ui(vec2(fw, 180.0), |ui| {
                        ui.add(egui::TextEdit::singleline(&mut state.login_name).hint_text("Enter your name").desired_width(fw).margin(vec2(16.0, 15.0)));
                        ui.add_space(12.0);
                        ui.add(egui::TextEdit::singleline(&mut state.login_avatar_url).hint_text("Avatar URL (optional)").desired_width(fw).margin(vec2(16.0, 15.0)));
                        ui.add_space(15.0);
                        if icon_pill(ui, fw, 54.0, palette.accent, Color32::WHITE, None, Icon::Check, "Complete Setup", 16.0) {
                            if state.login_name.trim().is_empty() {
                                state.haptic(HapticEvent::Error);
                                state.show_toast("Error", "Please enter your name", true);
                            } else {
                                state.haptic(HapticEvent::Success);
                                state.data.account_email = state.login_email.trim().to_owned();
                                state.data.account_name = state.login_name.trim().to_owned();
                                let av = state.login_avatar_url.trim();
                                state.data.avatar_url = if av.is_empty() { None } else { Some(av.to_owned()) };
                                state.persist();
                                state.show_toast("Welcome!", format!("Signed in as {}", state.data.account_name), false);
                                state.overlay = Overlay::None;
                                state.overlay_stack.clear();
                            }
                        }
                    });
                }
            }
        });
    });
}
