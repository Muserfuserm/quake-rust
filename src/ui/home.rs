use egui::{
    Align2, Color32, CornerRadius, FontId, Rect, RichText, ScrollArea, Sense, Stroke, Ui, pos2,
    vec2,
};

use crate::ai_db::global_db;
use crate::data::{
    AppTab, Category, CatalogSort, DietaryFilter, FilterCategory, PriceRangeFilter, Product,
    ProductLayoutMode, UiStyle,
};
use crate::formatters::{format_commas, format_inr, format_unit_inr};
use crate::i18n::{category_banner_title, tr};
use crate::image_loader::{ImageLoader, query_url};
use crate::platform::HapticEvent;
use crate::state::{AppState, Overlay, ProfileTab, StripMenu};
use crate::theme::{Palette, alpha};
use crate::ui::icons::{Icon, paint_icon};
use crate::ui::widgets::{
    bold_font, bold_text, paint_cached_image, paint_vertical_gradient,
};

const GREEN: Color32 = Color32::from_rgb(76, 175, 80);
const RED_NV: Color32 = Color32::from_rgb(220, 38, 38);
const STAR_GOLD: Color32 = Color32::from_rgb(245, 178, 38);

pub fn render_header(ui: &mut Ui, state: &mut AppState, loader: &mut ImageLoader, palette: &Palette) {
    render_header_inner(ui, state, loader, palette, false);
}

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
    let (full_hdr, _) = ui.allocate_exact_size(vec2(width, top_pad + 66.0), Sense::hover());
    if !transparent {
        ui.painter().rect_filled(full_hdr, CornerRadius::ZERO, palette.surface);
        ui.painter().line_segment(
            [full_hdr.left_bottom(), full_hdr.right_bottom()],
            Stroke::new(1.0, palette.border_strong),
        );
    }
    let rect = Rect::from_min_max(pos2(full_hdr.left(), full_hdr.top() + top_pad), full_hdr.max);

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
        state.haptic(HapticEvent::Light);
        state.open_overlay(Overlay::Profile(ProfileTab::Orders));
    }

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
                    state.haptic(HapticEvent::Light);
                    state.open_overlay(Overlay::Cart);
                }
                1 => {
                    state.haptic(HapticEvent::Medium);
                    state.open_overlay(Overlay::ThemeOptions);
                }
                _ => {
                    state.haptic(HapticEvent::Light);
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
        for p in products.iter().take(12) {
            let url = query_url(p.image_query, palette.is_dark);
            loader.prefetch(&url, 800);
        }
    }

    // Smooth collapsible banner header (ON by default even in Clean mode!)
    let target_collapse = if state.data.collapse_banner_on_scroll {
        (state.last_home_scroll_y / 76.0).clamp(0.0, 1.0)
    } else {
        0.0
    };
    state.banner_collapse_t += (target_collapse - state.banner_collapse_t) * 0.28;
    if (target_collapse - state.banner_collapse_t).abs() > 0.01 {
        ui.ctx().request_repaint();
    } else {
        state.banner_collapse_t = target_collapse;
    }

    let banner_full_h = 148.0;
    let search_only_h = 66.0;
    let strip_h = if state.data.strip_config.enabled { 48.0 } else { 0.0 };
    let cur_banner_h = banner_full_h - (banner_full_h - search_only_h) * state.banner_collapse_t;

    let banner_rect = Rect::from_min_size(full_rect.min, vec2(width, cur_banner_h));
    let strip_rect = Rect::from_min_size(pos2(full_rect.left(), banner_rect.bottom()), vec2(width, strip_h));
    let list_rect = Rect::from_min_max(pos2(full_rect.left(), strip_rect.bottom()), full_rect.max);

    let mut list_ui = ui.new_child(egui::UiBuilder::new().max_rect(list_rect));
    let layout = state.data.layout_mode;

    let mut home_scroll = ScrollArea::vertical()
        .id_salt(("home_scroll", layout as u8))
        .auto_shrink([false, false]);
    if let Some(target_y) = state.home_pending_scroll_y.take() {
        home_scroll = home_scroll.vertical_scroll_offset(target_y.max(0.0));
    }

    let scroll_out = home_scroll.show(&mut list_ui, |ui| {
        ui.add_space(14.0);

        if products.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(48.0);
                ui.label(bold_text(s.no_matches, 16.0, palette.text_muted));
                ui.add_space(12.0);
                if state.active_filter_count() > 0
                    && ui
                        .add(
                            egui::Button::new(bold_text("Reset Filters", 13.0, Color32::WHITE))
                                .fill(palette.accent)
                                .corner_radius(16.0)
                                .min_size(vec2(124.0, 36.0)),
                        )
                        .clicked()
                {
                    state.haptic(HapticEvent::Light);
                    state.clear_catalog_filters();
                }
            });
        } else {
            match layout {
                ProductLayoutMode::SingleList => {
                    let card_w = (width - 36.0).min(400.0);
                    let est_row_h = single_card_height(&state.data.card_config) + 20.0;
                    let first_vis = ((state.last_home_scroll_y - 200.0).max(0.0) / est_row_h) as usize;
                    let count_vis = ((list_rect.height().max(400.0) + 700.0) / est_row_h).ceil() as usize + 1;
                    let last_vis = (first_vis + count_vis).min(total_count);
                    if total_count > 36 {
                        if first_vis > 0 {
                            ui.add_space(first_vis as f32 * est_row_h);
                        }
                        for (off, product) in products[first_vis..last_vis].iter().enumerate() {
                            ui.vertical_centered(|ui| {
                                render_product_card_full(ui, state, loader, palette, product, card_w, first_vis + off);
                            });
                            ui.add_space(20.0);
                        }
                        if total_count > last_vis {
                            ui.add_space((total_count - last_vis) as f32 * est_row_h);
                        }
                    } else {
                        for (i, product) in products.iter().enumerate() {
                            ui.vertical_centered(|ui| {
                                render_product_card_full(ui, state, loader, palette, product, card_w, i);
                            });
                            ui.add_space(20.0);
                        }
                    }
                }
                ProductLayoutMode::Grid2 | ProductLayoutMode::Grid3 | ProductLayoutMode::Grid4 => {
                    let cols = layout.cols();
                    let h_pad = if cols == 2 { 14.0 } else if cols == 3 { 10.0 } else { 8.0 };
                    let gap = if cols == 2 { 14.0 } else if cols == 3 { 10.0 } else { 7.0 };
                    let cell_w = ((width - h_pad * 2.0 - gap * (cols as f32 - 1.0)) / cols as f32).max(74.0);
                    let cell_h = grid_card_height(cols, &state.data.card_config);
                    let est_row_h = cell_h + gap;
                    let num_rows = total_count.div_ceil(cols);
                    let first_row = ((state.last_home_scroll_y - 180.0).max(0.0) / est_row_h) as usize;
                    let vis_rows = ((list_rect.height().max(400.0) + 560.0) / est_row_h).ceil() as usize + 1;
                    let last_row = (first_row + vis_rows).min(num_rows);

                    if num_rows > 24 && first_row > 0 {
                        ui.add_space(first_row as f32 * est_row_h);
                    }
                    let start_r = if num_rows > 24 { first_row } else { 0 };
                    let end_r = if num_rows > 24 { last_row } else { num_rows };
                    for r in start_r..end_r {
                        ui.horizontal(|ui| {
                            ui.add_space(h_pad);
                            ui.spacing_mut().item_spacing = vec2(gap, 0.0);
                            for c in 0..cols {
                                let idx = r * cols + c;
                                if let Some(product) = products.get(idx) {
                                    render_product_card_grid(ui, state, loader, palette, product, cell_w, cell_h, cols, idx);
                                }
                            }
                        });
                        ui.add_space(gap);
                    }
                    if num_rows > 24 && num_rows > end_r {
                        ui.add_space((num_rows - end_r) as f32 * est_row_h);
                    }
                }
                ProductLayoutMode::CompactHorizontal => {
                    let row_w = (width - 28.0).min(460.0);
                    let row_h = compact_row_height(&state.data.card_config);
                    let gap = 12.0;
                    let est_row_h = row_h + gap;
                    let first_vis = ((state.last_home_scroll_y - 180.0).max(0.0) / est_row_h) as usize;
                    let vis_n = ((list_rect.height().max(400.0) + 500.0) / est_row_h).ceil() as usize + 1;
                    let last_vis = (first_vis + vis_n).min(total_count);
                    if total_count > 40 && first_vis > 0 {
                        ui.add_space(first_vis as f32 * est_row_h);
                    }
                    let s_i = if total_count > 40 { first_vis } else { 0 };
                    let e_i = if total_count > 40 { last_vis } else { total_count };
                    for (off, product) in products[s_i..e_i].iter().enumerate() {
                        ui.vertical_centered(|ui| {
                            render_compact_horizontal_card(ui, state, loader, palette, product, row_w, row_h, s_i + off);
                        });
                        ui.add_space(gap);
                    }
                    if total_count > 40 && total_count > e_i {
                        ui.add_space((total_count - e_i) as f32 * est_row_h);
                    }
                }
                ProductLayoutMode::TreeView => {
                    render_tree_view(ui, state, loader, palette, &products, width);
                }
            }
        }

        let bot_clear = if state.data.show_categories {
            280.0
        } else if state.data.show_ai_pill {
            178.0
        } else {
            115.0
        };
        ui.add_space(bot_clear);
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

    // Pinned collapsible SearchBanner painted over scrolling list
    let search_bar_rect = render_search_banner(ui, banner_rect, state, loader, palette, s.search);

    // Minimal Category Strip directly below search bar
    if state.data.strip_config.enabled {
        render_minimal_category_strip(ui, strip_rect, state, palette, total_count);
    }

    if let Some(menu) = state.active_strip_menu {
        render_strip_popover(ui, full_rect, strip_rect.bottom(), menu, state, palette);
    }

    // Float Smart Search dropdown ABOVE the category strip & product list
    if let Some(bar_rect) = search_bar_rect {
        render_search_dropdown(ui, bar_rect, state, loader, palette, &products);
    }

    // Native CategoryFilter bottom sheet (matches original Quake Rust 1:1!)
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
        ui.painter().rect_filled(handle, CornerRadius::same(2), if palette.is_dark { Color32::from_rgb(64, 64, 68) } else { Color32::from_rgb(221, 221, 221) });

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
                let catalog_lbl = format!("{} {}", format_commas(crate::data::PRODUCTS.len() as u64), s.items_word);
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
                    let fg = if selected || palette.is_dark { Color32::WHITE } else { Color32::from_rgb(51, 51, 51) };
                    let cat_txt = crate::i18n::category_label(cat, state.data.selected_language);
                    let label = if cat == FilterCategory::All {
                        format!("{cat_txt} ({})", format_commas(crate::data::PRODUCTS.len() as u64))
                    } else {
                        cat_txt.to_owned()
                    };
                    let rt = if selected { bold_text(label, 13.0, fg) } else { RichText::new(label).size(13.0).color(fg) };
                    let resp = ui.add(egui::Button::new(rt).fill(fill).corner_radius(20.0).min_size(vec2(80.0, 34.0)));
                    let _ = state.aurora.press_scale(&acfg, crate::animations::ids::PRESS_CAT_CHIP, 0xCA70 + ci as u64, resp.is_pointer_button_down_on());
                    if resp.clicked() {
                        state.haptic(HapticEvent::Selection);
                        state.data.selected_category = cat;
                        state.data.show_categories = false;
                        state.mark_filters_dirty();
                        state.persist();
                    }
                }
            });
        });
    }

    // Native 3-line Category toggle FAB (hidden while soft keyboard is open for clean search layout)
    if crate::ui::widgets::ime_bottom(ui) <= 24.0 {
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
        ui.painter().circle_filled(fab_center, 22.5 * fab_sc, Color32::from_rgba_unmultiplied(0, 0, 0, 148));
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
            state.haptic(HapticEvent::Medium);
            state.data.show_categories = !state.data.show_categories;
            state.persist();
        }
    }
}

