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
    icon_button, paint_cached_image, paint_vertical_gradient, render_formatted_text,
};

pub fn render_header(ui: &mut Ui, state: &mut AppState, loader: &mut ImageLoader, palette: &Palette) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 62.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::ZERO, palette.surface);
    ui.painter().line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(1.0, palette.border),
    );

    // Profile pill on left
    let display_name = if state.data.account_name.len() > 14 {
        format!("{}…", &state.data.account_name[..13])
    } else {
        state.data.account_name.clone()
    };
    let name_galley = ui
        .painter()
        .layout_no_wrap(display_name, FontId::proportional(15.0), Color32::WHITE);
    let pill_w = (46.0 + name_galley.size().x + 18.0).min(width * 0.56);
    let pill_rect = Rect::from_min_size(pos2(rect.left() + 14.0, rect.center().y - 21.0), vec2(pill_w, 42.0));
    let pill_resp = ui.interact(pill_rect, ui.scope_id().with("hdr_profile"), Sense::click());
    ui.painter().rect_filled(pill_rect, CornerRadius::same(21), Color32::from_rgb(74, 74, 74));

    let av_rect = Rect::from_center_size(pos2(pill_rect.left() + 21.0, pill_rect.center().y), vec2(30.0, 30.0));
    ui.painter().circle_filled(av_rect.center(), 15.0, palette.surface);
    if let Some(ref avatar_url) = state.data.avatar_url {
        if !avatar_url.is_empty() {
            paint_cached_image(ui, loader, avatar_url, av_rect, 15.0, 255, 128, palette.surface);
        } else {
            paint_icon(ui.painter(), Icon::Person, av_rect.center(), 19.0, Color32::from_rgb(74, 74, 74));
        }
    } else {
        paint_icon(ui.painter(), Icon::Person, av_rect.center(), 19.0, Color32::from_rgb(74, 74, 74));
    }
    ui.painter().galley(
        pos2(av_rect.right() + 9.0, pill_rect.center().y - name_galley.size().y * 0.5),
        name_galley,
        Color32::WHITE,
    );
    if pill_resp.clicked() {
        state.open_overlay(Overlay::Profile(ProfileTab::Orders));
    }

    // Right actions: Cart, Brush (Theme), Settings
    let right_icons = [
        (Icon::Cart, "hdr_cart"),
        (Icon::Brush, "hdr_theme"),
        (Icon::Settings, "hdr_settings"),
    ];
    let total_qty = state.cart_total_qty();
    for (i, (ic, id)) in right_icons.iter().rev().enumerate() {
        let cx = rect.right() - 28.0 - (i as f32) * 42.0;
        let btn_rect = Rect::from_center_size(pos2(cx, rect.center().y), vec2(38.0, 38.0));
        let resp = ui.interact(btn_rect, ui.scope_id().with(*id), Sense::click());
        if resp.hovered() {
            ui.painter().circle_filled(btn_rect.center(), 19.0, alpha(palette.icon_color, 20));
        }
        paint_icon(ui.painter(), *ic, btn_rect.center(), 22.0, palette.icon_color);
        if *ic == Icon::Cart && total_qty > 0 {
            let bc = pos2(btn_rect.right() - 7.0, btn_rect.top() + 8.0);
            ui.painter().circle_filled(bc, 9.5, palette.accent);
            ui.painter().text(
                bc,
                Align2::CENTER_CENTER,
                total_qty.to_string(),
                FontId::proportional(10.5),
                Color32::WHITE,
            );
        }
        if resp.clicked() {
            match *ic {
                Icon::Cart => state.open_overlay(Overlay::Cart),
                Icon::Brush => state.open_overlay(Overlay::ThemeOptions),
                Icon::Settings => state.open_overlay(Overlay::Profile(ProfileTab::Account)),
                _ => {}
            }
        }
    }
}

