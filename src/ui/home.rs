use egui::{
    Align2, Color32, CornerRadius, FontId, Rect, RichText, ScrollArea, Sense, Stroke, Ui, pos2,
    vec2,
};

use crate::ai_service::{answer_product_question, product_summary};
use crate::data::{AppTab, ChatMessage, FilterCategory, UiStyle};
use crate::i18n::{category_banner_title, tr};
use crate::image_loader::{ImageLoader, query_url};
use crate::state::{AppState, Overlay, ProfileTab};
use crate::theme::{Palette, alpha};
use crate::ui::icons::{Icon, paint_icon};
use crate::ui::widgets::{
    bold_font, bold_text, icon_button, paint_cached_image, paint_vertical_gradient,
    render_formatted_text,
};

pub fn render_header(ui: &mut Ui, state: &mut AppState, loader: &mut ImageLoader, palette: &Palette) {
    render_header_inner(ui, state, loader, palette, false);
}

/// Transparent header drawn over full-bleed gradients (Quake+ & Qwik Wallet) so there is zero flat top bar seam.
pub fn render_header_transparent(ui: &mut Ui, state: &mut AppState, loader: &mut ImageLoader, palette: &Palette) {
    render_header_inner(ui, state, loader, palette, true);
}

fn render_header_inner(
    ui: &mut Ui,
    state: &mut AppState,
    loader: &mut ImageLoader,
    palette: &Palette,
    transparent: bool,
) {
    let icon_color = if transparent { Color32::WHITE } else { palette.icon_color };
    let width = ui.available_width();
    let top_pad = crate::ui::widgets::safe_top(ui);
    // Exact RN Header: padding 15, height ~66 below status bar inset
    let (full_hdr, _) = ui.allocate_exact_size(vec2(width, top_pad + 66.0), Sense::hover());
    if !transparent {
        ui.painter().rect_filled(full_hdr, CornerRadius::ZERO, palette.surface);
        ui.painter().line_segment(
            [full_hdr.left_bottom(), full_hdr.right_bottom()],
            Stroke::new(1.0, palette.border_strong),
        );
    }
    let rect = Rect::from_min_max(pos2(full_hdr.left(), full_hdr.top() + top_pad), full_hdr.max);

    // Profile pill: #4A4A4A (or translucent dark glass over gradient), radius 25, avatar 30x30
    let display_name = if state.data.account_name.is_empty() || state.data.account_name == "sign in" {
        tr(state.data.selected_language).sign_in.to_owned()
    } else {
        state.data.account_name.clone()
    };
    let name_galley = ui
        .painter()
        .layout_no_wrap(display_name, FontId::proportional(16.0), Color32::WHITE);
    let max_pill_w = width * 0.58;
    let pill_w = (15.0 + 30.0 + 10.0 + name_galley.size().x + 15.0).min(max_pill_w);
    let pill_rect = Rect::from_min_size(pos2(rect.left() + 15.0, rect.center().y - 23.0), vec2(pill_w, 46.0));
    let pill_resp = ui.interact(pill_rect, ui.scope_id().with("hdr_profile"), Sense::click());
    let pill_fill = if transparent {
        Color32::from_rgba_unmultiplied(0, 0, 0, 92)
    } else {
        Color32::from_rgb(74, 74, 74)
    };
    ui.painter().rect_filled(pill_rect, CornerRadius::same(23), pill_fill);

    let av_rect = Rect::from_center_size(pos2(pill_rect.left() + 30.0, pill_rect.center().y), vec2(30.0, 30.0));
    if let Some(ref url) = state.data.avatar_url {
        if !url.is_empty() {
            paint_cached_image(ui, loader, url, av_rect, 15.0, 255, 160, palette.surface);
        } else {
            ui.painter().circle_filled(av_rect.center(), 15.0, palette.surface);
            paint_icon(ui.painter(), Icon::Person, av_rect.center(), 20.0, Color32::from_rgb(74, 74, 74));
        }
    } else {
        ui.painter().circle_filled(av_rect.center(), 15.0, palette.surface);
        paint_icon(ui.painter(), Icon::Person, av_rect.center(), 20.0, Color32::from_rgb(74, 74, 74));
    }
    let text_pos = pos2(av_rect.right() + 10.0, pill_rect.center().y - name_galley.size().y * 0.5);
    ui.painter()
        .with_clip_rect(Rect::from_min_max(
            pos2(av_rect.right() + 8.0, pill_rect.top()),
            pos2(pill_rect.right() - 12.0, pill_rect.bottom()),
        ))
        .galley(text_pos, name_galley, Color32::WHITE);
    if pill_resp.clicked() {
        state.haptic(crate::platform::HapticEvent::Light);
        state.open_overlay(Overlay::Profile(ProfileTab::Orders));
    }

    // Right actions: cart, brush, settings
    let right_icons = [
        (Icon::Settings, 2u8),
        (Icon::Brush, 1u8),
        (Icon::Cart, 0u8),
    ];
    let mut rx = rect.right() - 15.0;
    for (ic, code) in right_icons {
        let br = Rect::from_center_size(pos2(rx - 22.0, rect.center().y), vec2(44.0, 44.0));
        let resp = ui.interact(br, ui.scope_id().with(("hdr_act", code)), Sense::click());
        if resp.hovered() {
            ui.painter().circle_filled(br.center(), 22.0, alpha(icon_color, 26));
        }
        paint_icon(ui.painter(), ic, br.center(), 24.0, icon_color);
        if code == 0 {
            let qty = state.cart_total_qty();
            if qty > 0 {
                let badge_c = pos2(br.center().x + 11.0, br.center().y - 10.0);
                let label = qty.to_string();
                let bw = if label.len() > 1 { 24.0 } else { 20.0 };
                let badge_r = Rect::from_center_size(badge_c, vec2(bw, 20.0));
                ui.painter().rect_filled(badge_r, CornerRadius::same(10), palette.accent);
                ui.painter().text(badge_c, Align2::CENTER_CENTER, label, bold_font(11.0), Color32::WHITE);
            }
        }
        if resp.clicked() {
            match code {
                0 => {
                    state.haptic(crate::platform::HapticEvent::Light);
                    state.open_overlay(Overlay::Cart);
                }
                1 => {
                    state.haptic(crate::platform::HapticEvent::Medium);
                    state.open_overlay(Overlay::ThemeOptions);
                }
                _ => {
                    state.haptic(crate::platform::HapticEvent::Light);
                    state.open_overlay(Overlay::Profile(ProfileTab::Account));
                }
            }
        }
        rx -= 46.0;
    }
}