fn render_search_banner(
    ui: &mut Ui,
    rect: Rect,
    state: &mut AppState,
    loader: &mut ImageLoader,
    palette: &Palette,
    search_hint: &str,
) -> Option<Rect> {
    let width = rect.width();
    let collapse = state.banner_collapse_t;
    let title_alpha = (1.0 - collapse * 1.5).clamp(0.0, 1.0);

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

    ui.painter().rect_filled(rect, CornerRadius::ZERO, if collapse > 0.85 { palette.surface } else { Color32::from_rgb(26, 26, 26) });
    if collapse < 0.99 {
        let img_a = ((palette.banner_alpha as f32) * (1.0 - collapse * 0.72)).clamp(0.0, 255.0) as u8;
        paint_cached_image(ui, loader, &banner_url, rect, 0.0, img_a, 640, Color32::from_rgb(26, 26, 26));
        paint_vertical_gradient(
            ui.painter(),
            rect,
            Color32::from_rgba_unmultiplied(0, 0, 0, 55),
            Color32::from_rgba_unmultiplied(0, 0, 0, 96),
        );
    }

    if title_alpha > 0.05 {
        let bg_tap = ui.interact(
            Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + 62.0 * title_alpha)),
            ui.scope_id().with("banner_cycle"),
            Sense::click(),
        );
        if bg_tap.clicked() {
            state.haptic(HapticEvent::Light);
            state.banner_index = (state.banner_index + 1) % palette.def.banner_queries.len();
        }
        let heading = category_banner_title(state.data.selected_category, state.data.selected_language);
        let ty = rect.top() + 42.0 * title_alpha - collapse * 18.0;
        let ta = (255.0 * title_alpha) as u8;
        ui.painter().text(pos2(rect.center().x - 1.0, ty + 1.0), Align2::CENTER_CENTER, heading, bold_font(23.5), Color32::from_rgba_unmultiplied(0, 0, 0, (190.0 * title_alpha) as u8));
        ui.painter().text(pos2(rect.center().x, ty), Align2::CENTER_CENTER, heading, bold_font(23.5), Color32::from_rgba_unmultiplied(255, 255, 255, ta));
    }

    let bar_w = (width * 0.90).min(460.0);
    let bar_cy = rect.bottom() - 33.0;
    let bar_rect = Rect::from_center_size(pos2(rect.center().x, bar_cy), vec2(bar_w, 48.0));
    let bar_fill = if collapse > 0.6 { palette.surface_subtle } else { palette.surface };
    ui.painter().rect_filled(bar_rect, CornerRadius::same(24), bar_fill);
    if collapse > 0.6 {
        ui.painter().rect_stroke(bar_rect, CornerRadius::same(24), Stroke::new(1.0, palette.border), egui::StrokeKind::Inside);
    }

    let reserve_right = if state.show_search_icons && state.search_query.is_empty() { 128.0 } else { 54.0 };
    let input_rect = Rect::from_min_max(
        pos2(bar_rect.left() + 18.0, bar_rect.center().y - 12.0),
        pos2(bar_rect.right() - reserve_right, bar_rect.center().y + 12.0),
    );
    let mut input_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(input_rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    let te_resp = input_ui.add(
        egui::TextEdit::singleline(&mut state.search_query)
            .frame(egui::Frame::NONE)
            .font(FontId::proportional(15.5))
            .hint_text(search_hint)
            .text_color(if palette.is_dark { Color32::WHITE } else { Color32::BLACK })
            .desired_width(input_rect.width()),
    );
    let native_search_submit = crate::ui::widgets::bind_native_input(
        &input_ui,
        &te_resp,
        &mut state.search_query,
        "home_search",
        search_hint,
        crate::platform::INPUT_SUBMIT_SEARCH,
        "Search",
        palette,
    );
    let submitted_enter = (native_search_submit
        || (te_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))))
        && !state.search_query.trim().is_empty();
    if submitted_enter {
        let q = state.search_query.clone();
        state.submit_smart_search(q);
    }

    let mut show_dropdown = false;
    if !state.search_query.trim().is_empty() {
        let cr = Rect::from_center_size(pos2(bar_rect.right() - 25.0, bar_rect.center().y), vec2(32.0, 32.0));
        let resp = ui.interact(cr, ui.scope_id().with("srch_clr"), Sense::click());
        paint_icon(ui.painter(), Icon::CloseCircle, cr.center(), 20.0, palette.icon_muted);
        if resp.clicked() {
            state.haptic(HapticEvent::Tick);
            state.search_query.clear();
            state.smart_search_badge = None;
            state.mark_filters_dirty();
        } else {
            show_dropdown = true;
        }
    } else {
        if state.show_search_icons {
            let icon_bg = if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 26) } else { Color32::from_rgba_unmultiplied(0, 0, 0, 14) };
            let cam_r = Rect::from_center_size(pos2(bar_rect.right() - 98.0, bar_rect.center().y), vec2(30.0, 30.0));
            let cam_resp = ui.interact(cam_r, ui.scope_id().with("srch_cam"), Sense::click());
            ui.painter().circle_filled(cam_r.center(), 15.0, icon_bg);
            paint_icon(ui.painter(), Icon::Camera, cam_r.center(), 17.0, palette.text);
            if cam_resp.clicked() {
                state.haptic(HapticEvent::Medium);
                state.show_search_icons = false;
                state.open_overlay(Overlay::VisualSearch);
            }
            let gal_r = Rect::from_center_size(pos2(bar_rect.right() - 62.0, bar_rect.center().y), vec2(30.0, 30.0));
            let gal_resp = ui.interact(gal_r, ui.scope_id().with("srch_gal"), Sense::click());
            ui.painter().circle_filled(gal_r.center(), 15.0, icon_bg);
            paint_icon(ui.painter(), Icon::Images, gal_r.center(), 17.0, palette.text);
            if gal_resp.clicked() {
                state.haptic(HapticEvent::Medium);
                state.show_search_icons = false;
                state.open_overlay(Overlay::VisualSearch);
            }
        }
        let sp_r = Rect::from_center_size(pos2(bar_rect.right() - 28.0, bar_rect.center().y), vec2(34.0, 34.0));
        let sp_resp = ui.interact(sp_r, ui.scope_id().with("srch_icon"), Sense::click());
        paint_icon(ui.painter(), Icon::Search, sp_r.center(), 20.0, palette.accent);
        if sp_resp.clicked() {
            state.haptic(HapticEvent::Selection);
            state.show_search_icons = !state.show_search_icons;
        }
    }
    if show_dropdown { Some(bar_rect) } else { None }
}

