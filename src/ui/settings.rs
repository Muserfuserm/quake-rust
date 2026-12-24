use egui::{Align2, Color32, CornerRadius, FontId, RichText, ScrollArea, Sense, Stroke, Ui, pos2, vec2};

use crate::ai_service::{ai_theme_image_url, match_product_by_description, suggest_ai_theme_hex};
use crate::data::{AiThemeConfig, AnimationStyle, DesignId, Language, UiStyle};
use crate::formatters::format_inr;
use crate::i18n::tr;
use crate::image_loader::{ImageLoader, query_url};
use crate::state::{AppState, Overlay};
use crate::theme::{Palette, THEMES, alpha};
use crate::ui::icons::{Icon, paint_icon};
use crate::ui::widgets::{card_frame, paint_cached_image, pill_button, screen_header};

pub fn render_theme_options(ui: &mut Ui, state: &mut AppState, palette: &Palette) {
    let t = tr(state.data.selected_language);
    let rect = ui.available_rect_before_wrap();
    ui.painter().rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(0, 0, 0, 150));

    let sheet_h = (rect.height() * 0.72).min(560.0);
    let sheet_rect = egui::Rect::from_min_max(pos2(rect.left(), rect.bottom() - sheet_h), rect.max);
    ui.painter().rect_filled(
        sheet_rect,
        CornerRadius { nw: 24, ne: 24, sw: 0, se: 0 },
        palette.surface,
    );

    ui.scope_builder(egui::UiBuilder::new().max_rect(sheet_rect.shrink(18.0)), |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(t.choose_theme).size(20.0).strong().color(palette.text_strong));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (cr, resp) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::click());
                ui.painter().circle_filled(cr.center(), 17.0, palette.surface_subtle);
                paint_icon(ui.painter(), Icon::Close, cr.center(), 16.0, palette.text);
                if resp.clicked() {
                    state.close_overlay();
                }
            });
        });

        ui.add_space(14.0);
        ScrollArea::vertical().show(ui, |ui| {
            // Appearance: Light / Dark
            section_label(ui, "Appearance", palette);
            ui.columns(2, |cols| {
                let dark = state.data.is_dark_theme;
                if option_card(&mut cols[0], "Light Mode", Icon::Sun, !dark, palette).clicked() {
                    state.data.is_dark_theme = false;
                    state.persist();
                }
                if option_card(&mut cols[1], "Dark Mode", Icon::Moon, dark, palette).clicked() {
                    state.data.is_dark_theme = true;
                    state.persist();
                }
            });

            ui.add_space(14.0);
            // Quick Design: Farm / Space
            section_label(ui, "Quick Design", palette);
            ui.columns(2, |cols| {
                if option_card(&mut cols[0], "Farm", Icon::Leaf, state.data.selected_design == DesignId::Farm, palette).clicked() {
                    state.data.selected_design = DesignId::Farm;
                    state.persist();
                }
                if option_card(&mut cols[1], "Space", Icon::Rocket, state.data.selected_design == DesignId::Space, palette).clicked() {
                    state.data.selected_design = DesignId::Space;
                    state.data.is_dark_theme = true;
                    state.persist();
                }
            });

            ui.add_space(14.0);
            // UI Style (persisted & wired into card borders!)
            section_label(ui, "UI Style", palette);
            ui.columns(2, |cols| {
                if option_card(&mut cols[0], "Clean", Icon::Layers, state.data.selected_ui == UiStyle::Clean, palette).clicked() {
                    state.data.selected_ui = UiStyle::Clean;
                    state.persist();
                }
                if option_card(&mut cols[1], "Pro", Icon::Diamond, state.data.selected_ui == UiStyle::Pro, palette).clicked() {
                    state.data.selected_ui = UiStyle::Pro;
                    state.persist();
                }
            });

            ui.add_space(14.0);
            // Animation Style (persisted & wired into Quake+ hero Aurora pulse!)
            section_label(ui, "Animation", palette);
            ui.columns(2, |cols| {
                if option_card(&mut cols[0], "Default", Icon::Pulse, state.data.selected_animation == AnimationStyle::Default, palette).clicked() {
                    state.data.selected_animation = AnimationStyle::Default;
                    state.persist();
                }
                if option_card(&mut cols[1], "Aurora", Icon::Sparkles, state.data.selected_animation == AnimationStyle::Aurora, palette).clicked() {
                    state.data.selected_animation = AnimationStyle::Aurora;
                    state.persist();
                }
            });

            ui.add_space(18.0);
            if pill_button(
                ui,
                ui.available_width(),
                48.0,
                palette.accent,
                Color32::WHITE,
                None,
                Some(Icon::Brush),
                t.browse_themes,
                24.0,
            )
            .clicked()
            {
                state.open_overlay(Overlay::ThemeGallery);
            }
            ui.add_space(10.0);
        });
    });
}