pub fn render_home(ui: &mut Ui, state: &mut AppState, loader: &mut ImageLoader, palette: &Palette) {
    let s = tr(state.data.selected_language);
    let full_rect = ui.available_rect_before_wrap();
    let width = full_rect.width();

    let products = state.filtered_products_cached();
    let total_count = products.len();
    let acfg = state.data.aurora_config.clone();

    if !state.prefetched_categories.contains(&state.data.selected_category) {
        state.prefetched_categories.push(state.data.selected_category);
        for p in products.iter().take(10) {
            let url = query_url(p.image_query, palette.is_dark);
            loader.prefetch(&url, 800);
        }
    }

    // Exact JS HomeScreen: SearchBanner is PINNED above the scrolling product list
    let banner_rect = Rect::from_min_size(full_rect.min, vec2(width, 150.0));
    let list_rect = Rect::from_min_max(pos2(full_rect.left(), banner_rect.bottom()), full_rect.max);

    let mut list_ui = ui.new_child(egui::UiBuilder::new().max_rect(list_rect));
    let view_h = list_rect.height().max(400.0);
    let est_row_h = 370.0; // 350 card + 20 vertical gap
    let prev_scroll = state.last_home_scroll_y;
    let first_vis = ((prev_scroll - 260.0).max(0.0) / est_row_h) as usize;
    let count_vis = ((view_h + 760.0) / est_row_h).ceil() as usize + 1;
    let last_vis = (first_vis + count_vis).min(total_count);
    let has_expanded_before = state
        .expanded_ai_product
        .and_then(|id| products.iter().position(|p| p.id == id))
        .is_some_and(|idx| idx < first_vis);

    let scroll_out = ScrollArea::vertical()
        .id_salt("home_scroll")
        .auto_shrink([false, false])
        .show(&mut list_ui, |ui| {
            ui.add_space(14.0);

            if !state.search_query.trim().is_empty() && products.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(40.0);
                    ui.label(RichText::new(s.no_matches).size(16.0).color(palette.text_muted));
                });
            }

            let card_w = (width - 36.0).min(400.0);
            if total_count > 36 && !has_expanded_before {
                // Viewport virtualization keeps 3,000 items at steady 60-120 FPS (~5 cards laid out/frame)
                let top_gap = (first_vis as f32) * est_row_h;
                if top_gap > 0.0 {
                    ui.add_space(top_gap);
                }
                for (offset, product) in products[first_vis..last_vis].iter().enumerate() {
                    let row_idx = first_vis + offset;
                    ui.vertical_centered(|ui| {
                        render_product_card(ui, state, loader, palette, product, card_w, row_idx);
                    });
                    ui.add_space(20.0);
                }
                let remaining = total_count.saturating_sub(last_vis);
                if remaining > 0 {
                    ui.add_space((remaining as f32) * est_row_h);
                }
            } else {
                for (row_idx, product) in products.iter().enumerate() {
                    ui.vertical_centered(|ui| {
                        render_product_card(ui, state, loader, palette, product, card_w, row_idx);
                    });
                    ui.add_space(20.0);
                }
            }

            ui.add_space(if state.data.show_categories { 230.0 } else { 110.0 });
        });

    let cur_y = scroll_out.state.clamped_offset().y;
    let diff = cur_y - state.last_home_scroll_y;
    if cur_y <= 10.0 {
        state.bottom_bar_visible = true;
    } else if diff > 10.0 {
        state.bottom_bar_visible = false;
    } else if diff < -18.0 {
        state.bottom_bar_visible = true;
    }
    state.last_home_scroll_y = cur_y;

    // Pinned SearchBanner + live dropdown painted OVER the list
    render_search_banner(ui, banner_rect, state, loader, palette, s.search, &products);

    // Floating CategoryFilter bottom sheet (matches CategoryFilter.js)
    let bot_in = crate::ui::widgets::safe_bottom(ui);
    if state.data.show_categories {
        let sheet_h = (if state.bottom_bar_visible { 196.0 } else { 118.0 }) + bot_in;
        let sheet_rect = Rect::from_min_max(pos2(full_rect.left(), full_rect.bottom() - sheet_h), full_rect.max);
        ui.painter().rect_filled(
            Rect::from_min_max(pos2(sheet_rect.left(), sheet_rect.top() - 4.0), pos2(sheet_rect.right(), sheet_rect.top() + 20.0)),
            CornerRadius { nw: 20, ne: 20, sw: 0, se: 0 },
            Color32::from_rgba_unmultiplied(0, 0, 0, 22),
        );
        ui.painter().rect_filled(
            sheet_rect,
            CornerRadius { nw: 20, ne: 20, sw: 0, se: 0 },
            palette.surface,
        );
        let handle = Rect::from_center_size(pos2(sheet_rect.center().x, sheet_rect.top() + 14.0), vec2(40.0, 4.0));
        ui.painter().rect_filled(handle, CornerRadius::same(2), Color32::from_rgb(221, 221, 221));

        let bottom_pad = (if state.bottom_bar_visible { 92.0 } else { 18.0 }) + bot_in;
        let inner = Rect::from_min_max(
            pos2(sheet_rect.left() + 20.0, sheet_rect.top() + 26.0),
            pos2(sheet_rect.right() - 20.0, sheet_rect.bottom() - bottom_pad),
        );
        let mut sheet_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(inner)
                .layout(egui::Layout::top_down(egui::Align::LEFT)),
        );
        sheet_ui.horizontal(|ui| {
            ui.label(bold_text(s.categories, 20.0, palette.text));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let catalog_lbl = format!(
                    "{} {}",
                    crate::formatters::format_commas(crate::data::PRODUCTS.len() as u64),
                    s.items_word
                );
                egui::Frame::new()
                    .fill(palette.accent_tint10)
                    .corner_radius(10.0)
                    .inner_margin(egui::Margin::symmetric(8, 3))
                    .show(ui, |ui| {
                        ui.label(bold_text(catalog_lbl, 11.0, palette.accent));
                    });
            });
        });
        sheet_ui.add_space(10.0);
        ScrollArea::horizontal().id_salt("cat_chips").show(&mut sheet_ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                for (ci, cat) in FilterCategory::ALL.into_iter().enumerate() {
                    let selected = state.data.selected_category == cat;
                    let fill = if selected {
                        palette.accent
                    } else if palette.is_dark {
                        Color32::from_rgb(51, 51, 51)
                    } else {
                        Color32::from_rgb(245, 245, 245)
                    };
                    let fg = if selected || palette.is_dark {
                        Color32::WHITE
                    } else {
                        Color32::from_rgb(51, 51, 51)
                    };
                    let cat_txt = crate::i18n::category_label(cat, state.data.selected_language);
                    let label = if cat == FilterCategory::All {
                        format!(
                            "{cat_txt} ({})",
                            crate::formatters::format_commas(crate::data::PRODUCTS.len() as u64)
                        )
                    } else {
                        cat_txt.to_owned()
                    };
                    let rt = if selected {
                        bold_text(label, 13.0, fg)
                    } else {
                        RichText::new(label).size(13.0).color(fg)
                    };
                    let resp = ui.add(
                        egui::Button::new(rt)
                            .fill(fill)
                            .corner_radius(20.0)
                            .min_size(vec2(80.0, 34.0)),
                    );
                    let _ = state.aurora.press_scale(&acfg, crate::animations::ids::PRESS_CAT_CHIP, 0xCA70 + ci as u64, resp.is_pointer_button_down_on());
                    if selected && state.aurora.is_active(&acfg, crate::animations::ids::SHIMMER_ACTIVE_CHIP) {
                        if let Some(ph) = state.aurora.shimmer_phase(&acfg, crate::animations::ids::SHIMMER_ACTIVE_CHIP, 2.8) {
                            crate::ui::widgets::paint_shimmer_sweep(ui.painter(), resp.rect, 20.0, ph, 0.72 * acfg.intensity.motion_scale());
                        }
                        let gw = state.aurora.ambient_wave(&acfg, crate::animations::ids::GLOW_CTA, 2.4, 0.4);
                        crate::ui::widgets::paint_glow_border(ui.painter(), resp.rect, 20.0, palette.accent, gw);
                    }
                    if resp.clicked() {
                        state.haptic(crate::platform::HapticEvent::Selection);
                        state.data.selected_category = cat;
                        state.data.show_categories = false;
                        state.persist();
                    }
                }
            });
        });
    }

    // Category toggle FAB (3-line button): left 20, above CategoryFilter / bottom bar + safe_bottom
    let fab_bottom = (if state.data.show_categories {
        if state.bottom_bar_visible { 206.0 } else { 130.0 }
    } else if state.bottom_bar_visible {
        90.0
    } else {
        24.0
    }) + bot_in;
    let fab_center = pos2(full_rect.left() + 42.5, full_rect.bottom() - fab_bottom - 22.5);
    let fab_rect = Rect::from_center_size(fab_center, vec2(45.0, 45.0));
    let fab_resp = ui.interact(fab_rect, ui.scope_id().with("cat_fab"), Sense::click());
    let fab_sc = state.aurora.press_scale(&acfg, crate::animations::ids::PRESS_CAT_FAB, 0xFAB1, fab_resp.is_pointer_button_down_on());
    ui.painter().circle_filled(fab_center, 22.5 * fab_sc, Color32::from_rgba_unmultiplied(0, 0, 0, 140));
    if state.data.show_categories {
        ui.painter().circle_stroke(fab_center, 22.5 * fab_sc, Stroke::new(2.0, palette.accent));
    }
    paint_icon(
        ui.painter(),
        Icon::Menu,
        fab_center,
        24.0 * fab_sc,
        if state.data.show_categories { palette.accent } else { Color32::WHITE },
    );
    if fab_resp.clicked() {
        state.haptic(crate::platform::HapticEvent::Medium);
        state.data.show_categories = !state.data.show_categories;
        state.persist();
    }
}