pub fn render_home(ui: &mut Ui, state: &mut AppState, loader: &mut ImageLoader, palette: &Palette) {
    let s = tr(state.data.selected_language);
    let full_rect = ui.available_rect_before_wrap();
    let width = full_rect.width();

    // Background prefetch active category images so scrolling feels instant.
    let products = state.filtered_products();
    if !state.prefetched_categories.contains(&state.data.selected_category) {
        state.prefetched_categories.push(state.data.selected_category);
        for p in products.iter().take(10) {
            let url = query_url(p.image_query, palette.is_dark);
            loader.prefetch(&url, 480);
        }
    }

    // Main scroll area containing banner + cards
    let scroll_out = ScrollArea::vertical()
        .id_salt("home_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // SearchBanner with theme image carousel
            render_search_banner(ui, state, loader, palette, s.search);
            ui.add_space(12.0);

            // Live search results quick strip
            if !state.search_query.trim().is_empty() && products.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(40.0);
                    ui.label(
                        RichText::new("No matching products found")
                            .size(16.0)
                            .color(palette.text_muted),
                    );
                });
            }

            let card_w = (width - 32.0).min(410.0);
            for product in products {
                ui.vertical_centered(|ui| {
                    render_product_card(ui, state, loader, palette, product, card_w);
                });
                ui.add_space(18.0);
            }

            // Clearance for floating category sheet / bottom bar
            ui.add_space(if state.data.show_categories { 230.0 } else { 100.0 });
        });

    // Scroll auto-hide for bottom bar
    let cur_y = scroll_out.state.clamped_offset().y;
    let diff = cur_y - state.last_home_scroll_y;
    if cur_y <= 12.0 {
        state.bottom_bar_visible = true;
    } else if diff > 10.0 {
        state.bottom_bar_visible = false;
    } else if diff < -12.0 {
        state.bottom_bar_visible = true;
    }
    state.last_home_scroll_y = cur_y;

    // Floating CategoryFilter bottom sheet (extends flush beneath bottom bar so nothing peeks through)
    if state.data.show_categories {
        let sheet_h = if state.bottom_bar_visible { 196.0 } else { 120.0 };
        let sheet_rect = Rect::from_min_max(
            pos2(full_rect.left(), full_rect.bottom() - sheet_h),
            full_rect.max,
        );
        ui.painter().rect_filled(
            sheet_rect,
            CornerRadius { nw: 24, ne: 24, sw: 0, se: 0 },
            palette.surface,
        );
        ui.painter().rect_stroke(
            sheet_rect,
            CornerRadius { nw: 24, ne: 24, sw: 0, se: 0 },
            Stroke::new(1.0, palette.border),
            egui::StrokeKind::Inside,
        );
        let handle = Rect::from_center_size(pos2(sheet_rect.center().x, sheet_rect.top() + 10.0), vec2(38.0, 4.0));
        ui.painter().rect_filled(handle, CornerRadius::same(2), Color32::from_gray(200));

        let bottom_pad = if state.bottom_bar_visible { 84.0 } else { 14.0 };
        let inner = Rect::from_min_max(
            pos2(sheet_rect.left() + 16.0, sheet_rect.top() + 20.0),
            pos2(sheet_rect.right() - 16.0, sheet_rect.bottom() - bottom_pad),
        );
        let mut sheet_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(inner)
                .layout(egui::Layout::top_down(egui::Align::LEFT)),
        );
        sheet_ui.label(RichText::new(s.categories).size(16.0).strong().color(palette.text));
        sheet_ui.add_space(6.0);
        ScrollArea::horizontal()
            .id_salt("cat_chips")
            .show(&mut sheet_ui, |ui| {
                ui.horizontal(|ui| {
                    for cat in FilterCategory::ALL {
                        let selected = state.data.selected_category == cat;
                        let fill = if selected {
                            palette.accent
                        } else if palette.is_dark {
                            Color32::from_rgb(52, 52, 52)
                        } else {
                            Color32::from_rgb(242, 242, 242)
                        };
                        let fg = if selected || palette.is_dark {
                            Color32::WHITE
                        } else {
                            Color32::from_rgb(51, 51, 51)
                        };
                        let resp = ui.add(
                            egui::Button::new(RichText::new(cat.label()).size(12.5).color(fg))
                                .fill(fill)
                                .corner_radius(18.0)
                                .min_size(vec2(72.0, 32.0)),
                        );
                        if resp.clicked() {
                            state.data.selected_category = cat;
                            state.data.show_categories = false;
                            state.persist();
                        }
                    }
                });
            });
    }

    // Dynamic Category toggle FAB (positioned cleanly ABOVE sheet when open — zero overlap!)
    let fab_y = if state.data.show_categories {
        full_rect.bottom() - if state.bottom_bar_visible { 228.0 } else { 158.0 }
    } else {
        full_rect.bottom() - if state.bottom_bar_visible { 112.0 } else { 42.0 }
    };
    let fab_center = pos2(full_rect.left() + 38.0, fab_y);
    let fab_rect = Rect::from_center_size(fab_center, vec2(46.0, 46.0));
    let fab_resp = ui.interact(fab_rect, ui.scope_id().with("cat_fab"), Sense::click());
    ui.painter().circle_filled(fab_center, 23.0, Color32::from_rgba_unmultiplied(0, 0, 0, 165));
    if state.data.show_categories {
        ui.painter().circle_stroke(fab_center, 23.0, Stroke::new(2.0, palette.accent));
    }
    paint_icon(
        ui.painter(),
        Icon::Menu,
        fab_center,
        22.0,
        if state.data.show_categories { palette.accent } else { Color32::WHITE },
    );
    if fab_resp.clicked() {
        state.data.show_categories = !state.data.show_categories;
        state.persist();
    }
}