fn section_label(ui: &mut Ui, text: &str, palette: &Palette) {
    ui.label(RichText::new(text).size(12.0).strong().color(palette.text_muted));
    ui.add_space(6.0);
}

fn option_card(ui: &mut Ui, label: &str, icon: Icon, active: bool, palette: &Palette) -> egui::Response {
    let fill = if active { palette.accent_tint20 } else { palette.surface_subtle };
    let border = if active { palette.accent } else { palette.border };
    let fg = if active { palette.accent } else { palette.text };
    pill_button(ui, ui.available_width(), 44.0, fill, fg, Some(border), Some(icon), label, 12.0)
}

pub fn render_theme_gallery(ui: &mut Ui, state: &mut AppState, loader: &mut ImageLoader, palette: &Palette) {
    if !state.prefetched_themes {
        state.prefetched_themes = true;
        for def in THEMES {
            loader.prefetch(&query_url(def.image_query, def.requires_dark), 420);
        }
    }

    let rect = ui.available_rect_before_wrap();
    ui.painter().rect_filled(rect, 0.0, palette.bg);
    let (back, _) = screen_header(ui, "Theme Gallery", palette.surface, palette.text_strong, Some(palette.border), None);
    if back {
        state.close_overlay();
        return;
    }

    ScrollArea::vertical().show(ui, |ui| {
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(14, 12))
            .show(ui, |ui| {
                for def in THEMES {
                    let active = state.data.selected_design == def.id;
                    let (cr, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 112.0), Sense::click());
                    let img_url = if def.id == DesignId::Ai {
                        state
                            .data
                            .ai_theme
                            .as_ref()
                            .map(|a| a.image_url.clone())
                            .unwrap_or_else(|| query_url(def.image_query, false))
                    } else {
                        query_url(def.image_query, def.requires_dark)
                    };
                    paint_cached_image(ui, loader, &img_url, cr, 16.0, 255, 420, alpha(def.accent, 65));
                    // Dark scrim for readable text
                    ui.painter().rect_filled(cr, 16.0, Color32::from_rgba_unmultiplied(0, 0, 0, 125));
                    if active {
                        ui.painter().rect_stroke(cr, 16.0, Stroke::new(2.5, def.accent), egui::StrokeKind::Inside);
                    }
                    ui.painter().text(
                        pos2(cr.left() + 16.0, cr.center().y - 10.0),
                        Align2::LEFT_CENTER,
                        def.name,
                        FontId::proportional(20.0),
                        Color32::WHITE,
                    );
                    ui.painter().text(
                        pos2(cr.left() + 16.0, cr.center().y + 14.0),
                        Align2::LEFT_CENTER,
                        def.description,
                        FontId::proportional(12.0),
                        Color32::from_rgba_unmultiplied(255, 255, 255, 215),
                    );
                    // Accent swatch pill / check
                    let dot_c = pos2(cr.right() - 28.0, cr.center().y);
                    ui.painter().circle_filled(dot_c, 15.0, def.accent);
                    if active {
                        paint_icon(ui.painter(), Icon::Check, dot_c, 16.0, Color32::WHITE);
                    } else if def.id == DesignId::Ai {
                        paint_icon(ui.painter(), Icon::Sparkles, dot_c, 16.0, Color32::WHITE);
                    }
                    if resp.clicked() {
                        if def.id == DesignId::Ai {
                            state.open_overlay(Overlay::AiTheme);
                        } else {
                            state.data.selected_design = def.id;
                            if def.requires_dark {
                                state.data.is_dark_theme = true;
                            }
                            state.persist();
                            state.show_toast("Theme Applied", format!("{} theme is now active.", def.name), false);
                            state.overlay = Overlay::None;
                        }
                    }
                    ui.add_space(10.0);
                }
            });
    });
}