fn render_search_banner(
    ui: &mut Ui,
    rect: Rect,
    state: &mut AppState,
    loader: &mut ImageLoader,
    palette: &Palette,
    search_hint: &str,
    products: &[&'static crate::data::Product],
) {
    let width = rect.width();
    let banner_url = state
        .data
        .ai_theme
        .as_ref()
        .filter(|_| state.data.selected_design == crate::data::DesignId::Ai)
        .map(|cfg| cfg.image_url.clone())
        .unwrap_or_else(|| {
            let queries = palette.def.banner_queries;
            let idx = state.banner_index % queries.len();
            query_url(queries[idx], false)
        });

    ui.painter().rect_filled(rect, CornerRadius::ZERO, Color32::from_rgb(26, 26, 26));
    paint_cached_image(ui, loader, &banner_url, rect, 0.0, palette.banner_alpha, 640, Color32::from_rgb(26, 26, 26));
    paint_vertical_gradient(
        ui.painter(),
        rect,
        Color32::from_rgba_unmultiplied(0, 0, 0, 55),
        Color32::from_rgba_unmultiplied(0, 0, 0, 90),
    );
    let acfg = state.data.aurora_config.clone();
    if state.aurora.is_active(&acfg, crate::animations::ids::RIBBON_BANNER) {
        crate::ui::widgets::paint_aurora_ribbons(ui.painter(), rect, state.aurora.now(), 0.78 * acfg.intensity.motion_scale());
        crate::ui::widgets::paint_aurora_particles(ui.painter(), rect, state.aurora.now(), 16, 0.85 * acfg.intensity.motion_scale());
        let _ = state.aurora.ambient_wave(&acfg, crate::animations::ids::RIBBON_BANNER, 8.0, 0.0);
    }

    // Tap top band to cycle banner images (no dots — matches SearchBanner.js!)
    let bg_tap = ui.interact(
        Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + 68.0)),
        ui.scope_id().with("banner_cycle"),
        Sense::click(),
    );
    if bg_tap.clicked() {
        state.haptic(crate::platform::HapticEvent::Light);
        state.banner_index = (state.banner_index + 1) % palette.def.banner_queries.len();
    }

    let heading = category_banner_title(state.data.selected_category, state.data.selected_language);
    ui.painter().text(
        pos2(rect.center().x - 1.0, rect.top() + 45.0),
        Align2::CENTER_CENTER,
        heading,
        bold_font(24.0),
        Color32::from_rgba_unmultiplied(0, 0, 0, 190),
    );
    ui.painter().text(
        pos2(rect.center().x, rect.top() + 44.0),
        Align2::CENTER_CENTER,
        heading,
        bold_font(24.0),
        Color32::WHITE,
    );

    let bar_w = (width * 0.90).min(460.0);
    let bar_rect = Rect::from_center_size(pos2(rect.center().x, rect.top() + 99.0), vec2(bar_w, 50.0));
    ui.painter().rect_filled(bar_rect, CornerRadius::same(25), palette.surface);

    let reserve_right = if state.show_search_icons && state.search_query.is_empty() { 132.0 } else { 58.0 };
    let input_rect = Rect::from_min_max(
        pos2(bar_rect.left() + 18.0, bar_rect.center().y - 12.0),
        pos2(bar_rect.right() - reserve_right, bar_rect.center().y + 12.0),
    );
    let mut input_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(input_rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    input_ui.add(
        egui::TextEdit::singleline(&mut state.search_query)
            .frame(egui::Frame::NONE)
            .font(FontId::proportional(16.0))
            .hint_text(search_hint)
            .text_color(if palette.is_dark { Color32::WHITE } else { Color32::BLACK })
            .desired_width(input_rect.width()),
    );

    if !state.search_query.trim().is_empty() {
        let cr = Rect::from_center_size(pos2(bar_rect.right() - 26.0, bar_rect.center().y), vec2(32.0, 32.0));
        let resp = ui.interact(cr, ui.scope_id().with("srch_clr"), Sense::click());
        paint_icon(ui.painter(), Icon::CloseCircle, cr.center(), 22.0, palette.icon_muted);
        if resp.clicked() {
            state.haptic(crate::platform::HapticEvent::Tick);
            state.search_query.clear();
        }

        // Live floating search dropdown below search bar (matches SearchBanner.js!)
        let dd_matches: Vec<_> = products.iter().take(5).copied().collect();
        let row_h = 60.0;
        let dd_h = if dd_matches.is_empty() { 46.0 } else { (dd_matches.len() as f32) * row_h + 16.0 };
        let dd_rect = Rect::from_min_size(pos2(bar_rect.left(), bar_rect.bottom() + 6.0), vec2(bar_w, dd_h));
        ui.painter().rect_filled(dd_rect.translate(vec2(0.0, 4.0)), CornerRadius::same(12), Color32::from_rgba_unmultiplied(0, 0, 0, 50));
        ui.painter().rect_filled(dd_rect, CornerRadius::same(12), palette.surface);
        ui.painter().rect_stroke(dd_rect, CornerRadius::same(12), Stroke::new(1.0, palette.border), egui::StrokeKind::Inside);

        if dd_matches.is_empty() {
            ui.painter().text(dd_rect.center(), Align2::CENTER_CENTER, tr(state.data.selected_language).no_matches, FontId::proportional(14.0), palette.text_subtle);
        } else {
            for (i, p) in dd_matches.iter().enumerate() {
                let rr = Rect::from_min_size(pos2(dd_rect.left() + 8.0, dd_rect.top() + 8.0 + i as f32 * row_h), vec2(bar_w - 16.0, row_h));
                let resp = ui.interact(rr, ui.scope_id().with(("srch_dd", p.id)), Sense::click());
                if resp.hovered() {
                    ui.painter().rect_filled(rr, 8.0, palette.surface_subtle);
                }
                let thumb = Rect::from_min_size(pos2(rr.left() + 6.0, rr.center().y - 20.0), vec2(40.0, 40.0));
                paint_cached_image(ui, loader, &query_url(p.image_query, palette.is_dark), thumb, 8.0, 255, 160, palette.surface_elevated);
                ui.painter().text(pos2(thumb.right() + 10.0, rr.center().y - 9.0), Align2::LEFT_CENTER, crate::lang_packs::prod_name(state.data.selected_language, p), bold_font(14.0), palette.text);
                ui.painter().text(pos2(thumb.right() + 10.0, rr.center().y + 10.0), Align2::LEFT_CENTER, crate::formatters::format_inr(p.discounted_price()), bold_font(13.0), palette.accent);
                if i + 1 < dd_matches.len() {
                    ui.painter().line_segment([pos2(rr.left() + 6.0, rr.bottom()), pos2(rr.right() - 6.0, rr.bottom())], Stroke::new(1.0, palette.border));
                }
                if resp.clicked() {
                    state.haptic(crate::platform::HapticEvent::Light);
                    state.search_query.clear();
                    state.open_overlay(Overlay::ProductDetails(p.id));
                }
            }
        }
    } else {
        if state.show_search_icons {
            let icon_bg = if palette.is_dark {
                Color32::from_rgba_unmultiplied(255, 255, 255, 26)
            } else {
                Color32::from_rgba_unmultiplied(0, 0, 0, 14)
            };
            let cam_r = Rect::from_center_size(pos2(bar_rect.right() - 104.0, bar_rect.center().y), vec2(32.0, 32.0));
            let cam_resp = ui.interact(cam_r, ui.scope_id().with("srch_cam"), Sense::click());
            ui.painter().circle_filled(cam_r.center(), 16.0, icon_bg);
            paint_icon(ui.painter(), Icon::Camera, cam_r.center(), 18.0, palette.text);
            if cam_resp.clicked() {
                state.haptic(crate::platform::HapticEvent::Medium);
                state.show_search_icons = false;
                state.open_overlay(Overlay::VisualSearch);
            }

            let gal_r = Rect::from_center_size(pos2(bar_rect.right() - 64.0, bar_rect.center().y), vec2(32.0, 32.0));
            let gal_resp = ui.interact(gal_r, ui.scope_id().with("srch_gal"), Sense::click());
            ui.painter().circle_filled(gal_r.center(), 16.0, icon_bg);
            paint_icon(ui.painter(), Icon::Images, gal_r.center(), 18.0, palette.text);
            if gal_resp.clicked() {
                state.haptic(crate::platform::HapticEvent::Medium);
                state.show_search_icons = false;
                state.open_overlay(Overlay::VisualSearch);
            }
        }

        let sp_r = Rect::from_center_size(pos2(bar_rect.right() - 30.0, bar_rect.center().y), vec2(36.0, 36.0));
        let sp_resp = ui.interact(sp_r, ui.scope_id().with("srch_ai"), Sense::click());
        paint_icon(ui.painter(), Icon::Search, sp_r.center(), 22.0, palette.accent);
        paint_icon(ui.painter(), Icon::Sparkles, pos2(sp_r.right() - 5.0, sp_r.top() + 7.0), 11.0, palette.accent);
        if sp_resp.clicked() {
            state.haptic(crate::platform::HapticEvent::Selection);
            state.show_search_icons = !state.show_search_icons;
        }
    }
}