/// Floats the Koa Smart Search card + live product matches cleanly above the category strip & list.
fn render_search_dropdown(
    ui: &mut Ui,
    bar_rect: Rect,
    state: &mut AppState,
    loader: &mut ImageLoader,
    palette: &Palette,
    products: &[&'static Product],
) {
    let bar_w = bar_rect.width();
    let dd_matches: Vec<_> = products.iter().take(5).copied().collect();
    let smart_h = 48.0;
    let row_h = 56.0;
    let dd_h = if dd_matches.is_empty() {
        smart_h + 10.0
    } else {
        smart_h + dd_matches.len() as f32 * row_h + 14.0
    };
    let dd_rect = Rect::from_min_size(pos2(bar_rect.left(), bar_rect.bottom() + 6.0), vec2(bar_w, dd_h));
    ui.painter().rect_filled(dd_rect.translate(vec2(0.0, 6.0)), CornerRadius::same(16), Color32::from_rgba_unmultiplied(0, 0, 0, if palette.is_dark { 135 } else { 52 }));
    ui.painter().rect_filled(dd_rect, CornerRadius::same(16), palette.surface);
    ui.painter().rect_stroke(dd_rect, CornerRadius::same(16), Stroke::new(1.0, palette.border), egui::StrokeKind::Inside);

    // Top row: Smart Search powered by Salesforce Koa Decisions API
    let smart_r = Rect::from_min_size(pos2(dd_rect.left() + 8.0, dd_rect.top() + 7.0), vec2(bar_w - 16.0, smart_h - 4.0));
    let smart_resp = ui.interact(smart_r, ui.scope_id().with("srch_koa_smart"), Sense::click());
    ui.painter().rect_filled(smart_r, 11.0, palette.accent_tint15);
    let ic_c = pos2(smart_r.left() + 20.0, smart_r.center().y);
    ui.painter().circle_filled(ic_c, 12.5, palette.accent);
    paint_icon(ui.painter(), Icon::Sparkles, ic_c, 13.0, Color32::WHITE);
    let s_title = if state.smart_search_pending.is_some() {
        "Analyzing with Koa Decisions...".to_owned()
    } else {
        format!("Smart Search: \"{}\"", state.search_query.trim().chars().take(26).collect::<String>())
    };
    let s_text_max = (smart_r.right() - (ic_c.x + 20.0) - 10.0).max(40.0);
    paint_text_ellipsis(ui.painter(), pos2(ic_c.x + 20.0, smart_r.center().y - 7.5), s_text_max, &s_title, bold_font(12.2), palette.text_strong);
    let s_sub = if state.ai_config.has_koa_key() {
        "Koa Decisions • Auto-applies category, diet, price & sort"
    } else {
        "Smart filter intent • Auto-applies category, diet, price & sort"
    };
    paint_text_ellipsis(ui.painter(), pos2(ic_c.x + 20.0, smart_r.center().y + 9.0), s_text_max, s_sub, FontId::proportional(10.0), palette.accent);
    if smart_resp.clicked() && state.smart_search_pending.is_none() {
        let q = state.search_query.clone();
        state.submit_smart_search(q);
    }

    for (i, p) in dd_matches.iter().enumerate() {
        let rr = Rect::from_min_size(pos2(dd_rect.left() + 8.0, dd_rect.top() + 8.0 + smart_h + i as f32 * row_h), vec2(bar_w - 16.0, row_h));
        let resp = ui.interact(rr, ui.scope_id().with(("srch_dd", p.id)), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(rr, 10.0, palette.surface_subtle);
        }
        let thumb = Rect::from_min_size(pos2(rr.left() + 4.0, rr.center().y - 19.0), vec2(38.0, 38.0));
        paint_cached_image(ui, loader, &query_url(p.image_query, palette.is_dark), thumb, 8.0, 255, 160, palette.surface_elevated);
        let dd_text_max = (rr.right() - (thumb.right() + 10.0) - 8.0).max(40.0);
        paint_text_ellipsis(ui.painter(), pos2(thumb.right() + 10.0, rr.center().y - 8.0), dd_text_max, p.name, bold_font(13.5), palette.text);
        paint_text_ellipsis(ui.painter(), pos2(thumb.right() + 10.0, rr.center().y + 10.0), dd_text_max, &format!("{} • {}", format_inr(p.discounted_price()), p.volume), bold_font(12.0), palette.accent);
        if resp.clicked() {
            state.haptic(HapticEvent::Light);
            state.search_query.clear();
            state.smart_search_badge = None;
            state.mark_filters_dirty();
            state.open_overlay(Overlay::ProductDetails(p.id));
        }
    }
}

/// Clean native Minimal Category Strip directly below the search bar (vector chevron icons, zero tofu!).
fn render_minimal_category_strip(
    ui: &mut Ui,
    rect: Rect,
    state: &mut AppState,
    palette: &Palette,
    shown_count: usize,
) {
    ui.painter().rect_filled(rect, CornerRadius::ZERO, palette.surface);
    ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, palette.border));

    let sc = state.data.strip_config.clone();
    let inner = rect.shrink2(vec2(14.0, 8.0));
    let mut sui = ui.new_child(egui::UiBuilder::new().max_rect(inner));
    ScrollArea::horizontal().id_salt("min_cat_strip").show(&mut sui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 0.0);

            if sc.show_sort {
                let active = state.catalog_sort != CatalogSort::Relevance;
                let lbl = if active { state.catalog_sort.label() } else { "Sort" };
                if strip_dropdown_pill(ui, lbl, active || state.active_strip_menu == Some(StripMenu::Sort), palette) {
                    state.haptic(HapticEvent::Selection);
                    state.active_strip_menu = if state.active_strip_menu == Some(StripMenu::Sort) { None } else { Some(StripMenu::Sort) };
                }
            }

            if sc.show_item_types {
                let active = state.filter_item_type.is_some();
                let lbl = state.filter_item_type.as_deref().unwrap_or("Type");
                if strip_dropdown_pill(ui, lbl, active || state.active_strip_menu == Some(StripMenu::ItemType), palette) {
                    state.haptic(HapticEvent::Selection);
                    state.active_strip_menu = if state.active_strip_menu == Some(StripMenu::ItemType) { None } else { Some(StripMenu::ItemType) };
                }
            }

            if sc.show_price_ranges {
                let active = state.filter_price_range != PriceRangeFilter::All;
                let lbl = if active { state.filter_price_range.label() } else { "Price" };
                if strip_dropdown_pill(ui, lbl, active || state.active_strip_menu == Some(StripMenu::Price), palette) {
                    state.haptic(HapticEvent::Selection);
                    state.active_strip_menu = if state.active_strip_menu == Some(StripMenu::Price) { None } else { Some(StripMenu::Price) };
                }
            }

            if sc.show_dietary {
                let active = state.filter_dietary != DietaryFilter::All;
                let lbl = if active { state.filter_dietary.label() } else { "Diet" };
                if strip_dropdown_pill(ui, lbl, active || state.active_strip_menu == Some(StripMenu::Dietary), palette) {
                    state.haptic(HapticEvent::Selection);
                    state.active_strip_menu = if state.active_strip_menu == Some(StripMenu::Dietary) { None } else { Some(StripMenu::Dietary) };
                }
            }

            for quick_ty in ["Seafood", "Flowers", "Meat & Poultry", "Spices & Herbs", "Fruits"] {
                let active = state.filter_item_type.as_deref() == Some(quick_ty);
                let short = match quick_ty {
                    "Meat & Poultry" => "Meat",
                    "Spices & Herbs" => "Spices",
                    other => other,
                };
                if strip_pill(ui, short, active, palette) {
                    state.haptic(HapticEvent::Tick);
                    state.filter_item_type = if active { None } else { Some(quick_ty.to_owned()) };
                    state.active_strip_menu = None;
                    state.mark_filters_dirty();
                }
            }

            if sc.show_high_protein && strip_pill(ui, "High Protein", state.filter_high_protein, palette) {
                state.haptic(HapticEvent::Tick);
                state.filter_high_protein = !state.filter_high_protein;
                state.mark_filters_dirty();
            }
            if sc.show_low_calorie && strip_pill(ui, "Low Cal", state.filter_low_calorie, palette) {
                state.haptic(HapticEvent::Tick);
                state.filter_low_calorie = !state.filter_low_calorie;
                state.mark_filters_dirty();
            }
            if sc.show_certified && strip_pill(ui, "Certified", state.filter_certified, palette) {
                state.haptic(HapticEvent::Tick);
                state.filter_certified = !state.filter_certified;
                state.mark_filters_dirty();
            }
            if sc.show_discount_filter && strip_pill(ui, "15%+ Off", state.filter_discount_20, palette) {
                state.haptic(HapticEvent::Tick);
                state.filter_discount_20 = !state.filter_discount_20;
                state.mark_filters_dirty();
            }
            if sc.show_top_rated && strip_star_pill(ui, "4.6+", state.filter_top_rated, palette) {
                state.haptic(HapticEvent::Tick);
                state.filter_top_rated = !state.filter_top_rated;
                state.mark_filters_dirty();
            }
            if sc.show_origin_filter {
                let active = state.filter_origin_region.is_some();
                let lbl = state.filter_origin_region.as_deref().unwrap_or("Origin");
                if strip_dropdown_pill(ui, lbl, active || state.active_strip_menu == Some(StripMenu::Origin), palette) {
                    state.haptic(HapticEvent::Selection);
                    state.active_strip_menu = if state.active_strip_menu == Some(StripMenu::Origin) { None } else { Some(StripMenu::Origin) };
                }
            }
            if sc.show_selected_only && !state.ai_selected_product_ids.is_empty() {
                let lbl = format!("Selected ({})", state.ai_selected_product_ids.len());
                if strip_pill(ui, &lbl, state.filter_selected_only, palette) {
                    state.haptic(HapticEvent::Tick);
                    state.filter_selected_only = !state.filter_selected_only;
                    state.mark_filters_dirty();
                }
            }
            if sc.show_clear_btn && state.active_filter_count() > 0 && strip_pill(ui, "Reset", false, palette) {
                state.haptic(HapticEvent::Light);
                state.clear_catalog_filters();
            }
            if sc.show_count_badge {
                let g = ui.painter().layout_no_wrap(format!("{shown_count} items"), FontId::proportional(11.5), palette.text_subtle);
                let (cr, _) = ui.allocate_exact_size(vec2(g.size().x + 8.0, 30.0), Sense::hover());
                ui.painter().galley(pos2(cr.left() + 4.0, cr.center().y - g.size().y * 0.5), g, palette.text_subtle);
            }
        });
    });
}

fn strip_pill(ui: &mut Ui, label: &str, active: bool, palette: &Palette) -> bool {
    let fill = if active {
        palette.accent
    } else if palette.is_dark {
        Color32::from_rgb(42, 42, 44)
    } else {
        Color32::from_rgb(242, 242, 245)
    };
    let fg = if active { Color32::WHITE } else { palette.text };
    let font = if active { bold_font(12.0) } else { FontId::proportional(12.0) };
    let g = ui.painter().layout_no_wrap(label.to_owned(), font, fg);
    let (r, resp) = ui.allocate_exact_size(vec2(g.size().x + 24.0, 30.0), Sense::click());
    ui.painter().rect_filled(r, CornerRadius::same(15), fill);
    ui.painter().galley(pos2(r.center().x - g.size().x * 0.5, r.center().y - g.size().y * 0.5), g, fg);
    resp.clicked()
}