fn render_search_banner(
    ui: &mut Ui,
    state: &mut AppState,
    loader: &mut ImageLoader,
    palette: &Palette,
    search_hint: &str,
) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 152.0), Sense::hover());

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

    paint_cached_image(
        ui,
        loader,
        &banner_url,
        rect,
        0.0,
        palette.banner_alpha,
        640,
        Color32::from_rgb(26, 26, 26),
    );
    paint_vertical_gradient(
        ui.painter(),
        rect,
        Color32::from_rgba_unmultiplied(0, 0, 0, 85),
        Color32::from_rgba_unmultiplied(0, 0, 0, 130),
    );

    // Carousel prev/next dots
    let count = palette.def.banner_queries.len();
    for i in 0..count {
        let active = (state.banner_index % count) == i;
        let dx = rect.center().x + ((i as f32) - (count as f32 - 1.0) * 0.5) * 14.0;
        let dot_rect = Rect::from_center_size(pos2(dx, rect.bottom() - 14.0), vec2(12.0, 12.0));
        let dr = ui.interact(dot_rect, ui.scope_id().with(("bdot", i)), Sense::click());
        ui.painter().circle_filled(
            pos2(dx, rect.bottom() - 14.0),
            if active { 4.2 } else { 3.0 },
            if active { palette.accent } else { Color32::from_rgba_unmultiplied(255, 255, 255, 160) },
        );
        if dr.clicked() {
            state.banner_index = i;
        }
    }

    // Banner title
    let heading = category_banner_title(state.data.selected_category);
    ui.painter().text(
        pos2(rect.center().x, rect.top() + 44.0),
        Align2::CENTER_CENTER,
        heading,
        FontId::proportional(23.0),
        Color32::WHITE,
    );

    // Search bar pill
    let bar_w = (width - 42.0).min(400.0);
    let bar_rect = Rect::from_center_size(pos2(rect.center().x, rect.top() + 98.0), vec2(bar_w, 48.0));
    ui.painter().rect_filled(bar_rect, CornerRadius::same(24), palette.surface);
    ui.painter().rect_stroke(bar_rect, CornerRadius::same(24), Stroke::new(1.0, palette.border), egui::StrokeKind::Inside);

    let input_rect = Rect::from_min_max(
        pos2(bar_rect.left() + 20.0, bar_rect.center().y - 11.0),
        pos2(bar_rect.right() - 82.0, bar_rect.center().y + 11.0),
    );
    let mut input_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(input_rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    input_ui.add(
        egui::TextEdit::singleline(&mut state.search_query)
            .frame(egui::Frame::NONE)
            .font(FontId::proportional(15.0))
            .hint_text(search_hint)
            .text_color(palette.text)
            .desired_width(input_rect.width()),
    );

    // Clear button or AI Visual Search button
    if !state.search_query.is_empty() {
        let cr = Rect::from_center_size(pos2(bar_rect.right() - 26.0, bar_rect.center().y), vec2(32.0, 32.0));
        let resp = ui.interact(cr, ui.scope_id().with("srch_clr"), Sense::click());
        paint_icon(ui.painter(), Icon::Close, cr.center(), 18.0, palette.text_muted);
        if resp.clicked() {
            state.search_query.clear();
        }
    } else {
        let cam_r = Rect::from_center_size(pos2(bar_rect.right() - 56.0, bar_rect.center().y), vec2(30.0, 30.0));
        let cam_resp = ui.interact(cam_r, ui.scope_id().with("srch_cam"), Sense::click());
        if cam_resp.hovered() {
            ui.painter().circle_filled(cam_r.center(), 15.0, palette.accent_tint10);
        }
        paint_icon(ui.painter(), Icon::Camera, cam_r.center(), 17.0, palette.text_muted);
        if cam_resp.clicked() {
            state.open_overlay(Overlay::VisualSearch);
        }

        let sp_r = Rect::from_center_size(pos2(bar_rect.right() - 24.0, bar_rect.center().y), vec2(32.0, 32.0));
        let sp_resp = ui.interact(sp_r, ui.scope_id().with("srch_ai"), Sense::click());
        paint_icon(ui.painter(), Icon::Search, sp_r.center(), 20.0, palette.accent);
        paint_icon(ui.painter(), Icon::Sparkles, pos2(sp_r.right() - 4.0, sp_r.top() + 5.0), 11.0, palette.accent);
        if sp_resp.clicked() {
            state.open_overlay(Overlay::VisualSearch);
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
) {
    let is_expanded = state.expanded_ai_product == Some(product.id);
    let in_cart = state.is_in_cart(product.id);
    let (rect, resp) = ui.allocate_exact_size(vec2(card_w, 332.0), Sense::click());
    let img_url = query_url(product.image_query, palette.is_dark);

    paint_cached_image(
        ui,
        loader,
        &img_url,
        rect,
        20.0,
        255,
        480,
        Color32::from_rgb(38, 38, 38),
    );

    if state.data.selected_ui == UiStyle::Pro {
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(20),
            Stroke::new(1.5, alpha(palette.accent, 110)),
            egui::StrokeKind::Inside,
        );
    } else {
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(20),
            Stroke::new(1.0, palette.border),
            egui::StrokeKind::Inside,
        );
    }

    // Bottom translucent overlay
    let ov_rect = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 88.0), rect.max);
    let ov_bg = if palette.is_dark {
        Color32::from_rgba_unmultiplied(0, 0, 0, 198)
    } else {
        Color32::from_rgba_unmultiplied(0, 0, 0, 168)
    };
    ui.painter().rect_filled(
        ov_rect,
        CornerRadius { nw: 0, ne: 0, sw: 20, se: 20 },
        ov_bg,
    );

    ui.painter().text(
        pos2(ov_rect.left() + 16.0, ov_rect.top() + 24.0),
        Align2::LEFT_CENTER,
        product.name,
        FontId::proportional(19.0),
        Color32::WHITE,
    );

    let price_label = if product.discount_percent() > 0 {
        format!("₹{} ({}% off)", product.discounted_price(), product.discount_percent())
    } else {
        format!("₹{}", product.price)
    };
    ui.painter().text(
        pos2(ov_rect.left() + 16.0, ov_rect.top() + 58.0),
        Align2::LEFT_CENTER,
        price_label,
        FontId::proportional(15.5),
        Color32::from_rgba_unmultiplied(255, 255, 255, 235),
    );

    // Action buttons inside card overlay (Sparkles AI + Cart toggle)
    let ai_rect = Rect::from_center_size(pos2(ov_rect.right() - 78.0, ov_rect.top() + 56.0), vec2(40.0, 40.0));
    let cart_rect = Rect::from_center_size(pos2(ov_rect.right() - 30.0, ov_rect.top() + 56.0), vec2(40.0, 40.0));

    let ai_resp = ui.interact(ai_rect, ui.scope_id().with(("pc_ai", product.id)), Sense::click());
    let cart_resp = ui.interact(cart_rect, ui.scope_id().with(("pc_cart", product.id)), Sense::click());

    ui.painter().circle_filled(
        ai_rect.center(),
        20.0,
        if is_expanded { palette.accent } else { Color32::from_rgba_unmultiplied(255, 255, 255, 55) },
    );
    paint_icon(ui.painter(), Icon::Sparkles, ai_rect.center(), 21.0, Color32::WHITE);

    ui.painter().circle_filled(
        cart_rect.center(),
        20.0,
        if in_cart {
            Color32::from_rgba_unmultiplied(76, 175, 80, 225)
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 55)
        },
    );
    paint_icon(
        ui.painter(),
        if in_cart { Icon::Check } else { Icon::Cart },
        cart_rect.center(),
        21.0,
        Color32::WHITE,
    );

    if ai_resp.clicked() {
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
        state.toggle_cart_product(product);
    } else if resp.clicked() {
        state.open_overlay(Overlay::ProductDetails(product.id));
    }

    // Inline AI assistant drawer
    if is_expanded {
        ui.add_space(6.0);
        egui::Frame::new()
            .fill(palette.surface)
            .corner_radius(16.0)
            .stroke(Stroke::new(1.0, palette.border))
            .inner_margin(12.0)
            .show(ui, |ui| {
                ui.set_width((card_w - 24.0).max(200.0));
                ScrollArea::vertical()
                    .id_salt(("ai_chat", product.id))
                    .max_height(180.0)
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
                            egui::Frame::new()
                                .fill(bg)
                                .corner_radius(10.0)
                                .inner_margin(10.0)
                                .show(ui, |ui| {
                                    render_formatted_text(ui, &msg.text, palette.text);
                                });
                            ui.add_space(6.0);
                        }
                    });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let resp_in = ui.add(
                        egui::TextEdit::singleline(&mut state.product_chat_input)
                            .hint_text("Ask about this product...")
                            .desired_width((card_w - 84.0).max(120.0))
                            .text_color(palette.text),
                    );
                    let send_clicked = icon_button(ui, Icon::Send, 36.0, palette.accent, Color32::WHITE).clicked();
                    if (send_clicked || (resp_in.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))))
                        && !state.product_chat_input.trim().is_empty()
                    {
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
    if !state.bottom_bar_visible {
        return;
    }
    let s = tr(state.data.selected_language);
    let is_dark_bar = palette.is_dark || matches!(state.active_tab, AppTab::QuakePlus | AppTab::Qwik);
    let bar_w = (full_rect.width() - 36.0).min(420.0);
    let bar_rect = Rect::from_center_size(
        pos2(full_rect.center().x, full_rect.bottom() - 44.0),
        vec2(bar_w, 60.0),
    );
    let bg = if is_dark_bar {
        Color32::from_rgba_unmultiplied(20, 20, 24, 250)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 252)
    };
    let bc = if is_dark_bar {
        Color32::from_rgba_unmultiplied(255, 255, 255, 42)
    } else {
        Color32::from_rgba_unmultiplied(0, 0, 0, 30)
    };
    ui.painter().rect_filled(bar_rect, CornerRadius::same(22), bg);
    ui.painter().rect_stroke(bar_rect, CornerRadius::same(22), Stroke::new(1.0, bc), egui::StrokeKind::Inside);

    let tabs = [
        (AppTab::Home, s.home, Icon::Home, None),
        (AppTab::QuakePlus, s.quake_plus, Icon::Rocket, None),
        (AppTab::Qwik, s.qwik, Icon::Flash, Some(Color32::from_rgb(139, 92, 246))),
    ];
    let slot_w = bar_w / 3.0;
    for (i, (tab, label, icon, forced_accent)) in tabs.into_iter().enumerate() {
        let active = state.active_tab == tab;
        let slot_rect = Rect::from_min_size(
            pos2(bar_rect.left() + (i as f32) * slot_w + 8.0, bar_rect.top() + 9.0),
            vec2(slot_w - 16.0, 42.0),
        );
        let resp = ui.interact(slot_rect, ui.scope_id().with(("nav", i)), Sense::click());
        let active_color = forced_accent.unwrap_or(palette.accent);
        let fg = if active {
            active_color
        } else if is_dark_bar {
            Color32::from_rgba_unmultiplied(255, 255, 255, 145)
        } else {
            Color32::from_rgba_unmultiplied(0, 0, 0, 130)
        };
        if active {
            let pill_bg = if is_dark_bar {
                Color32::from_rgba_unmultiplied(255, 255, 255, 28)
            } else {
                Color32::from_rgba_unmultiplied(0, 0, 0, 14)
            };
            ui.painter().rect_filled(slot_rect, CornerRadius::same(16), pill_bg);
            let galley = ui.painter().layout_no_wrap(label.to_owned(), FontId::proportional(13.5), fg);
            let total = 20.0 + 7.0 + galley.size().x;
            let sx = slot_rect.center().x - total * 0.5;
            paint_icon(ui.painter(), icon, pos2(sx + 10.0, slot_rect.center().y), 20.0, fg);
            ui.painter().galley(pos2(sx + 27.0, slot_rect.center().y - galley.size().y * 0.5), galley, fg);
        } else {
            paint_icon(ui.painter(), icon, slot_rect.center(), 21.0, fg);
        }
        if resp.clicked() {
            state.active_tab = tab;
        }
    }
}