fn render_product_card(
    ui: &mut Ui,
    state: &mut AppState,
    loader: &mut ImageLoader,
    palette: &Palette,
    product: &'static crate::data::Product,
    card_w: f32,
    row_idx: usize,
) {
    let acfg = state.data.aurora_config.clone();
    let is_expanded = state.expanded_ai_product == Some(product.id);
    let in_cart = state.is_in_cart(product.id);
    let (base_rect, resp) = ui.allocate_exact_size(vec2(card_w, 350.0), Sense::click());
    let slot = crate::formatters::fnv1a_64(product.id) ^ (row_idx as u64);
    let reveal_t = state.aurora.reveal(&acfg, crate::animations::ids::REVEAL_FEED_CARD_FADE, slot, 360.0);
    let press_sc = state.aurora.press_scale(&acfg, crate::animations::ids::PRESS_PRODUCT_CARD, slot, resp.is_pointer_button_down_on());
    let hover_dy = state.aurora.hover_lift(&acfg, crate::animations::ids::HOVER_PRODUCT_CARD, slot, resp.hovered());
    let rise_dy = if state.aurora.is_active(&acfg, crate::animations::ids::REVEAL_FEED_CARD_RISE) {
        (1.0 - reveal_t) * 10.0 * acfg.intensity.motion_scale()
    } else {
        0.0
    };
    let card_active = resp.hovered() || resp.is_pointer_button_down_on();
    let rect = Rect::from_center_size(
        base_rect.center() + vec2(0.0, rise_dy - hover_dy),
        base_rect.size() * press_sc,
    );
    let img_url = query_url(product.image_query, palette.is_dark);

    let shadow_alpha = ((if palette.is_dark { 105.0 } else { 46.0 }) * reveal_t + hover_dy * 8.0).clamp(0.0, 155.0) as u8;
    ui.painter().rect_filled(
        rect.translate(vec2(0.0, 7.0 + hover_dy * 0.9)),
        CornerRadius::same(20),
        Color32::from_rgba_unmultiplied(0, 0, 0, shadow_alpha),
    );
    let img_alpha = (255.0 * (0.35 + 0.65 * reveal_t)).clamp(0.0, 255.0) as u8;
    paint_cached_image(ui, loader, &img_url, rect, 20.0, img_alpha, 800, Color32::from_rgb(34, 34, 34));

    if card_active {
        if let Some(ph) = state.aurora.per_card_shimmer(&acfg, crate::animations::ids::SHIMMER_CARD, slot, true, 0.85) {
            crate::ui::widgets::paint_shimmer_sweep(ui.painter(), rect, 20.0, ph, 0.42 * acfg.intensity.motion_scale());
        }
    } else {
        let _ = state.aurora.per_card_shimmer(&acfg, crate::animations::ids::SHIMMER_CARD, slot, false, 0.85);
    }

    let border_c = if state.data.selected_ui == UiStyle::Pro {
        alpha(palette.accent, 145)
    } else if card_active && state.aurora.is_active(&acfg, crate::animations::ids::HOVER_PRODUCT_CARD) {
        alpha(palette.accent, 175)
    } else if palette.is_dark {
        Color32::from_rgba_unmultiplied(255, 255, 255, 28)
    } else {
        Color32::from_rgba_unmultiplied(0, 0, 0, 26)
    };
    if card_active && state.aurora.is_active(&acfg, crate::animations::ids::HOVER_PRODUCT_CARD) {
        let w = state.aurora.ambient_wave(&acfg, crate::animations::ids::GLOW_CTA, 2.2, 0.0);
        crate::ui::widgets::paint_glow_border(ui.painter(), rect, 20.0, palette.accent, w);
    }
    ui.painter().rect_stroke(rect, CornerRadius::same(20), Stroke::new(1.0, border_c), egui::StrokeKind::Inside);

    let ov_rect = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 88.0), rect.max);
    let ov_bg = if palette.is_dark {
        Color32::from_rgba_unmultiplied(0, 0, 0, 191)
    } else {
        Color32::from_rgba_unmultiplied(0, 0, 0, 166)
    };
    ui.painter().rect_filled(ov_rect, CornerRadius { nw: 0, ne: 0, sw: 20, se: 20 }, ov_bg);
    ui.painter().line_segment(
        [ov_rect.left_top(), ov_rect.right_top()],
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, if palette.is_dark { 26 } else { 51 })),
    );

    // Clip card title nicely so long artisan names never spill past card edges
    let title_clip = Rect::from_min_max(pos2(ov_rect.left() + 14.0, ov_rect.top() + 8.0), pos2(ov_rect.right() - 14.0, ov_rect.top() + 42.0));
    ui.painter()
        .with_clip_rect(title_clip)
        .text(pos2(ov_rect.left() + 15.0, ov_rect.top() + 26.0), Align2::LEFT_CENTER, crate::lang_packs::prod_name(state.data.selected_language, product), bold_font(19.0), Color32::WHITE);

    let price_label = if product.discount_percent() > 0 {
        format!("{} ({}% off)", crate::formatters::format_inr(product.discounted_price()), product.discount_percent())
    } else {
        crate::formatters::format_inr(product.price)
    };
    ui.painter().text(pos2(ov_rect.left() + 15.0, ov_rect.top() + 58.0), Align2::LEFT_CENTER, price_label, FontId::proportional(16.0), Color32::WHITE);

    let ai_rect = Rect::from_center_size(pos2(ov_rect.right() - 83.0, ov_rect.top() + 57.0), vec2(40.0, 40.0));
    let cart_rect = Rect::from_center_size(pos2(ov_rect.right() - 35.0, ov_rect.top() + 57.0), vec2(40.0, 40.0));
    let ai_resp = ui.interact(ai_rect, ui.scope_id().with(("pc_ai", product.id)), Sense::click());
    let cart_resp = ui.interact(cart_rect, ui.scope_id().with(("pc_cart", product.id)), Sense::click());
    let ai_sc = state.aurora.press_scale(&acfg, crate::animations::ids::PRESS_AI_SPARKLE, slot ^ 0xA1, ai_resp.is_pointer_button_down_on());
    let cart_sc = state.aurora.press_scale(&acfg, crate::animations::ids::PRESS_CART_CIRCLE, slot ^ 0xC4, cart_resp.is_pointer_button_down_on());

    ui.painter().circle_filled(
        ai_rect.center(),
        20.0 * ai_sc,
        if is_expanded {
            palette.accent
        } else if palette.is_dark {
            Color32::from_rgba_unmultiplied(255, 255, 255, 38)
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 64)
        },
    );
    paint_icon(ui.painter(), Icon::Sparkles, ai_rect.center(), 22.0 * ai_sc, Color32::WHITE);

    ui.painter().circle_filled(
        cart_rect.center(),
        20.0 * cart_sc,
        if in_cart {
            Color32::from_rgba_unmultiplied(76, 175, 80, if palette.is_dark { 230 } else { 217 })
        } else if palette.is_dark {
            Color32::from_rgba_unmultiplied(255, 255, 255, 38)
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 64)
        },
    );
    ui.painter().circle_stroke(
        cart_rect.center(),
        20.0 * cart_sc,
        Stroke::new(
            1.0,
            if in_cart {
                Color32::from_rgba_unmultiplied(76, 175, 80, 128)
            } else {
                Color32::from_rgba_unmultiplied(255, 255, 255, if palette.is_dark { 51 } else { 102 })
            },
        ),
    );
    paint_icon(ui.painter(), if in_cart { Icon::Check } else { Icon::Cart }, cart_rect.center(), 22.0 * cart_sc, Color32::WHITE);

    if ai_resp.clicked() {
        state.haptic(crate::platform::HapticEvent::Selection);
        if is_expanded {
            state.expanded_ai_product = None;
        } else {
            state.expanded_ai_product = Some(product.id);
            state
                .product_chats
                .entry(product.id)
                .or_insert_with(|| vec![ChatMessage { is_user: false, text: product_summary(product) }]);
        }
    } else if cart_resp.clicked() {
        state.haptic(crate::platform::HapticEvent::Medium);
        state.toggle_cart_product(product);
    } else if resp.clicked() {
        state.haptic(crate::platform::HapticEvent::Light);
        state.open_overlay(Overlay::ProductDetails(product.id));
    }

    if is_expanded {
        ui.add_space(8.0);
        egui::Frame::new()
            .fill(palette.surface)
            .corner_radius(15.0)
            .stroke(Stroke::new(1.0, palette.border_strong))
            .inner_margin(10.0)
            .show(ui, |ui| {
                ui.set_width((card_w - 20.0).max(200.0));
                ScrollArea::vertical()
                    .id_salt(("ai_chat", product.id))
                    .max_height(185.0)
                    .show(ui, |ui| {
                        let msgs = state.product_chats.get(product.id).cloned().unwrap_or_default();
                        for msg in msgs {
                            let bg = if msg.is_user {
                                if palette.is_dark { Color32::from_rgb(30, 58, 95) } else { Color32::from_rgb(227, 242, 253) }
                            } else if palette.is_dark {
                                Color32::from_rgb(44, 36, 22)
                            } else {
                                Color32::from_rgb(255, 243, 224)
                            };
                            ui.horizontal(|ui| {
                                if msg.is_user {
                                    ui.add_space(40.0);
                                }
                                egui::Frame::new()
                                    .fill(bg)
                                    .corner_radius(10.0)
                                    .inner_margin(10.0)
                                    .show(ui, |ui| {
                                        render_formatted_text(ui, &msg.text, if palette.is_dark { Color32::from_rgb(245, 245, 245) } else { Color32::from_rgb(34, 34, 34) });
                                    });
                                if !msg.is_user {
                                    ui.add_space(24.0);
                                }
                            });
                            ui.add_space(8.0);
                        }
                    });
                ui.separator();
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let resp_in = ui.add(
                        egui::TextEdit::singleline(&mut state.product_chat_input)
                            .hint_text(tr(state.data.selected_language).ask_product)
                            .desired_width((card_w - 84.0).max(120.0))
                            .text_color(palette.text),
                    );
                    let send_clicked = icon_button(
                        ui,
                        Icon::Send,
                        40.0,
                        if state.product_chat_input.trim().is_empty() { Color32::from_rgb(204, 204, 204) } else { palette.accent },
                        Color32::WHITE,
                    )
                    .clicked();
                    if (send_clicked || (resp_in.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))))
                        && !state.product_chat_input.trim().is_empty()
                    {
                        state.haptic(crate::platform::HapticEvent::Light);
                        let q = state.product_chat_input.trim().to_owned();
                        state.product_chat_input.clear();
                        let a = answer_product_question(product, &q);
                        let chat = state.product_chats.entry(product.id).or_default();
                        chat.push(ChatMessage { is_user: true, text: q });
                        chat.push(ChatMessage { is_user: false, text: a });
                    }
                });
            });
    }
}