fn strip_dropdown_pill(ui: &mut Ui, label: &str, active: bool, palette: &Palette) -> bool {
    let fill = if active {
        palette.accent
    } else if palette.is_dark {
        Color32::from_rgb(42, 42, 44)
    } else {
        Color32::from_rgb(242, 242, 245)
    };
    let fg = if active { Color32::WHITE } else { palette.text };
    let font = if active { bold_font(12.0) } else { FontId::proportional(12.0) };
    let g = ui.painter().layout_no_wrap(label.to_owned(), font, fg);
    let (r, resp) = ui.allocate_exact_size(vec2(g.size().x + 34.0, 30.0), Sense::click());
    ui.painter().rect_filled(r, CornerRadius::same(15), fill);
    ui.painter().galley(pos2(r.left() + 12.0, r.center().y - g.size().y * 0.5), g, fg);
    paint_icon(ui.painter(), Icon::ArrowDown, pos2(r.right() - 12.0, r.center().y + 0.5), 11.0, fg);
    resp.clicked()
}

fn strip_star_pill(ui: &mut Ui, label: &str, active: bool, palette: &Palette) -> bool {
    let fill = if active {
        palette.accent
    } else if palette.is_dark {
        Color32::from_rgb(42, 42, 44)
    } else {
        Color32::from_rgb(242, 242, 245)
    };
    let fg = if active { Color32::WHITE } else { palette.text };
    let g = ui.painter().layout_no_wrap(label.to_owned(), if active { bold_font(12.0) } else { FontId::proportional(12.0) }, fg);
    let (r, resp) = ui.allocate_exact_size(vec2(g.size().x + 34.0, 30.0), Sense::click());
    ui.painter().rect_filled(r, CornerRadius::same(15), fill);
    paint_icon(ui.painter(), Icon::Star, pos2(r.left() + 13.0, r.center().y), 11.5, if active { Color32::WHITE } else { STAR_GOLD });
    ui.painter().galley(pos2(r.left() + 23.0, r.center().y - g.size().y * 0.5), g, fg);
    resp.clicked()
}

fn render_strip_popover(
    ui: &mut Ui,
    full_rect: Rect,
    top_y: f32,
    menu: StripMenu,
    state: &mut AppState,
    palette: &Palette,
) {
    let backdrop = Rect::from_min_max(pos2(full_rect.left(), top_y), full_rect.max);
    let bg_click = ui.interact(backdrop, ui.scope_id().with("strip_pop_bg"), Sense::click());
    ui.painter().rect_filled(backdrop, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(0, 0, 0, 108));

    let pop_w = (full_rect.width() - 28.0).min(420.0);
    let card_r = Rect::from_min_size(pos2(full_rect.center().x - pop_w * 0.5, top_y + 8.0), vec2(pop_w, 240.0));
    if bg_click.clicked() && ui.input(|i| i.pointer.interact_pos().is_some_and(|p| !card_r.contains(p))) {
        state.active_strip_menu = None;
        return;
    }

    let mut close = false;
    ui.painter().rect_filled(card_r.translate(vec2(0.0, 6.0)), CornerRadius::same(22), Color32::from_rgba_unmultiplied(0, 0, 0, 88));
    ui.painter().rect_filled(card_r, CornerRadius::same(22), palette.surface);
    ui.painter().rect_stroke(card_r, CornerRadius::same(22), Stroke::new(1.0, palette.border), egui::StrokeKind::Inside);

    ui.scope_builder(egui::UiBuilder::new().max_rect(card_r.shrink(16.0)), |ui| {
        let title = match menu {
            StripMenu::Sort => "Sort Products",
            StripMenu::ItemType => "Item Type",
            StripMenu::Price => "Price Range",
            StripMenu::Dietary => "Dietary Filter",
            StripMenu::Origin => "Origin Region",
        };
        ui.horizontal(|ui| {
            ui.label(bold_text(title, 16.0, palette.text_strong));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (cr, resp) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
                ui.painter().circle_filled(cr.center(), 15.0, palette.surface_subtle);
                paint_icon(ui.painter(), Icon::Close, cr.center(), 15.0, palette.text);
                if resp.clicked() {
                    close = true;
                }
            });
        });
        ui.add_space(10.0);
        ScrollArea::vertical().id_salt("strip_pop_scroll").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                match menu {
                    StripMenu::Sort => {
                        for s_opt in CatalogSort::ALL {
                            if strip_pill(ui, s_opt.label(), state.catalog_sort == s_opt, palette) {
                                state.haptic(HapticEvent::Selection);
                                state.catalog_sort = s_opt;
                                state.mark_filters_dirty();
                                close = true;
                            }
                        }
                    }
                    StripMenu::ItemType => {
                        if strip_pill(ui, "All Types", state.filter_item_type.is_none(), palette) {
                            state.haptic(HapticEvent::Selection);
                            state.filter_item_type = None;
                            state.mark_filters_dirty();
                            close = true;
                        }
                        for ty in &global_db().item_types {
                            if strip_pill(ui, ty, state.filter_item_type.as_deref() == Some(ty.as_str()), palette) {
                                state.haptic(HapticEvent::Selection);
                                state.filter_item_type = Some(ty.clone());
                                state.mark_filters_dirty();
                                close = true;
                            }
                        }
                    }
                    StripMenu::Price => {
                        for pr in PriceRangeFilter::ALL {
                            if strip_pill(ui, pr.label(), state.filter_price_range == pr, palette) {
                                state.haptic(HapticEvent::Selection);
                                state.filter_price_range = pr;
                                state.mark_filters_dirty();
                                close = true;
                            }
                        }
                    }
                    StripMenu::Dietary => {
                        for d in DietaryFilter::ALL {
                            if strip_pill(ui, d.label(), state.filter_dietary == d, palette) {
                                state.haptic(HapticEvent::Selection);
                                state.filter_dietary = d;
                                state.mark_filters_dirty();
                                close = true;
                            }
                        }
                    }
                    StripMenu::Origin => {
                        if strip_pill(ui, "All Regions", state.filter_origin_region.is_none(), palette) {
                            state.haptic(HapticEvent::Selection);
                            state.filter_origin_region = None;
                            state.mark_filters_dirty();
                            close = true;
                        }
                        for reg in &global_db().origin_regions {
                            if strip_pill(ui, reg, state.filter_origin_region.as_deref() == Some(reg.as_str()), palette) {
                                state.haptic(HapticEvent::Selection);
                                state.filter_origin_region = Some(reg.clone());
                                state.mark_filters_dirty();
                                close = true;
                            }
                        }
                    }
                }
            });
        });
    });
    if close {
        state.active_strip_menu = None;
    }
}

/// Paints a crisp native FSSAI veg/non-veg emblem directly on a painter (zero bulky box).
fn paint_fssai_mark(painter: &egui::Painter, rect: Rect, is_veg: bool) {
    painter.rect_filled(rect, CornerRadius::same(4), Color32::from_rgba_unmultiplied(255, 255, 255, 238));
    let col = if is_veg { Color32::from_rgb(22, 163, 74) } else { RED_NV };
    painter.rect_stroke(rect.shrink(1.5), CornerRadius::same(3), Stroke::new(1.4, col), egui::StrokeKind::Inside);
    let c = rect.center();
    if is_veg {
        painter.circle_filled(c, rect.width() * 0.21, col);
    } else {
        let r = rect.width() * 0.24;
        painter.add(egui::Shape::convex_polygon(
            vec![pos2(c.x, c.y - r), pos2(c.x + r, c.y + r * 0.85), pos2(c.x - r, c.y + r * 0.85)],
            col,
            Stroke::NONE,
        ));
    }
}

/// Draws single-line text clipped neatly with ASCII `...` instead of slicing a glyph in half.
fn paint_text_ellipsis(
    painter: &egui::Painter,
    pos: egui::Pos2,
    max_w: f32,
    text: &str,
    font: FontId,
    color: Color32,
) {
    if max_w <= 6.0 {
        return;
    }
    let full_g = painter.layout_no_wrap(text.to_owned(), font.clone(), color);
    if full_g.size().x <= max_w {
        painter.galley(pos2(pos.x, pos.y - full_g.size().y * 0.5), full_g, color);
        return;
    }
    let chars: Vec<char> = text.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    let mut best = "...".to_owned();
    while lo <= hi {
        let mid = (lo + hi) / 2;
        let cand = format!("{}...", chars[..mid].iter().collect::<String>().trim_end());
        let w = painter.layout_no_wrap(cand.clone(), font.clone(), color).size().x;
        if w <= max_w {
            best = cand;
            lo = mid + 1;
        } else if mid == 0 {
            break;
        } else {
            hi = mid - 1;
        }
    }
    let g = painter.layout_no_wrap(best, font, color);
    painter.galley(pos2(pos.x, pos.y - g.size().y * 0.5), g, color);
}

fn single_card_height(cfg: &crate::data::CardCustomization) -> f32 {
    let base: f32 = match cfg.density {
        crate::data::CardDensity::Comfortable => 350.0,
        crate::data::CardDensity::Balanced => 318.0,
        crate::data::CardDensity::Compact => 282.0,
    };
    let has_meta = cfg.show_item_type || cfg.show_protein || cfg.show_calories || cfg.show_freshness || cfg.show_origin || cfg.show_certification || cfg.show_rating;
    base + if cfg.show_description { 20.0 } else { 0.0 } + if has_meta { 20.0 } else { 0.0 }
}

fn grid_card_height(cols: usize, cfg: &crate::data::CardCustomization) -> f32 {
    match cols {
        2 => {
            let mut h: f32 = 272.0;
            if cfg.show_protein || cfg.show_calories || cfg.show_origin || cfg.show_certification || cfg.show_freshness || cfg.show_item_type {
                h += 18.0;
            }
            if cfg.show_description {
                h += 16.0;
            }
            if cfg.show_mrp_strike || cfg.show_unit_price {
                h += 14.0;
            }
            h
        }
        3 => 204.0,
        _ => 162.0,
    }
}