pub fn render_ai_theme_modal(ui: &mut Ui, state: &mut AppState, palette: &Palette) {
    let rect = ui.available_rect_before_wrap();
    ui.painter().rect_filled(rect, 0.0, palette.bg);
    let (back, _) = screen_header(ui, "AI Theme Studio", palette.surface, palette.text_strong, Some(palette.border), None);
    if back {
        state.close_overlay();
        return;
    }

    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(18, 18))
        .show(ui, |ui| {
            ui.label(RichText::new("Describe your dream vibe").size(18.0).strong().color(palette.text_strong));
            ui.label(RichText::new("e.g., \"Sakura pastel blossom\", \"Deep emerald jungle\", \"Golden luxury marble\"").size(12.0).color(palette.text_muted));
            ui.add_space(12.0);
            ui.add(
                egui::TextEdit::multiline(&mut state.ai_theme_prompt)
                    .desired_rows(3)
                    .hint_text("Describe colors, mood, landscape...")
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(12.0);
            let preview_hex = suggest_ai_theme_hex(&state.ai_theme_prompt);
            let preview_col = crate::theme::parse_hex_color(preview_hex).unwrap_or(palette.accent);
            ui.horizontal(|ui| {
                let (sr, _) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::hover());
                ui.painter().circle_filled(sr.center(), 14.0, preview_col);
                ui.label(RichText::new(format!("Suggested accent: {preview_hex}")).size(13.0).strong().color(palette.text_strong));
            });
            ui.add_space(20.0);
            if pill_button(ui, ui.available_width(), 48.0, preview_col, Color32::WHITE, None, Some(Icon::Sparkles), "Generate & Apply Theme", 24.0).clicked() {
                let prompt = if state.ai_theme_prompt.trim().is_empty() {
                    "abstract cosmic neon waves".to_owned()
                } else {
                    state.ai_theme_prompt.trim().to_owned()
                };
                state.data.ai_theme = Some(AiThemeConfig {
                    color_hex: preview_hex.to_owned(),
                    image_url: ai_theme_image_url(&prompt),
                    prompt,
                });
                state.data.selected_design = DesignId::Ai;
                state.persist();
                state.show_toast("AI Theme Ready", format!("Applied custom {preview_hex} theme."), false);
                state.overlay = Overlay::None;
            }
        });
}

pub fn render_visual_search_modal(ui: &mut Ui, state: &mut AppState, loader: &mut ImageLoader, palette: &Palette) {
    let rect = ui.available_rect_before_wrap();
    ui.painter().rect_filled(rect, 0.0, palette.bg);
    let (back, _) = screen_header(ui, "Visual Product Search", palette.surface, palette.text_strong, Some(palette.border), None);
    if back {
        state.close_overlay();
        return;
    }

    ScrollArea::vertical().show(ui, |ui| {
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(16, 14))
            .show(ui, |ui| {
                ui.label(RichText::new("Describe the item you see").size(16.0).strong().color(palette.text_strong));
                ui.label(
                    RichText::new("Matches across all 211 catalog items by name, origin, category, and description (no hardcoded fallback).")
                        .size(12.0)
                        .color(palette.text_muted),
                );
                ui.add_space(10.0);
                ui.add(
                    egui::TextEdit::singleline(&mut state.visual_search_input)
                        .hint_text("e.g., yellow sour lemon, japanese honey, truffle...")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(14.0);

                let matches = match_product_by_description(&state.visual_search_input);
                if state.visual_search_input.trim().is_empty() {
                    ui.label(RichText::new("Quick try:").size(12.0).color(palette.text_muted));
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        for hint in ["lemon", "honey", "saffron", "matcha", "truffle", "apple"] {
                            if pill_button(ui, 82.0, 32.0, palette.accent_tint10, palette.accent, Some(palette.accent), None, hint, 16.0).clicked() {
                                state.visual_search_input = hint.to_owned();
                            }
                        }
                    });
                } else if matches.is_empty() {
                    ui.label(RichText::new("No matching products found. Try broader keywords.").size(13.0).color(palette.text_muted));
                } else {
                    for p in matches {
                        let resp = card_frame(palette, state.data.selected_ui, palette.surface, 14)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    let (ir, _) = ui.allocate_exact_size(vec2(56.0, 56.0), Sense::hover());
                                    paint_cached_image(ui, loader, &query_url(p.image_query, false), ir, 10.0, 255, 180, palette.surface_subtle);
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(p.name).size(14.0).strong().color(palette.text_strong));
                                        ui.label(RichText::new(format!("{} • {}", p.origin, p.category.label())).size(11.0).color(palette.text_muted));
                                        ui.label(RichText::new(format_inr(p.discounted_price())).size(13.0).strong().color(palette.accent));
                                    });
                                });
                            })
                            .response
                            .interact(Sense::click());
                        if resp.clicked() {
                            state.open_overlay(Overlay::ProductDetails(p.id));
                        }
                        ui.add_space(8.0);
                    }
                }
            });
    });
}