pub fn render_bottom_bar(ui: &mut Ui, full_rect: Rect, state: &mut AppState, palette: &Palette) {
    let acfg = state.data.aurora_config.clone();
    let vis_t = state.aurora.glide(
        &acfg,
        crate::animations::ids::NAV_BOTTOM_BAR_SLIDE,
        0xBB51,
        if state.bottom_bar_visible { 0.0 } else { 1.0 },
        220.0,
    );
    if vis_t > 0.98 && !state.bottom_bar_visible {
        return;
    }
    let s = tr(state.data.selected_language);
    let is_dark_bar = palette.is_dark || matches!(state.active_tab, AppTab::QuakePlus | AppTab::Qwik);
    let bot_in = crate::ui::widgets::safe_bottom(ui);
    let bar_w = (full_rect.width() - 40.0).min(460.0);
    let bar_y = full_rect.bottom() - bot_in - 45.0 + vis_t * (95.0 + bot_in);
    let bar_rect = Rect::from_center_size(pos2(full_rect.center().x, bar_y), vec2(bar_w, 60.0));
    ui.painter().rect_filled(bar_rect.translate(vec2(0.0, 4.0)), CornerRadius::same(20), Color32::from_rgba_unmultiplied(0, 0, 0, 60));
    let bg = if is_dark_bar {
        Color32::from_rgba_unmultiplied(18, 18, 18, 246)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 248)
    };
    let bc = if is_dark_bar {
        Color32::from_rgba_unmultiplied(255, 255, 255, 38)
    } else {
        Color32::from_rgba_unmultiplied(0, 0, 0, 26)
    };
    ui.painter().rect_filled(bar_rect, CornerRadius::same(20), bg);
    ui.painter().rect_stroke(bar_rect, CornerRadius::same(20), Stroke::new(1.0, bc), egui::StrokeKind::Inside);

    let tabs = [
        (AppTab::Home, s.home, Icon::Home, None),
        (AppTab::QuakePlus, s.quake_plus, Icon::Rocket, None),
        (AppTab::Qwik, s.qwik, Icon::Flash, Some(Color32::from_rgb(139, 92, 246))),
    ];
    let slot_w = (bar_w - 20.0) / 3.0;
    let active_idx = match state.active_tab {
        AppTab::Home => 0,
        AppTab::QuakePlus => 1,
        AppTab::Qwik => 2,
    };
    let active_lbl = tabs[active_idx].1;
    let active_fg = tabs[active_idx].3.unwrap_or(palette.accent);
    let active_gal = ui.painter().layout_no_wrap(active_lbl.to_owned(), bold_font(14.0), active_fg);
    let target_pw = (20.0 + 8.0 + active_gal.size().x + 28.0).clamp(74.0, slot_w - 4.0);
    let target_cx = bar_rect.left() + 10.0 + (active_idx as f32 + 0.5) * slot_w;
    // Elastic spring-gliding Aurora pill moves smoothly with rebound across tab slots
    let glide_cx = state.aurora.spring_glide(&acfg, crate::animations::ids::NAV_PILL_GLIDE, 0x911D, target_cx);
    let glide_pw = state.aurora.spring_glide(&acfg, crate::animations::ids::NAV_PILL_GLIDE, 0x911E, target_pw);
    let pill_r = Rect::from_center_size(pos2(glide_cx, bar_rect.center().y), vec2(glide_pw, 40.0));
    let pill_bg = if is_dark_bar {
        Color32::from_rgba_unmultiplied(255, 255, 255, 26)
    } else {
        Color32::from_rgba_unmultiplied(0, 0, 0, 13)
    };
    ui.painter().rect_filled(pill_r, CornerRadius::same(16), pill_bg);
    if state.aurora.is_active(&acfg, crate::animations::ids::GLOW_NAV_PILL) {
        let gw = state.aurora.ambient_wave(&acfg, crate::animations::ids::GLOW_NAV_PILL, 2.8, 0.0);
        crate::ui::widgets::paint_glow_border(ui.painter(), pill_r, 16.0, active_fg, gw * 0.75 * acfg.intensity.motion_scale().min(1.4));
    }

    for (i, (tab, label, icon, forced_accent)) in tabs.into_iter().enumerate() {
        let active = state.active_tab == tab;
        let center_x = bar_rect.left() + 10.0 + (i as f32 + 0.5) * slot_w;
        let active_color = forced_accent.unwrap_or(palette.accent);
        let fg = if active {
            active_color
        } else if is_dark_bar {
            Color32::from_rgba_unmultiplied(255, 255, 255, 140)
        } else {
            Color32::from_rgba_unmultiplied(0, 0, 0, 128)
        };
        let hit_rect = Rect::from_center_size(pos2(center_x, bar_rect.center().y), vec2(slot_w - 4.0, 42.0));
        let resp = ui.interact(hit_rect, ui.scope_id().with(("nav", i)), Sense::click());
        let sc = state.aurora.press_scale(&acfg, crate::animations::ids::PRESS_NAV_TAB, 0xAB00 + i as u64, resp.is_pointer_button_down_on());
        if active {
            let galley = ui.painter().layout_no_wrap(label.to_owned(), bold_font(14.0), fg);
            let total = 20.0 + 8.0 + galley.size().x;
            let sx = center_x - total * 0.5;
            paint_icon(ui.painter(), icon, pos2(sx + 10.0, bar_rect.center().y), 20.0 * sc, fg);
            ui.painter().galley(pos2(sx + 28.0, bar_rect.center().y - galley.size().y * 0.5), galley, fg);
        } else {
            paint_icon(ui.painter(), icon, pos2(center_x, bar_rect.center().y), 20.0 * sc, fg);
        }
        if resp.clicked() {
            state.haptic(crate::platform::HapticEvent::Selection);
            state.active_tab = tab;
        }
    }
}