fn compact_row_height(cfg: &crate::data::CardCustomization) -> f32 {
    let mut h: f32 = 104.0;
    if cfg.show_protein || cfg.show_calories || cfg.show_origin || cfg.show_certification || cfg.show_freshness || cfg.show_item_type || cfg.show_rating {
        h += 16.0;
    }
    if cfg.show_description {
        h += 16.0;
    }
    h
}

/// Full-width product card — exact native Quake Rust design DNA, honoring all 20 customisation options!
pub fn render_product_card_full(
    ui: &mut Ui,
    state: &mut AppState,
    loader: &mut ImageLoader,
    palette: &Palette,
    product: &'static Product,
    card_w: f32,
    row_idx: usize,
) {
    let cfg = state.data.card_config.clone();
    let acfg = state.data.aurora_config.clone();
    let rec = global_db().get(product.id);
    let in_cart = state.is_in_cart(product.id);
    let is_selected = state.is_ai_selected(product.id);
    let is_wish = state.is_wishlisted(product.id);
    let rad = cfg.corner_style.radius() as u8;
    let card_h = single_card_height(&cfg);

    let (base_rect, resp) = ui.allocate_exact_size(vec2(card_w, card_h), Sense::click());
    let slot = crate::formatters::fnv1a_64(product.id) ^ (row_idx as u64);
    let press_sc = state.aurora.press_scale(&acfg, crate::animations::ids::PRESS_PRODUCT_CARD, slot, resp.is_pointer_button_down_on());
    let hover_dy = state.aurora.hover_lift(&acfg, crate::animations::ids::HOVER_PRODUCT_CARD, slot, resp.hovered());
    let rect = Rect::from_center_size(base_rect.center() + vec2(0.0, -hover_dy), base_rect.size() * press_sc);
    let img_url = query_url(product.image_query, palette.is_dark);

    // Native drop shadow + full-bleed photo
    ui.painter().rect_filled(
        rect.translate(vec2(0.0, 7.0 + hover_dy * 0.8)),
        CornerRadius::same(rad),
        Color32::from_rgba_unmultiplied(0, 0, 0, if palette.is_dark { 105 } else { 46 }),
    );
    paint_cached_image(ui, loader, &img_url, rect, rad as f32, 255, 800, Color32::from_rgb(34, 34, 34));

    if resp.hovered() || resp.is_pointer_button_down_on() {
        if let Some(ph) = state.aurora.per_card_shimmer(&acfg, crate::animations::ids::SHIMMER_CARD, slot, true, 0.85) {
            crate::ui::widgets::paint_shimmer_sweep(ui.painter(), rect, rad as f32, ph, 0.42 * acfg.intensity.motion_scale());
        }
    } else {
        let _ = state.aurora.per_card_shimmer(&acfg, crate::animations::ids::SHIMMER_CARD, slot, false, 0.85);
    }

    // Subtle theme-colored border (uses palette.accent when Selected or Pro — ZERO neon purple!)
    let border_c = if is_selected {
        palette.accent
    } else if state.data.selected_ui == UiStyle::Pro {
        alpha(palette.accent, 115)
    } else if palette.is_dark {
        Color32::from_rgba_unmultiplied(255, 255, 255, 28)
    } else {
        Color32::from_rgba_unmultiplied(0, 0, 0, 26)
    };
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(rad),
        Stroke::new(if is_selected { 2.0 } else { 1.0 }, border_c),
        egui::StrokeKind::Inside,
    );

    // Top-left subtle translucent badges
    let mut top_x = rect.left() + 12.0;
    let top_y = rect.top() + 12.0;
    if cfg.show_veg_non_veg {
        if let Some(r) = rec {
            paint_fssai_mark(ui.painter(), Rect::from_min_size(pos2(top_x, top_y), vec2(20.0, 20.0)), r.is_veg);
            top_x += 26.0;
        }
    }
    if cfg.show_discount_badge && product.discount_percent() > 0 {
        let lbl = format!("-{}%", product.discount_percent());
        let dr = Rect::from_min_size(pos2(top_x, top_y), vec2(42.0, 20.0));
        ui.painter().rect_filled(dr, CornerRadius::same(10), palette.accent);
        ui.painter().text(dr.center(), Align2::CENTER_CENTER, lbl, bold_font(10.0), Color32::WHITE);
        top_x += 48.0;
    }
    if cfg.show_ribbon {
        let lbl = match product.category {
            Category::Premium => "RESERVE",
            Category::NewCollection => "NEW",
            _ => "PICK",
        };
        let rr = Rect::from_min_size(pos2(top_x, top_y), vec2(54.0, 20.0));
        ui.painter().rect_filled(rr, CornerRadius::same(10), Color32::from_rgba_unmultiplied(0, 0, 0, 175));
        ui.painter().text(rr.center(), Align2::CENTER_CENTER, lbl, bold_font(9.5), Color32::WHITE);
        top_x += 60.0;
    }
    if cfg.show_category_label {
        let lbl = product.category.label();
        let g = ui.painter().layout_no_wrap(lbl.to_owned(), bold_font(9.5), Color32::WHITE);
        let cr = Rect::from_min_size(pos2(top_x, top_y), vec2(g.size().x + 14.0, 20.0));
        if cr.right() < rect.right() - 62.0 {
            ui.painter().rect_filled(cr, CornerRadius::same(10), Color32::from_rgba_unmultiplied(0, 0, 0, 150));
            ui.painter().text(cr.center(), Align2::CENTER_CENTER, lbl, bold_font(9.5), Color32::WHITE);
        }
    }

    // Top-right wishlist & stock indicator
    let mut wish_clicked = false;
    let mut rx_top = rect.right() - 28.0;
    if cfg.show_wishlist_btn {
        let wr = Rect::from_center_size(pos2(rx_top, rect.top() + 22.0), vec2(32.0, 32.0));
        ui.painter().circle_filled(wr.center(), 15.0, Color32::from_rgba_unmultiplied(0, 0, 0, 122));
        paint_icon(ui.painter(), if is_wish { Icon::Heart } else { Icon::HeartOutline }, wr.center(), 16.0, if is_wish { Color32::from_rgb(244, 63, 94) } else { Color32::WHITE });
        wish_clicked = ui.interact(wr, ui.scope_id().with(("pc_w", product.id)), Sense::click()).clicked();
        rx_top -= 30.0;
    }
    if cfg.show_stock_dot {
        let dr = Rect::from_center_size(pos2(rx_top, rect.top() + 22.0), vec2(18.0, 18.0));
        ui.painter().circle_filled(dr.center(), 9.0, Color32::from_rgba_unmultiplied(0, 0, 0, 122));
        ui.painter().circle_filled(dr.center(), 4.2, GREEN);
    }

    // Exact native Quake Rust frosted dark bottom panel
    let has_meta = cfg.show_item_type || cfg.show_protein || cfg.show_calories || cfg.show_freshness || cfg.show_origin || cfg.show_certification || cfg.show_rating;
    let mut ov_h = 88.0;
    if has_meta { ov_h += 22.0; }
    if cfg.show_description { ov_h += 19.0; }

    let ov_rect = Rect::from_min_max(pos2(rect.left(), rect.bottom() - ov_h), rect.max);
    ui.painter().rect_filled(
        ov_rect,
        CornerRadius { nw: 0, ne: 0, sw: rad, se: rad },
        Color32::from_rgba_unmultiplied(0, 0, 0, if palette.is_dark { 196 } else { 172 }),
    );
    ui.painter().line_segment(
        [ov_rect.left_top(), ov_rect.right_top()],
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, if palette.is_dark { 26 } else { 51 })),
    );

    let mut y = ov_rect.top() + 20.0;
    // Title + optional inline rating star on right
    let star_reserve = if cfg.show_rating && rec.is_some() { 54.0 } else { 0.0 };
    let t_clip = Rect::from_min_max(pos2(ov_rect.left() + 15.0, ov_rect.top() + 6.0), pos2(ov_rect.right() - 15.0 - star_reserve, ov_rect.top() + 36.0));
    ui.painter().with_clip_rect(t_clip).text(
        pos2(ov_rect.left() + 15.0, y),
        Align2::LEFT_CENTER,
        crate::lang_packs::prod_name(state.data.selected_language, product),
        bold_font(18.5),
        Color32::WHITE,
    );
    if cfg.show_rating {
        if let Some(r) = rec {
            paint_icon(ui.painter(), Icon::Star, pos2(ov_rect.right() - 46.0, y), 13.0, STAR_GOLD);
            ui.painter().text(pos2(ov_rect.right() - 15.0, y), Align2::RIGHT_CENTER, format!("{:.1}", r.rating), bold_font(12.5), Color32::WHITE);
        }
    }
    y += 22.0;

    if has_meta {
        let mut parts: Vec<String> = Vec::new();
        if let Some(r) = rec {
            if cfg.show_item_type { parts.push(r.item_type.clone()); }
            if cfg.show_protein { parts.push(format!("{:.0}g prot", r.protein_pack)); }
            if cfg.show_calories { parts.push(format!("{} kcal", r.calories_pack)); }
            if cfg.show_freshness { parts.push(format!("{}d fresh", r.freshness_days)); }
            if cfg.show_origin { parts.push(r.origin_region.clone()); }
            if cfg.show_certification && !r.certification.is_empty() {
                parts.push(r.certification.clone());
            }
        }
        if !parts.is_empty() {
            let max_w = (ov_rect.width() - 30.0).max(40.0);
            paint_text_ellipsis(
                ui.painter(),
                pos2(ov_rect.left() + 15.0, y),
                max_w,
                &parts.join(" • "),
                FontId::proportional(11.5),
                Color32::from_rgba_unmultiplied(230, 232, 236, 230),
            );
            y += 18.0;
        }
    }

    if cfg.show_description {
        let max_w = (ov_rect.width() - 30.0).max(40.0);
        paint_text_ellipsis(
            ui.painter(),
            pos2(ov_rect.left() + 15.0, y),
            max_w,
            product.description,
            FontId::proportional(11.0),
            Color32::from_rgba_unmultiplied(210, 214, 220, 215),
        );
    }

    // Bottom price + volume row paired with exact circular frosted glass action buttons!
    let btn_cy = ov_rect.bottom() - 27.0;
    let right_btns = (if cfg.show_add_btn { 48.0 } else { 0.0 }) + (if cfg.show_select_btn { 48.0 } else { 0.0 });
    let p_clip = Rect::from_min_max(pos2(ov_rect.left() + 15.0, btn_cy - 18.0), pos2(ov_rect.right() - right_btns - 10.0, btn_cy + 18.0));
    let mut px = ov_rect.left() + 15.0;

    if cfg.show_price {
        let p_str = format_inr(product.discounted_price());
        let p_gal = ui.painter().layout_no_wrap(p_str, bold_font(17.5), Color32::WHITE);
        ui.painter().with_clip_rect(p_clip).galley(pos2(px, btn_cy - p_gal.size().y * 0.5), p_gal.clone(), Color32::WHITE);
        px += p_gal.size().x + 8.0;

        if cfg.show_mrp_strike && product.discount_percent() > 0 && px + 36.0 < p_clip.right() {
            let m_gal = ui.painter().layout_no_wrap(format_inr(product.price), FontId::proportional(12.5), Color32::from_rgba_unmultiplied(205, 205, 205, 205));
            let mr = Rect::from_min_size(pos2(px, btn_cy - m_gal.size().y * 0.5), m_gal.size());
            ui.painter().with_clip_rect(p_clip).galley(mr.min, m_gal, Color32::from_rgba_unmultiplied(205, 205, 205, 205));
            ui.painter().with_clip_rect(p_clip).line_segment([pos2(mr.left(), mr.center().y), pos2(mr.right(), mr.center().y)], Stroke::new(1.0, Color32::from_rgba_unmultiplied(205, 205, 205, 205)));
            px += mr.width() + 8.0;
        }
    }
    if cfg.show_volume && px + 24.0 < p_clip.right() {
        let v_str = if cfg.show_price { format!("• {}", product.volume) } else { product.volume.to_owned() };
        let v_gal = ui.painter().layout_no_wrap(v_str, FontId::proportional(13.0), Color32::from_rgba_unmultiplied(230, 230, 230, 225));
        ui.painter().with_clip_rect(p_clip).galley(pos2(px, btn_cy - v_gal.size().y * 0.5), v_gal.clone(), Color32::from_rgba_unmultiplied(230, 230, 230, 225));
        px += v_gal.size().x + 8.0;
    }
    if cfg.show_unit_price && px + 44.0 < p_clip.right() {
        if let Some(r) = rec {
            let up = format_unit_inr(r.unit_price, &r.pack_unit);
            ui.painter().with_clip_rect(p_clip).text(pos2(px, btn_cy), Align2::LEFT_CENTER, up, FontId::proportional(11.0), Color32::from_rgba_unmultiplied(210, 214, 220, 220));
        }
    }

    // Native 40x40 frosted circles: Select (replaces Ask AI!) + Cart
    let mut cart_clicked = false;
    let mut sel_clicked = false;
    let mut rx = ov_rect.right() - 35.0;
    if cfg.show_add_btn {
        let cart_rect = Rect::from_center_size(pos2(rx, btn_cy), vec2(40.0, 40.0));
        let cart_resp = ui.interact(cart_rect, ui.scope_id().with(("pc_cart", product.id)), Sense::click());
        let cart_sc = state.aurora.press_scale(&acfg, crate::animations::ids::PRESS_CART_CIRCLE, slot ^ 0xC4, cart_resp.is_pointer_button_down_on());
        ui.painter().circle_filled(
            cart_rect.center(),
            20.0 * cart_sc,
            if in_cart { Color32::from_rgba_unmultiplied(76, 175, 80, 230) } else { Color32::from_rgba_unmultiplied(255, 255, 255, 42) },
        );
        ui.painter().circle_stroke(
            cart_rect.center(),
            20.0 * cart_sc,
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, if in_cart { 128 } else { 58 })),
        );
        paint_icon(ui.painter(), if in_cart { Icon::Check } else { Icon::Cart }, cart_rect.center(), 20.0 * cart_sc, Color32::WHITE);
        cart_clicked = cart_resp.clicked();
        rx -= 48.0;
    }
    if cfg.show_select_btn {
        let sel_r = Rect::from_center_size(pos2(rx, btn_cy), vec2(40.0, 40.0));
        let sel_resp = ui.interact(sel_r, ui.scope_id().with(("pc_sel", product.id)), Sense::click());
        let sel_sc = state.aurora.press_scale(&acfg, crate::animations::ids::PRESS_AI_SPARKLE, slot ^ 0xA1, sel_resp.is_pointer_button_down_on());
        ui.painter().circle_filled(
            sel_r.center(),
            20.0 * sel_sc,
            if is_selected { palette.accent } else { Color32::from_rgba_unmultiplied(255, 255, 255, 42) },
        );
        ui.painter().circle_stroke(
            sel_r.center(),
            20.0 * sel_sc,
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, if is_selected { 140 } else { 58 })),
        );
        if is_selected {
            paint_icon(ui.painter(), Icon::Check, sel_r.center(), 18.0 * sel_sc, Color32::WHITE);
        } else {
            ui.painter().circle_stroke(sel_r.center(), 7.5 * sel_sc, Stroke::new(1.8, Color32::WHITE));
        }
        sel_clicked = sel_resp.clicked();
    }

    if wish_clicked {
        state.haptic(HapticEvent::Selection);
        state.toggle_wishlist(product);
    } else if sel_clicked {
        state.haptic(HapticEvent::Selection);
        state.toggle_ai_select(product.id);
    } else if cart_clicked {
        state.haptic(HapticEvent::Medium);
        state.toggle_cart_product(product);
    } else if resp.clicked() {
        state.haptic(HapticEvent::Light);
        state.open_overlay(Overlay::ProductDetails(product.id));
    }
}