pub fn render_language_screen(ui: &mut Ui, state: &mut AppState, palette: &Palette) {
    let t = tr(state.data.selected_language);
    let rect = ui.available_rect_before_wrap();
    ui.painter().rect_filled(rect, 0.0, palette.bg);
    let (back, _) = screen_header(ui, t.language_settings, palette.surface, palette.text_strong, Some(palette.border), None);
    if back {
        state.close_overlay();
        return;
    }

    ScrollArea::vertical().show(ui, |ui| {
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(16, 12))
            .show(ui, |ui| {
                for lang in Language::ALL {
                    let selected = state.data.selected_language == lang;
                    let resp = card_frame(
                        palette,
                        state.data.selected_ui,
                        if selected { palette.accent_tint10 } else { palette.surface },
                        14,
                    )
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(RichText::new(lang.label()).size(16.0).strong().color(if selected { palette.accent } else { palette.text_strong }));
                                ui.label(RichText::new(lang.region()).size(12.0).color(palette.text_muted));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if selected {
                                    let (ir, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
                                    ui.painter().circle_filled(ir.center(), 13.0, palette.accent);
                                    paint_icon(ui.painter(), Icon::Check, ir.center(), 14.0, Color32::WHITE);
                                }
                            });
                        });
                    })
                    .response
                    .interact(Sense::click());
                    if resp.clicked() {
                        state.data.selected_language = lang;
                        state.persist();
                        state.show_toast("Language Updated", format!("Switched to {}.", lang.label()), false);
                    }
                    ui.add_space(8.0);
                }
            });
    });
}

pub fn render_notifications_screen(ui: &mut Ui, state: &mut AppState, palette: &Palette) {
    let t = tr(state.data.selected_language);
    let rect = ui.available_rect_before_wrap();
    ui.painter().rect_filled(rect, 0.0, palette.bg);
    let (back, _) = screen_header(ui, t.notifications, palette.surface, palette.text_strong, Some(palette.border), None);
    if back {
        state.close_overlay();
        return;
    }

    let mut changed = false;
    ScrollArea::vertical().show(ui, |ui| {
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(16, 12))
            .show(ui, |ui| {
                // Enforce locked security_alerts invariant in UI
                state.data.notifications.security_alerts = true;
                let n = &mut state.data.notifications;
                changed |= notif_row(ui, "Order Updates", "Live status from farm to doorstep", &mut n.orders, false, palette);
                changed |= notif_row(ui, "Qwik Balance Alerts", "Instant deposit & transfer receipts", &mut n.qwik_balance, false, palette);
                changed |= notif_row(ui, "Security Alerts", "Required — cannot be disabled", &mut n.security_alerts, true, palette);
                changed |= notif_row(ui, "Delivery Updates", "Driver ETA & slot reminders", &mut n.delivery_updates, false, palette);
                changed |= notif_row(ui, "Price Alerts", "Discounts on saved items", &mut n.price_alerts, false, palette);
                changed |= notif_row(ui, "Stock Alerts", "When rare items restock", &mut n.stock_alerts, false, palette);
                changed |= notif_row(ui, "New Products", "Fresh seasonal arrivals", &mut n.new_products, false, palette);
                changed |= notif_row(ui, "Promotions", "Weekend & festival sales", &mut n.promotions, false, palette);
                changed |= notif_row(ui, "Weekly Digest", "Nutrition & farm stories", &mut n.weekly_digest, false, palette);
                changed |= notif_row(ui, "Special Offers", "Exclusive Quake+ perks", &mut n.special_offers, false, palette);
            });
    });

    if changed {
        state.data.notifications.security_alerts = true;
        state.persist();
    }
}

fn notif_row(ui: &mut Ui, title: &str, desc: &str, val: &mut bool, locked: bool, palette: &Palette) -> bool {
    let mut toggled = false;
    egui::Frame::new()
        .fill(palette.surface)
        .corner_radius(14.0)
        .stroke(Stroke::new(1.0, palette.border))
        .inner_margin(14.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(title).size(14.0).strong().color(palette.text_strong));
                        if locked {
                            let (lr, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                            paint_icon(ui.painter(), Icon::Lock, lr.center(), 12.0, Color32::from_rgb(76, 175, 80));
                        }
                    });
                    ui.label(RichText::new(desc).size(11.0).color(palette.text_muted));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (sw_r, resp) = ui.allocate_exact_size(vec2(46.0, 26.0), if locked { Sense::hover() } else { Sense::click() });
                    let on = if locked { true } else { *val };
                    let track = if on {
                        if locked { Color32::from_rgb(76, 175, 80) } else { palette.accent }
                    } else {
                        palette.border
                    };
                    ui.painter().rect_filled(sw_r, 13.0, track);
                    let knob_x = if on { sw_r.right() - 13.0 } else { sw_r.left() + 13.0 };
                    ui.painter().circle_filled(pos2(knob_x, sw_r.center().y), 10.0, Color32::WHITE);
                    if !locked && resp.clicked() {
                        *val = !*val;
                        toggled = true;
                    }
                });
            });
        });
    ui.add_space(8.0);
    toggled
}