/// 2-, 3-, and 4-column grid cards — native surface styling, crisp shadows, ALL options rendered cleanly!
#[allow(clippy::too_many_arguments)]
fn render_product_card_grid(
    ui: &mut Ui,
    state: &mut AppState,
    loader: &mut ImageLoader,
    palette: &Palette,
    product: &'static Product,
    w: f32,
    h: f32,
    cols: usize,
    row_idx: usize,
) {
    let cfg = state.data.card_config.clone();
    let rec = global_db().get(product.id);
    let in_cart = state.is_in_cart(product.id);
    let is_selected = state.is_ai_selected(product.id);
    let is_wish = state.is_wishlisted(product.id);
    let rad = (cfg.corner_style.radius() * if cols == 2 { 0.9 } else if cols == 3 { 0.65 } else { 0.5 }) as u8;
    let img_h = (w * if cols == 2 { 0.72 } else if cols == 3 { 0.80 } else { 0.84 }).round().min(h * 0.58);

    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    ui.painter().rect_filled(
        rect.translate(vec2(0.0, 4.0)),
        CornerRadius::same(rad),
        Color32::from_rgba_unmultiplied(0, 0, 0, if palette.is_dark { 72 } else { 26 }),
    );
    ui.painter().rect_filled(rect, CornerRadius::same(rad), palette.surface);
    let img_r = Rect::from_min_size(rect.min, vec2(w, img_h));
    paint_cached_image(ui, loader, &query_url(product.image_query, palette.is_dark), img_r, rad as f32, 255, 480, Color32::from_rgb(36, 36, 36));
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(rad),
        Stroke::new(if is_selected { 2.0 } else { 1.0 }, if is_selected { palette.accent } else { palette.border }),
        egui::StrokeKind::Inside,
    );

    // Top-left FSSAI veg/non-veg + discount + ribbon
    let mut tx = rect.left() + 7.0;
    if cfg.show_veg_non_veg {
        if let Some(r) = rec {
            paint_fssai_mark(ui.painter(), Rect::from_min_size(pos2(tx, rect.top() + 7.0), vec2(if cols <= 2 { 17.0 } else { 14.0 }, if cols <= 2 { 17.0 } else { 14.0 })), r.is_veg);
            tx += if cols <= 2 { 21.0 } else { 17.0 };
        }
    }
    if cfg.show_discount_badge && product.discount_percent() > 0 && cols <= 3 {
        let dr = Rect::from_min_size(pos2(tx, rect.top() + 7.0), vec2(34.0, 17.0));
        ui.painter().rect_filled(dr, CornerRadius::same(8), palette.accent);
        ui.painter().text(dr.center(), Align2::CENTER_CENTER, format!("-{}%", product.discount_percent()), bold_font(8.8), Color32::WHITE);
    }
    if cfg.show_ribbon && cols == 2 && tx + 54.0 < rect.right() - 48.0 && product.discount_percent() == 0 {
        let lbl = if product.category == Category::Premium { "RESERVE" } else { "NEW" };
        let rr = Rect::from_min_size(pos2(tx, rect.top() + 7.0), vec2(48.0, 17.0));
        ui.painter().rect_filled(rr, CornerRadius::same(8), Color32::from_rgba_unmultiplied(0, 0, 0, 168));
        ui.painter().text(rr.center(), Align2::CENTER_CENTER, lbl, bold_font(8.2), Color32::WHITE);
    }

    // Top-right Select + optional Wishlist (cols == 2)
    let mut sel_clicked = false;
    let mut wish_clicked = false;
    let mut tr_x = rect.right() - if cols == 2 { 17.0 } else { 13.0 };
    if cfg.show_select_btn {
        let sz = if cols == 2 { 24.0 } else { 20.0 };
        let sr = Rect::from_center_size(pos2(tr_x, rect.top() + 16.0), vec2(sz, sz));
        ui.painter().circle_filled(sr.center(), sz * 0.5, if is_selected { palette.accent } else { Color32::from_rgba_unmultiplied(0, 0, 0, 138) });
        if is_selected {
            paint_icon(ui.painter(), Icon::Check, sr.center(), sz * 0.52, Color32::WHITE);
        } else {
            ui.painter().circle_stroke(sr.center(), sz * 0.27, Stroke::new(1.4, Color32::WHITE));
        }
        sel_clicked = ui.interact(sr, ui.scope_id().with(("g_sel", product.id, row_idx)), Sense::click()).clicked();
        tr_x -= sz + 5.0;
    }
    if cfg.show_wishlist_btn && cols == 2 {
        let wr = Rect::from_center_size(pos2(tr_x, rect.top() + 16.0), vec2(24.0, 24.0));
        ui.painter().circle_filled(wr.center(), 12.0, Color32::from_rgba_unmultiplied(0, 0, 0, 138));
        paint_icon(ui.painter(), if is_wish { Icon::Heart } else { Icon::HeartOutline }, wr.center(), 12.5, if is_wish { Color32::from_rgb(244, 63, 94) } else { Color32::WHITE });
        wish_clicked = ui.interact(wr, ui.scope_id().with(("g_w", product.id, row_idx)), Sense::click()).clicked();
    }

    // Info area
    let pad = if cols == 2 { 10.0 } else { 6.0 };
    let max_text_w = (w - pad * 2.0).max(24.0);
    let mut y = img_r.bottom() + if cols == 2 { 13.0 } else { 10.0 };
    let t_size = if cols == 2 { 13.5 } else if cols == 3 { 11.0 } else { 9.5 };
    paint_text_ellipsis(ui.painter(), pos2(rect.left() + pad, y), max_text_w, product.name, bold_font(t_size), palette.text_strong);
    y += if cols == 2 { 17.0 } else { 13.0 };

    // Volume + crisp vector Rating star row
    if cfg.show_volume || (cfg.show_rating && cols <= 3) || (cfg.show_stock_dot && cols == 2) {
        let mut sx = rect.left() + pad;
        if cfg.show_volume {
            let vg = ui.painter().layout_no_wrap(product.volume.to_owned(), FontId::proportional(if cols == 2 { 11.0 } else { 9.0 }), palette.text_subtle);
            ui.painter().with_clip_rect(Rect::from_min_max(pos2(sx, y - 8.0), pos2(rect.right() - pad, y + 8.0))).galley(pos2(sx, y - vg.size().y * 0.5), vg.clone(), palette.text_subtle);
            sx += vg.size().x + 6.0;
        }
        if cfg.show_rating && cols <= 3 && sx + 28.0 < rect.right() - pad {
            if let Some(r) = rec {
                paint_icon(ui.painter(), Icon::Star, pos2(sx + 5.0, y), 9.5, STAR_GOLD);
                ui.painter().text(pos2(sx + 12.0, y), Align2::LEFT_CENTER, format!("{:.1}", r.rating), bold_font(if cols == 2 { 10.5 } else { 9.0 }), palette.text);
                sx += 34.0;
            }
        }
        if cfg.show_stock_dot && cols == 2 && sx + 10.0 < rect.right() - pad {
            ui.painter().circle_filled(pos2(sx + 4.0, y), 3.2, GREEN);
        }
        y += if cols == 2 { 16.0 } else { 12.0 };
    }

    // Extra metadata row on 2-col cards (Protein, Calories, Origin, Type, Cert, Freshness)
    if cols == 2 {
        if let Some(r) = rec {
            let mut bits = Vec::new();
            if cfg.show_item_type { bits.push(r.item_type.clone()); }
            if cfg.show_protein { bits.push(format!("{:.0}g P", r.protein_pack)); }
            if cfg.show_calories { bits.push(format!("{} kcal", r.calories_pack)); }
            if cfg.show_origin { bits.push(r.origin_region.clone()); }
            if cfg.show_freshness { bits.push(format!("{}d", r.freshness_days)); }
            if cfg.show_certification && !r.certification.is_empty() { bits.push(r.certification.clone()); }
            if !bits.is_empty() {
                paint_text_ellipsis(ui.painter(), pos2(rect.left() + pad, y), max_text_w, &bits.join(" • "), FontId::proportional(10.0), palette.text_muted);
                y += 15.0;
            }
        }
        if cfg.show_description {
            paint_text_ellipsis(ui.painter(), pos2(rect.left() + pad, y), max_text_w, product.description, FontId::proportional(9.5), palette.text_subtle);
        }
    }

    // Always-visible Price + MRP/Unit Price + circular +/cart button!
    let bot_cy = rect.bottom() - if cols == 2 { 20.0 } else { 15.0 };
    if cfg.show_price {
        let p_str = format_inr(product.discounted_price());
        if cols == 2 && (cfg.show_mrp_strike || cfg.show_unit_price) {
            let mut sub_line = String::new();
            if cfg.show_mrp_strike && product.discount_percent() > 0 {
                sub_line.push_str(&format!("MRP {}", format_inr(product.price)));
            }
            if cfg.show_unit_price {
                if let Some(r) = rec {
                    if !sub_line.is_empty() { sub_line.push_str(" • "); }
                    sub_line.push_str(&format_unit_inr(r.unit_price, &r.pack_unit));
                }
            }
            if !sub_line.is_empty() {
                paint_text_ellipsis(ui.painter(), pos2(rect.left() + pad, bot_cy - 15.0), (max_text_w - 34.0).max(40.0), &sub_line, FontId::proportional(9.5), palette.text_subtle);
            }
        }
        ui.painter().text(
            pos2(rect.left() + pad, bot_cy),
            Align2::LEFT_CENTER,
            p_str,
            bold_font(if cols == 2 { 14.0 } else if cols == 3 { 11.0 } else { 9.5 }),
            palette.accent,
        );
    }
    let mut cart_clicked = false;
    if cfg.show_add_btn {
        let bs = if cols == 2 { 30.0 } else { 22.0 };
        let cr = Rect::from_center_size(pos2(rect.right() - pad - bs * 0.5, bot_cy), vec2(bs, bs));
        ui.painter().circle_filled(cr.center(), bs * 0.5, if in_cart { GREEN } else { palette.accent });
        paint_icon(ui.painter(), if in_cart { Icon::Check } else { Icon::Plus }, cr.center(), bs * 0.54, Color32::WHITE);
        cart_clicked = ui.interact(cr, ui.scope_id().with(("g_cart", product.id, row_idx)), Sense::click()).clicked();
    }

    if wish_clicked {
        state.haptic(HapticEvent::Selection);
        state.toggle_wishlist(product);
    } else if sel_clicked {
        state.haptic(HapticEvent::Selection);
        state.toggle_ai_select(product.id);
    } else if cart_clicked {
        state.haptic(HapticEvent::Medium);
        state.toggle_cart_product(product);
    } else if resp.clicked() {
        state.haptic(HapticEvent::Light);
        state.open_overlay(Overlay::ProductDetails(product.id));
    }
}

/// Compact Horizontal Row Card — clean native Quake Rust card aesthetic.
#[allow(clippy::too_many_arguments)]
fn render_compact_horizontal_card(
    ui: &mut Ui,
    state: &mut AppState,
    loader: &mut ImageLoader,
    palette: &Palette,
    product: &'static Product,
    w: f32,
    h: f32,
    row_idx: usize,
) {
    let cfg = state.data.card_config.clone();
    let rec = global_db().get(product.id);
    let in_cart = state.is_in_cart(product.id);
    let is_selected = state.is_ai_selected(product.id);
    let rad = (cfg.corner_style.radius() * 0.85) as u8;

    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    ui.painter().rect_filled(
        rect.translate(vec2(0.0, 3.0)),
        CornerRadius::same(rad),
        Color32::from_rgba_unmultiplied(0, 0, 0, if palette.is_dark { 64 } else { 22 }),
    );
    ui.painter().rect_filled(rect, CornerRadius::same(rad), palette.surface);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(rad),
        Stroke::new(if is_selected { 2.0 } else { 1.0 }, if is_selected { palette.accent } else { palette.border }),
        egui::StrokeKind::Inside,
    );

    let thumb_s = (h - 18.0).min(88.0);
    let img_r = Rect::from_min_size(pos2(rect.left() + 9.0, rect.center().y - thumb_s * 0.5), vec2(thumb_s, thumb_s));
    paint_cached_image(ui, loader, &query_url(product.image_query, palette.is_dark), img_r, 12.0, 255, 240, palette.surface_subtle);

    let text_x = img_r.right() + 12.0;
    let right_pad = rect.right() - 88.0;
    let mut ty = rect.top() + 22.0;

    let mut title_x = text_x;
    if cfg.show_veg_non_veg {
        if let Some(r) = rec {
            paint_fssai_mark(ui.painter(), Rect::from_min_size(pos2(title_x, ty - 7.5), vec2(15.0, 15.0)), r.is_veg);
            title_x += 20.0;
        }
    }
    paint_text_ellipsis(ui.painter(), pos2(title_x, ty), (rect.right() - 12.0 - title_x).max(40.0), product.name, bold_font(14.5), palette.text_strong);
    ty += 19.0;

    // Volume + crisp vector star + metadata
    let mut mx = text_x;
    if cfg.show_volume {
        let vg = ui.painter().layout_no_wrap(product.volume.to_owned(), FontId::proportional(11.5), palette.text_subtle);
        ui.painter().galley(pos2(mx, ty - vg.size().y * 0.5), vg.clone(), palette.text_subtle);
        mx += vg.size().x + 8.0;
    }
    if cfg.show_rating {
        if let Some(r) = rec {
            paint_icon(ui.painter(), Icon::Star, pos2(mx + 5.0, ty), 10.5, STAR_GOLD);
            ui.painter().text(pos2(mx + 13.0, ty), Align2::LEFT_CENTER, format!("{:.1}", r.rating), bold_font(11.0), palette.text);
            mx += 38.0;
        }
    }
    if let Some(r) = rec {
        let mut bits = Vec::new();
        if cfg.show_item_type { bits.push(r.item_type.clone()); }
        if cfg.show_protein { bits.push(format!("{:.0}g P", r.protein_pack)); }
        if cfg.show_calories { bits.push(format!("{} kcal", r.calories_pack)); }
        if cfg.show_origin { bits.push(r.origin_region.clone()); }
        if cfg.show_freshness { bits.push(format!("{}d", r.freshness_days)); }
        if cfg.show_certification && !r.certification.is_empty() { bits.push(r.certification.clone()); }
        if !bits.is_empty() && mx + 20.0 < right_pad {
            paint_text_ellipsis(ui.painter(), pos2(mx, ty), (right_pad - mx).max(20.0), &bits.join(" • "), FontId::proportional(10.5), palette.text_muted);
        }
    }
    ty += 16.0;

    if cfg.show_description {
        paint_text_ellipsis(ui.painter(), pos2(text_x, ty), (right_pad - text_x).max(40.0), product.description, FontId::proportional(10.5), palette.text_subtle);
    }

    // Bottom price + MRP + discount + unit price
    let py = rect.bottom() - 22.0;
    let mut px = text_x;
    if cfg.show_price {
        let p_gal = ui.painter().layout_no_wrap(format_inr(product.discounted_price()), bold_font(15.0), palette.accent);
        ui.painter().galley(pos2(px, py - p_gal.size().y * 0.5), p_gal.clone(), palette.accent);
        px += p_gal.size().x + 8.0;
        if cfg.show_mrp_strike && product.discount_percent() > 0 && px + 36.0 < right_pad {
            let m_gal = ui.painter().layout_no_wrap(format_inr(product.price), FontId::proportional(11.5), palette.text_subtle);
            let mr = Rect::from_min_size(pos2(px, py - m_gal.size().y * 0.5), m_gal.size());
            ui.painter().galley(mr.min, m_gal, palette.text_subtle);
            ui.painter().line_segment([pos2(mr.left(), mr.center().y), pos2(mr.right(), mr.center().y)], Stroke::new(1.0, palette.text_subtle));
            px += mr.width() + 7.0;
        }
    }
    if cfg.show_discount_badge && product.discount_percent() > 0 && px + 30.0 < right_pad {
        ui.painter().text(pos2(px, py), Align2::LEFT_CENTER, format!("-{}%", product.discount_percent()), bold_font(11.0), GREEN);
        px += 34.0;
    }
    if cfg.show_unit_price && px + 38.0 < right_pad {
        if let Some(r) = rec {
            ui.painter().text(pos2(px, py), Align2::LEFT_CENTER, format_unit_inr(r.unit_price, &r.pack_unit), FontId::proportional(10.0), palette.text_muted);
        }
    }

    let mut sel_clicked = false;
    if cfg.show_select_btn {
        let sr = Rect::from_center_size(pos2(rect.right() - 62.0, py), vec2(30.0, 30.0));
        ui.painter().circle_filled(sr.center(), 15.0, if is_selected { palette.accent } else { palette.surface_subtle });
        if is_selected {
            paint_icon(ui.painter(), Icon::Check, sr.center(), 14.0, Color32::WHITE);
        } else {
            ui.painter().circle_stroke(sr.center(), 6.0, Stroke::new(1.5, palette.text_muted));
        }
        sel_clicked = ui.interact(sr, ui.scope_id().with(("ch_sel", product.id, row_idx)), Sense::click()).clicked();
    }
    let mut cart_clicked = false;
    if cfg.show_add_btn {
        let cr = Rect::from_center_size(pos2(rect.right() - 26.0, py), vec2(32.0, 32.0));
        ui.painter().circle_filled(cr.center(), 16.0, if in_cart { GREEN } else { palette.accent });
        paint_icon(ui.painter(), if in_cart { Icon::Check } else { Icon::Plus }, cr.center(), 18.0, Color32::WHITE);
        cart_clicked = ui.interact(cr, ui.scope_id().with(("ch_cart", product.id, row_idx)), Sense::click()).clicked();
    }

    if sel_clicked {
        state.haptic(HapticEvent::Selection);
        state.toggle_ai_select(product.id);
    } else if cart_clicked {
        state.haptic(HapticEvent::Medium);
        state.toggle_cart_product(product);
    } else if resp.clicked() {
        state.haptic(HapticEvent::Light);
        state.open_overlay(Overlay::ProductDetails(product.id));
    }
}

/// Clean Tree View (`Category / Item Type / Product`) matching Account Settings cards.
fn render_tree_view(
    ui: &mut Ui,
    state: &mut AppState,
    loader: &mut ImageLoader,
    palette: &Palette,
    products: &[&'static Product],
    width: f32,
) {
    let db = global_db();
    let cats = [Category::Premium, Category::NewCollection, Category::Casual, Category::Daily];
    let row_w = (width - 28.0).min(450.0);

    for cat in cats {
        let cat_items: Vec<&'static Product> = products.iter().copied().filter(|p| p.category == cat).collect();
        if cat_items.is_empty() {
            continue;
        }
        let expanded = state.tree_expanded_cats.contains(&cat);

        ui.vertical_centered(|ui| {
            let (cr, resp) = ui.allocate_exact_size(vec2(row_w, 50.0), Sense::click());
            ui.painter().rect_filled(cr, CornerRadius::same(16), palette.surface);
            ui.painter().rect_stroke(cr, CornerRadius::same(16), Stroke::new(1.0, if expanded { palette.accent } else { palette.border }), egui::StrokeKind::Inside);
            paint_icon(ui.painter(), if expanded { Icon::ArrowDown } else { Icon::ChevronRight }, pos2(cr.left() + 22.0, cr.center().y), 16.0, palette.accent);
            ui.painter().text(pos2(cr.left() + 42.0, cr.center().y), Align2::LEFT_CENTER, cat.label(), bold_font(15.5), palette.text_strong);
            let cnt_r = Rect::from_center_size(pos2(cr.right() - 40.0, cr.center().y), vec2(58.0, 22.0));
            ui.painter().rect_filled(cnt_r, CornerRadius::same(11), palette.accent_tint15);
            ui.painter().text(cnt_r.center(), Align2::CENTER_CENTER, format!("{} items", cat_items.len()), bold_font(10.5), palette.accent);
            if resp.clicked() {
                state.haptic(HapticEvent::Selection);
                if expanded { state.tree_expanded_cats.remove(&cat); } else { state.tree_expanded_cats.insert(cat); }
            }
        });
        ui.add_space(7.0);

        if expanded {
            let mut by_type: std::collections::BTreeMap<String, Vec<&'static Product>> = std::collections::BTreeMap::new();
            for p in cat_items {
                let ty = db.get(p.id).map(|r| r.item_type.clone()).unwrap_or_else(|| "Gourmet Pantry".to_owned());
                by_type.entry(ty).or_default().push(p);
            }
            for (ty, items) in by_type {
                let key = (cat, ty.clone());
                let t_exp = state.tree_expanded_types.contains(&key);
                ui.vertical_centered(|ui| {
                    let (tr, resp) = ui.allocate_exact_size(vec2(row_w - 22.0, 40.0), Sense::click());
                    ui.painter().rect_filled(tr, CornerRadius::same(12), palette.surface_subtle);
                    paint_icon(ui.painter(), if t_exp { Icon::ArrowDown } else { Icon::ChevronRight }, pos2(tr.left() + 16.0, tr.center().y), 14.0, palette.text_muted);
                    ui.painter().text(pos2(tr.left() + 34.0, tr.center().y), Align2::LEFT_CENTER, &ty, bold_font(13.5), palette.text);
                    ui.painter().text(pos2(tr.right() - 14.0, tr.center().y), Align2::RIGHT_CENTER, format!("{}", items.len()), FontId::proportional(11.5), palette.text_subtle);
                    if resp.clicked() {
                        state.haptic(HapticEvent::Tick);
                        if t_exp { state.tree_expanded_types.remove(&key); } else { state.tree_expanded_types.insert(key); }
                    }
                });
                ui.add_space(6.0);
                if t_exp {
                    for (idx, p) in items.iter().take(24).enumerate() {
                        ui.vertical_centered(|ui| {
                            render_compact_horizontal_card(ui, state, loader, palette, p, row_w - 34.0, 96.0, idx);
                        });
                        ui.add_space(8.0);
                    }
                }
            }
            ui.add_space(8.0);
        }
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
    let bg = if is_dark_bar { Color32::from_rgba_unmultiplied(18, 18, 18, 246) } else { Color32::from_rgba_unmultiplied(255, 255, 255, 248) };
    let bc = if is_dark_bar { Color32::from_rgba_unmultiplied(255, 255, 255, 38) } else { Color32::from_rgba_unmultiplied(0, 0, 0, 26) };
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
    let glide_cx = state.aurora.spring_glide(&acfg, crate::animations::ids::NAV_PILL_GLIDE, 0x911D, target_cx);
    let glide_pw = state.aurora.spring_glide(&acfg, crate::animations::ids::NAV_PILL_GLIDE, 0x911E, target_pw);
    let pill_r = Rect::from_center_size(pos2(glide_cx, bar_rect.center().y), vec2(glide_pw, 40.0));
    let pill_bg = if is_dark_bar { Color32::from_rgba_unmultiplied(255, 255, 255, 26) } else { Color32::from_rgba_unmultiplied(0, 0, 0, 13) };
    ui.painter().rect_filled(pill_r, CornerRadius::same(16), pill_bg);

    for (i, (tab, label, icon, forced_accent)) in tabs.into_iter().enumerate() {
        let active = state.active_tab == tab;
        let center_x = bar_rect.left() + 10.0 + (i as f32 + 0.5) * slot_w;
        let active_color = forced_accent.unwrap_or(palette.accent);
        let fg = if active { active_color } else if is_dark_bar { Color32::from_rgba_unmultiplied(255, 255, 255, 140) } else { Color32::from_rgba_unmultiplied(0, 0, 0, 128) };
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
            state.haptic(HapticEvent::Selection);
            state.active_tab = tab;
        }
    }
}
