use egui::{Align2, Color32, CornerRadius, FontId, Rect, RichText, ScrollArea, Sense, Stroke, Ui, pos2, vec2};

use crate::ai_service::{ai_theme_image_url, match_product_by_description, suggest_ai_theme_hex};
use crate::data::{AiThemeConfig, AnimationStyle, DesignId, Language, UiStyle};
use crate::formatters::format_inr;
use crate::i18n::tr;
use crate::image_loader::{ImageLoader, query_url};
use crate::platform::{HapticEvent, HapticStrength};
use crate::state::{AppState, Overlay};
use crate::theme::{Palette, THEMES};
use crate::ui::icons::{Icon, paint_icon};
use crate::ui::widgets::{bold_font, bold_text, paint_cached_image, safe_bottom, screen_header, toggle_switch};

/// Exact JS ThemeOptionsModal: CENTERED dialog card (radius 28, maxWidth 420) over dimmed backdrop!
pub fn render_theme_options(ui: &mut Ui, state: &mut AppState, loader: &mut ImageLoader, palette: &Palette) {
    let t = tr(state.data.selected_language);
    let full = ui.available_rect_before_wrap();
    let bg_resp = ui.interact(full, ui.scope_id().with("to_bg"), Sense::click());
    ui.painter().rect_filled(full, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(0, 0, 0, 128));

    let dlg_w = (full.width() - 32.0).min(420.0);
    let dlg_h = (full.height() * 0.90).min(860.0);
    let dlg_rect = Rect::from_center_size(full.center(), vec2(dlg_w, dlg_h));
    ui.painter().rect_filled(dlg_rect, CornerRadius::same(28), palette.surface);
    if bg_resp.clicked() && ui.input(|i| i.pointer.interact_pos().is_some_and(|p| !dlg_rect.contains(p))) {
        state.haptic(HapticEvent::Light);
        state.close_overlay();
        return;
    }

    ui.scope_builder(egui::UiBuilder::new().max_rect(dlg_rect.shrink(18.0)), |ui| {
        ui.horizontal(|ui| {
            ui.label(bold_text(t.choose_theme, 24.0, palette.text));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (cr, resp) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::click());
                ui.painter().circle_filled(
                    cr.center(),
                    19.0,
                    if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 26) } else { Color32::from_rgb(245, 245, 245) },
                );
                paint_icon(ui.painter(), Icon::Close, cr.center(), 20.0, palette.text);
                if resp.clicked() {
                    state.haptic(HapticEvent::Light);
                    state.close_overlay();
                }
            });
        });
        ui.add_space(12.0);

        let mut theme_scroll = ScrollArea::vertical().id_salt("theme_opts_scroll");
        if let Some(target_y) = state.details_pending_scroll_y.take() {
            theme_scroll = theme_scroll.vertical_scroll_offset(target_y.max(0.0));
        }
        theme_scroll.show(ui, |ui| {
            // Light / Dark big cards with 60x60 sun/moon circles
            let cw = ((ui.available_width() - 12.0) * 0.5).max(120.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(12.0, 0.0);
                let is_space = state.data.selected_design == DesignId::Space;
                if mode_big_card(
                    ui,
                    cw,
                    if palette.is_dark { Color32::from_rgb(51, 51, 51) } else { Color32::WHITE },
                    !palette.is_dark,
                    palette.accent,
                    if palette.is_dark { Color32::from_rgb(68, 68, 68) } else { Color32::from_rgb(248, 248, 248) },
                    Icon::Sun,
                    t.light_mode,
                    if is_space { crate::lang_packs::tx(state.data.selected_language, "Dark Mode Only") } else if !palette.is_dark { crate::lang_packs::tx(state.data.selected_language, "Currently Active") } else { crate::lang_packs::tx(state.data.selected_language, "Tap to Activate") },
                    palette.text,
                    palette.text_subtle,
                ) {
                    if is_space {
                        state.haptic(HapticEvent::Error);
                        state.show_toast("Theme Restriction", "Space theme is only available in dark mode.", true);
                    } else {
                        state.haptic(HapticEvent::Medium);
                        state.data.is_dark_theme = false;
                        state.persist();
                    }
                }
                if mode_big_card(
                    ui,
                    cw,
                    if palette.is_dark { Color32::from_rgb(26, 26, 26) } else { Color32::from_rgb(51, 51, 51) },
                    palette.is_dark,
                    palette.accent,
                    Color32::from_rgb(34, 34, 34),
                    Icon::Moon,
                    t.dark_mode,
                    if palette.is_dark { crate::lang_packs::tx(state.data.selected_language, "Currently Active") } else { crate::lang_packs::tx(state.data.selected_language, "Tap to Activate") },
                    Color32::WHITE,
                    Color32::from_rgb(153, 153, 153),
                ) {
                    state.haptic(HapticEvent::Medium);
                    state.data.is_dark_theme = true;
                    if state.data.selected_design == DesignId::Farm {
                        state.data.selected_design = DesignId::Space;
                    }
                    state.persist();
                }
            });
            ui.add_space(12.0);

            // Browse Themes pill button (self-aligned left)
            let br_resp = egui::Frame::new()
                .fill(if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 26) } else { Color32::from_rgb(245, 245, 245) })
                .corner_radius(16.0)
                .inner_margin(egui::Margin::symmetric(14, 8))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
                        ui.painter().circle_filled(ir.center(), 15.0, if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 26) } else { Color32::WHITE });
                        paint_icon(ui.painter(), Icon::Palette, ir.center(), 18.0, palette.text);
                        ui.label(bold_text(t.browse_themes, 15.0, palette.text));
                        let (cr, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                        paint_icon(ui.painter(), Icon::ChevronRight, cr.center(), 18.0, palette.text_muted);
                    });
                })
                .response
                .interact(Sense::click());
            if br_resp.clicked() {
                state.haptic(HapticEvent::Light);
                state.open_overlay(Overlay::ThemeGallery);
            }
            ui.add_space(12.0);

            // 2 side-by-side Farm & Space photo cards
            let quick = [&THEMES[1], &THEMES[2]]; // Farm, Space
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(12.0, 0.0);
                for def in quick {
                    let active = state.data.selected_design == def.id;
                    let card_h = (cw / 1.18).max(142.0);
                    let (cr, resp) = ui.allocate_exact_size(vec2(cw, card_h), Sense::click());
                    let img_h = card_h * 0.58;
                    paint_cached_image(ui, loader, &query_url(def.image_query, false), Rect::from_min_size(cr.min, vec2(cw, img_h)), 16.0, 255, 420, Color32::from_rgb(51, 51, 51));
                    let info_r = Rect::from_min_max(pos2(cr.left(), cr.top() + img_h - 14.0), cr.max);
                    ui.painter().rect_filled(info_r, CornerRadius { nw: 0, ne: 0, sw: 16, se: 16 }, if palette.is_dark { Color32::from_rgba_unmultiplied(0, 0, 0, 217) } else { Color32::from_rgba_unmultiplied(255, 255, 255, 235) });
                    ui.painter().text(pos2(info_r.center().x, info_r.top() + 24.0), Align2::CENTER_CENTER, def.name, bold_font(15.0), if active { def.accent } else { palette.text });
                    ui.painter().text(pos2(info_r.center().x, info_r.top() + 46.0), Align2::CENTER_CENTER, if def.id == DesignId::Farm { crate::lang_packs::tx(state.data.selected_language, "Natural & organic") } else { crate::lang_packs::tx(state.data.selected_language, "Cosmic elements") }, FontId::proportional(11.5), palette.text_subtle);
                    if active {
                        ui.painter().rect_stroke(cr, CornerRadius::same(16), Stroke::new(2.0, def.accent), egui::StrokeKind::Inside);
                    }
                    if resp.clicked() {
                        if def.id == DesignId::Space && !palette.is_dark {
                            state.haptic(HapticEvent::Error);
                            state.show_toast("Theme Restriction", "Space theme is only available in dark mode.", true);
                        } else {
                            state.haptic(HapticEvent::Strong);
                            state.data.selected_design = def.id;
                            if def.id == DesignId::Space {
                                state.data.is_dark_theme = true;
                            }
                            state.persist();
                        }
                    }
                }
            });
            ui.add_space(12.0);

            // Haptic Feedback section box (Off | Light | Medium | Strong) visible right on open!
            egui::Frame::new()
                .fill(if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 15) } else { Color32::from_rgb(245, 245, 245) })
                .corner_radius(20.0)
                .inner_margin(14.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
                        ui.painter().circle_filled(ir.center(), 13.0, palette.accent_tint20);
                        paint_icon(ui.painter(), Icon::Pulse, ir.center(), 15.0, palette.accent);
                        ui.label(bold_text(t.haptic_feedback, 17.0, palette.text));
                    });
                    ui.add_space(4.0);
                    ui.label(RichText::new(crate::lang_packs::tx(state.data.selected_language, "Tap a level to set and preview button vibration strength.")).size(11.5).color(palette.text_subtle));
                    ui.add_space(8.0);
                    let pw = ((ui.available_width() - 24.0) / 4.0).max(58.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
                        for strength in HapticStrength::ALL {
                            let active = state.data.haptic_strength == strength;
                            let (pr, resp) = ui.allocate_exact_size(vec2(pw, 38.0), Sense::click());
                            let fill = if active {
                                palette.accent
                            } else if palette.is_dark {
                                Color32::from_rgba_unmultiplied(0, 0, 0, 86)
                            } else {
                                Color32::WHITE
                            };
                            ui.painter().rect_filled(pr, CornerRadius::same(12), fill);
                            if !active {
                                ui.painter().rect_stroke(pr, CornerRadius::same(12), Stroke::new(1.0, palette.border), egui::StrokeKind::Inside);
                            }
                            ui.painter().text(
                                pr.center(),
                                Align2::CENTER_CENTER,
                                crate::lang_packs::tx(state.data.selected_language, strength.label()),
                                if active { bold_font(13.0) } else { FontId::proportional(13.0) },
                                if active { Color32::WHITE } else { palette.text },
                            );
                            if resp.clicked() {
                                state.data.haptic_strength = strength;
                                state.persist();
                                if strength != HapticStrength::Off {
                                    state.haptic(HapticEvent::Medium);
                                }
                            }
                        }
                    });
                });
            ui.add_space(12.0);

            // UI Style section box
            egui::Frame::new().fill(palette.surface_subtle).corner_radius(20.0).inner_margin(14.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(bold_text(t.ui_style, 18.0, palette.text));
                ui.add_space(10.0);
                let ow = ((ui.available_width() - 12.0) * 0.5).max(100.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = vec2(12.0, 0.0);
                    if style_opt_card(ui, ow, Icon::Layers, crate::lang_packs::tx(state.data.selected_language, "Clean"), crate::lang_packs::tx(state.data.selected_language, "Minimalist and focused design"), &[], state.data.selected_ui == UiStyle::Clean, palette) {
                        state.haptic(HapticEvent::Selection);
                        state.data.selected_ui = UiStyle::Clean;
                        state.persist();
                    }
                    if style_opt_card(ui, ow, Icon::Diamond, crate::lang_packs::tx(state.data.selected_language, "Pro"), crate::lang_packs::tx(state.data.selected_language, "Grids, tree view & extra strip"), &[], state.data.selected_ui == UiStyle::Pro, palette) {
                        state.haptic(HapticEvent::Selection);
                        state.data.selected_ui = UiStyle::Pro;
                        if state.data.layout_mode == crate::data::ProductLayoutMode::SingleList {
                            state.data.layout_mode = crate::data::ProductLayoutMode::Grid2;
                        }
                        state.persist();
                    }
                });
                if state.data.selected_ui == UiStyle::Pro {
                    ui.add_space(10.0);
                    let pro_resp = egui::Frame::new()
                        .fill(palette.accent_tint20)
                        .corner_radius(14.0)
                        .stroke(Stroke::new(1.2, palette.accent))
                        .inner_margin(egui::Margin::symmetric(14, 10))
                        .show(ui, |ui| {
                            ui.set_width((ui.available_width() - 28.0).max(120.0));
                            ui.horizontal(|ui| {
                                let (ir, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
                                ui.painter().circle_filled(ir.center(), 13.0, palette.accent);
                                paint_icon(ui.painter(), Icon::Diamond, ir.center(), 14.0, Color32::WHITE);
                                ui.vertical(|ui| {
                                    ui.label(bold_text("Pro Customisations", 13.5, palette.text_strong));
                                    ui.label(RichText::new(format!("Layout: {} • Configure grids & filter strip", state.data.layout_mode.label())).size(11.0).color(palette.text_subtle));
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let (cr, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                                    paint_icon(ui.painter(), Icon::ChevronRight, cr.center(), 18.0, palette.accent);
                                });
                            });
                        })
                        .response
                        .interact(Sense::click());
                    if pro_resp.clicked() {
                        state.haptic(HapticEvent::Medium);
                        state.open_overlay(Overlay::ProCustomisations);
                    }
                }
            });
            ui.add_space(12.0);

            // Card Customisation button (available in BOTH Clean and Pro!)
            let cc_resp = egui::Frame::new()
                .fill(if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 15) } else { Color32::from_rgb(245, 245, 245) })
                .corner_radius(20.0)
                .stroke(Stroke::new(1.0, palette.border))
                .inner_margin(14.0)
                .show(ui, |ui| {
                    ui.set_width((ui.available_width() - 28.0).max(120.0));
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
                        ui.painter().circle_filled(ir.center(), 15.0, palette.accent_tint20);
                        paint_icon(ui.painter(), Icon::Layers, ir.center(), 16.0, palette.accent);
                        ui.vertical(|ui| {
                            ui.label(bold_text("Card Customisation", 14.5, palette.text_strong));
                            ui.label(
                                RichText::new(format!(
                                    "{} / 20 fields on • Volume {} • Veg/Non-Veg {}",
                                    state.data.card_config.enabled_count(),
                                    if state.data.card_config.show_volume { "ON" } else { "OFF" },
                                    if state.data.card_config.show_veg_non_veg { "ON" } else { "OFF" },
                                ))
                                .size(11.0)
                                .color(palette.text_subtle),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let (cr, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                            paint_icon(ui.painter(), Icon::ChevronRight, cr.center(), 18.0, palette.accent);
                        });
                    });
                })
                .response
                .interact(Sense::click());
            if cc_resp.clicked() {
                state.haptic(HapticEvent::Medium);
                state.open_overlay(Overlay::CardCustomisation);
            }
            ui.add_space(14.0);

            // Animations section box with info blurb + bullet lists
            egui::Frame::new()
                .fill(if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 15) } else { Color32::from_rgb(245, 245, 245) })
                .corner_radius(20.0)
                .inner_margin(16.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(crate::lang_packs::tx(state.data.selected_language, "Choose your preferred theme design and UI style. The Farm theme offers a natural, organic feel while the Space theme provides a futuristic experience.")).size(12.5).color(palette.text_muted));
                    ui.add_space(14.0);
                    ui.label(bold_text(t.animations, 18.0, palette.text));
                    ui.add_space(10.0);
                    let ow = ((ui.available_width() - 12.0) * 0.5).max(100.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = vec2(12.0, 0.0);
                        if style_opt_card(
                            ui,
                            ow,
                            Icon::Flash,
                            crate::lang_packs::tx(state.data.selected_language, "Default"),
                            crate::lang_packs::tx(state.data.selected_language, "Instant, static, zero ambient"),
                            &[crate::lang_packs::tx(state.data.selected_language, "No ribbons or shimmer"), crate::lang_packs::tx(state.data.selected_language, "Classic snappy swaps")],
                            state.data.selected_animation == AnimationStyle::Default,
                            palette,
                        ) {
                            state.haptic(HapticEvent::Selection);
                            state.data.selected_animation = AnimationStyle::Default;
                            state.persist();
                        }
                        if style_opt_card(
                            ui,
                            ow,
                            Icon::Prism,
                            crate::lang_packs::tx(state.data.selected_language, "Aurora"),
                            crate::lang_packs::tx(state.data.selected_language, "1,000 ribbons, shimmers & springs"),
                            &[crate::lang_packs::tx(state.data.selected_language, "Sky waves & particles"), crate::lang_packs::tx(state.data.selected_language, "Elastic press & sheen")],
                            state.data.selected_animation == AnimationStyle::Aurora,
                            palette,
                        ) {
                            state.haptic(HapticEvent::Selection);
                            state.data.selected_animation = AnimationStyle::Aurora;
                            state.persist();
                        }
                    });
                    ui.add_space(12.0);
                    let active_n = state.data.aurora_config.active_count();
                    let total_n = crate::animations::AuroraConfig::total_count();
                    let btn_resp = egui::Frame::new()
                        .fill(if state.data.selected_animation == AnimationStyle::Aurora {
                            palette.accent_tint20
                        } else if palette.is_dark {
                            Color32::from_rgba_unmultiplied(255, 255, 255, 18)
                        } else {
                            Color32::WHITE
                        })
                        .corner_radius(14.0)
                        .stroke(Stroke::new(1.2, palette.accent))
                        .inner_margin(egui::Margin::symmetric(14, 11))
                        .show(ui, |ui| {
                            ui.set_width((ui.available_width() - 28.0).max(120.0));
                            ui.horizontal(|ui| {
                                let (ir, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
                                ui.painter().circle_filled(ir.center(), 13.0, palette.accent);
                                paint_icon(ui.painter(), Icon::Sparkles, ir.center(), 15.0, Color32::WHITE);
                                ui.vertical(|ui| {
                                    ui.label(bold_text(crate::lang_packs::tx(state.data.selected_language, "Customize Aurora Animations"), 13.5, palette.text));
                                    ui.label(
                                        RichText::new(format!("{active_n} / {total_n} creative Aurora animations enabled"))
                                            .size(11.0)
                                            .color(palette.text_subtle),
                                    );
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let (cr, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                                    paint_icon(ui.painter(), Icon::ChevronRight, cr.center(), 18.0, palette.accent);
                                });
                            });
                        })
                        .response
                        .interact(Sense::click());
                    if btn_resp.clicked() {
                        state.haptic(HapticEvent::Medium);
                        state.open_overlay(Overlay::AuroraSettings);
                    }
                });
            ui.add_space(12.0);

            // Sticky Product Bottom Bar toggle (ON by default in v3.3)
            egui::Frame::new()
                .fill(if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 15) } else { Color32::from_rgb(245, 245, 245) })
                .corner_radius(20.0)
                .inner_margin(14.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let row_w = ui.available_width();
                    let text_w = (row_w - 30.0 - 8.0 - 62.0).max(110.0);
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
                        ui.painter().circle_filled(ir.center(), 15.0, palette.accent_tint20);
                        paint_icon(ui.painter(), Icon::Cart, ir.center(), 16.0, palette.accent);
                        ui.allocate_ui(vec2(text_w, 36.0), |ui| {
                            ui.vertical(|ui| {
                                ui.set_width(text_w);
                                ui.label(bold_text("Sticky Product Bottom Bar", 14.5, palette.text_strong));
                                ui.add(
                                    egui::Label::new(
                                        RichText::new("Pin price & Add to Cart when scrolling long product pages")
                                            .size(11.0)
                                            .color(palette.text_subtle),
                                    )
                                    .wrap(),
                                );
                            });
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let sw = toggle_switch(
                                ui,
                                state.data.sticky_product_bar,
                                palette.accent,
                                if palette.is_dark { Color32::from_rgb(56, 56, 62) } else { Color32::from_rgb(214, 218, 224) },
                                true,
                            );
                            if sw.clicked() {
                                state.haptic(HapticEvent::Selection);
                                state.data.sticky_product_bar = !state.data.sticky_product_bar;
                                state.persist();
                            }
                        });
                    });
                });
            ui.add_space(12.0);

            // Scroll Speed Slider card (controls both touch drag/fling & wheel scrolling!)
            egui::Frame::new()
                .fill(if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 15) } else { Color32::from_rgb(245, 245, 245) })
                .corner_radius(20.0)
                .inner_margin(14.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let s_text_w = (ui.available_width() - 30.0 - 8.0 - 58.0).max(110.0);
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
                        ui.painter().circle_filled(ir.center(), 15.0, palette.accent_tint20);
                        paint_icon(ui.painter(), Icon::Flash, ir.center(), 16.0, palette.accent);
                        ui.allocate_ui(vec2(s_text_w, 36.0), |ui| {
                            ui.vertical(|ui| {
                                ui.set_width(s_text_w);
                                ui.label(bold_text("Scrolling Speed", 14.5, palette.text_strong));
                                ui.add(
                                    egui::Label::new(
                                        RichText::new("Adjust touch-drag, flick, and wheel scroll speed")
                                            .size(11.0)
                                            .color(palette.text_subtle),
                                    )
                                    .wrap(),
                                );
                            });
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            egui::Frame::new()
                                .fill(palette.accent_tint20)
                                .corner_radius(10.0)
                                .inner_margin(egui::Margin::symmetric(8, 3))
                                .show(ui, |ui| {
                                    ui.label(bold_text(format!("{:.1}×", state.data.scroll_speed), 12.5, palette.accent));
                                });
                        });
                    });
                    ui.add_space(10.0);
                    let mut speed = state.data.scroll_speed.clamp(0.5, 4.0);
                    ui.spacing_mut().slider_width = (ui.available_width() - 12.0).max(120.0);
                    let sl = ui.add(
                        egui::Slider::new(&mut speed, 0.5..=4.0)
                            .step_by(0.1)
                            .show_value(false),
                    );
                    if sl.changed() {
                        state.data.scroll_speed = (speed * 10.0).round() / 10.0;
                    }
                    if sl.drag_stopped() {
                        state.haptic(HapticEvent::Selection);
                        state.persist();
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
                        for (lbl, val) in [("Normal 1.0×", 1.0f32), ("Fast 1.8×", 1.8), ("Swift 2.5×", 2.5), ("Turbo 3.5×", 3.5)] {
                            let active = (state.data.scroll_speed - val).abs() < 0.08;
                            let fill = if active { palette.accent } else if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 20) } else { Color32::WHITE };
                            let fg = if active { Color32::WHITE } else { palette.text };
                            if ui.add(egui::Button::new(bold_text(lbl, 11.0, fg)).fill(fill).corner_radius(10.0).min_size(vec2(0.0, 28.0))).clicked() {
                                state.haptic(HapticEvent::Tick);
                                state.data.scroll_speed = val;
                                state.persist();
                            }
                        }
                    });
                });
            ui.add_space(12.0);

            // Clean Up Header (ON by default even in Clean mode!) & Persistent AI Pill toggle
            egui::Frame::new()
                .fill(if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 15) } else { Color32::from_rgb(245, 245, 245) })
                .corner_radius(20.0)
                .inner_margin(14.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if simple_toggle_row(
                        ui,
                        Icon::Layers,
                        "Collapse Banner on Scroll",
                        "Let \"Our New Collection\" scroll away and pin Search + Strip",
                        state.data.collapse_banner_on_scroll,
                        palette,
                    ) {
                        state.haptic(HapticEvent::Selection);
                        state.data.collapse_banner_on_scroll = !state.data.collapse_banner_on_scroll;
                        state.persist();
                    }
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(10.0);
                    if simple_toggle_row(
                        ui,
                        Icon::Sparkles,
                        "Persistent AI Pill",
                        "Always show the expandable AI Agent pill above the menu button",
                        state.data.show_ai_pill,
                        palette,
                    ) {
                        state.haptic(HapticEvent::Selection);
                        state.data.show_ai_pill = !state.data.show_ai_pill;
                        if !state.data.show_ai_pill {
                            state.ai_pill_expanded = false;
                        }
                        state.persist();
                    }
                });
            ui.add_space(8.0);
        });
    });
}

#[allow(clippy::too_many_arguments)]
fn mode_big_card(
    ui: &mut Ui,
    w: f32,
    bg: Color32,
    active: bool,
    accent: Color32,
    circle_bg: Color32,
    ic: Icon,
    title: &str,
    sub: &str,
    title_c: Color32,
    sub_c: Color32,
) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(w, 134.0), Sense::click());
    ui.painter().rect_filled(r, CornerRadius::same(20), bg);
    if active {
        ui.painter().rect_stroke(r, CornerRadius::same(20), Stroke::new(2.0, accent), egui::StrokeKind::Inside);
    }
    let cc = pos2(r.center().x, r.top() + 44.0);
    ui.painter().circle_filled(cc, 30.0, circle_bg);
    if active {
        ui.painter().circle_stroke(cc, 30.0, Stroke::new(2.0, accent));
    }
    paint_icon(ui.painter(), ic, cc, 28.0, if active { accent } else { Color32::from_rgb(130, 130, 130) });
    ui.painter().text(pos2(r.center().x, r.top() + 92.0), Align2::CENTER_CENTER, title, bold_font(15.5), title_c);
    ui.painter().text(pos2(r.center().x, r.top() + 114.0), Align2::CENTER_CENTER, sub, FontId::proportional(11.5), sub_c);
    resp.clicked()
}

#[allow(clippy::too_many_arguments)]
fn style_opt_card(
    ui: &mut Ui,
    w: f32,
    ic: Icon,
    label: &str,
    desc: &str,
    bullets: &[&str],
    active: bool,
    palette: &Palette,
) -> bool {
    let bg = if palette.is_dark { Color32::from_rgba_unmultiplied(0, 0, 0, 76) } else { Color32::WHITE };
    let resp = egui::Frame::new()
        .fill(bg)
        .corner_radius(16.0)
        .stroke(Stroke::new(2.0, if active { palette.accent } else { Color32::TRANSPARENT }))
        .inner_margin(14.0)
        .show(ui, |ui| {
            ui.set_width((w - 28.0).max(80.0));
            ui.vertical(|ui| {
                let (ir, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
                ui.painter().circle_filled(
                    ir.center(),
                    22.0,
                    if active { palette.accent_tint20 } else if palette.is_dark { Color32::from_rgba_unmultiplied(255, 255, 255, 26) } else { Color32::from_rgba_unmultiplied(0, 0, 0, 13) },
                );
                paint_icon(ui.painter(), ic, ir.center(), 22.0, if active { palette.accent } else { palette.icon_muted });
                ui.add_space(8.0);
                ui.label(bold_text(label, 15.0, if active { palette.accent } else { palette.text }));
                ui.label(RichText::new(desc).size(11.5).color(palette.text_subtle));
                for b in bullets {
                    ui.horizontal(|ui| {
                        let (dr, _) = ui.allocate_exact_size(vec2(6.0, 10.0), Sense::hover());
                        ui.painter().circle_filled(dr.center(), 2.0, if active { palette.accent } else { Color32::from_rgb(136, 136, 136) });
                        ui.label(RichText::new(*b).size(10.5).color(palette.text_subtle));
                    });
                }
            });
        })
        .response
        .interact(Sense::click());
    resp.clicked()
}

/// Exact JS ThemeGalleryScreen: 2-column grid (aspect 0.82, 60% photo + bottom info box + 4px accent top strip).
pub fn render_theme_gallery(ui: &mut Ui, state: &mut AppState, loader: &mut ImageLoader, palette: &Palette) {
    if !state.prefetched_themes {
        state.prefetched_themes = true;
        for def in THEMES {
            loader.prefetch(&query_url(def.image_query, false), 420);
        }
    }

    let full = ui.available_rect_before_wrap();
    let bot_in = safe_bottom(ui);
    ui.painter().rect_filled(full, CornerRadius::ZERO, palette.bg);
    let (back, _) = screen_header(ui, tr(state.data.selected_language).theme_settings_header, palette.surface, palette.text_strong, Some(palette.border_strong), None);
    if back {
        state.haptic(HapticEvent::Light);
        state.close_overlay();
        return;
    }

    ScrollArea::vertical().id_salt("theme_gallery_scroll").show(ui, |ui| {
        egui::Frame::new().inner_margin(20.0).show(ui, |ui| {
            ui.label(bold_text(crate::lang_packs::tx(state.data.selected_language, "Available Themes"), 24.0, palette.text));
            ui.add_space(16.0);

            let col_w = ((ui.available_width() - 12.0) * 0.5).max(120.0);
            let card_h = col_w / 0.82;
            for pair in (0..THEMES.len()).step_by(2) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = vec2(12.0, 0.0);
                    for off in 0..2 {
                        if let Some(def) = THEMES.get(pair + off) {
                            let active = state.data.selected_design == def.id;
                            let accent = if def.id == DesignId::Ai {
                                state.data.ai_theme.as_ref().and_then(|a| crate::theme::parse_hex_color(&a.color_hex)).unwrap_or(def.accent)
                            } else {
                                def.accent
                            };
                            let img_url = if def.id == DesignId::Ai {
                                state.data.ai_theme.as_ref().map(|a| a.image_url.clone()).unwrap_or_else(|| query_url(def.image_query, false))
                            } else {
                                query_url(def.image_query, false)
                            };

                            let (cr, resp) = ui.allocate_exact_size(vec2(col_w, card_h), Sense::click());
                            let img_h = card_h * 0.60;
                            ui.painter().rect_filled(cr, CornerRadius::same(16), palette.surface);
                            paint_cached_image(ui, loader, &img_url, Rect::from_min_size(cr.min, vec2(col_w, img_h)), 16.0, 255, 420, if palette.is_dark { Color32::from_rgb(51, 51, 51) } else { Color32::from_rgb(240, 240, 240) });
                            let info_r = Rect::from_min_max(pos2(cr.left(), cr.top() + img_h - 14.0), cr.max);
                            ui.painter().rect_filled(info_r, CornerRadius { nw: 0, ne: 0, sw: 16, se: 16 }, if palette.is_dark { Color32::from_rgba_unmultiplied(0, 0, 0, 217) } else { Color32::from_rgba_unmultiplied(255, 255, 255, 242) });
                            // 4px top colored accent strip
                            ui.painter().rect_filled(Rect::from_min_size(info_r.min, vec2(col_w, 4.0)), CornerRadius::ZERO, accent);
                            ui.painter().text(pos2(info_r.left() + 12.0, info_r.top() + 26.0), Align2::LEFT_CENTER, crate::lang_packs::tx(state.data.selected_language, def.name), bold_font(16.0), if active { accent } else { palette.text });
                            let desc_wrap = ui.painter().layout(crate::lang_packs::tx(state.data.selected_language, def.description).to_owned(), FontId::proportional(11.5), palette.text_subtle, col_w - 24.0);
                            ui.painter().galley(pos2(info_r.left() + 12.0, info_r.top() + 40.0), desc_wrap, palette.text_subtle);
                            if active {
                                ui.painter().rect_stroke(cr, CornerRadius::same(16), Stroke::new(2.0, accent), egui::StrokeKind::Inside);
                            }
                            if resp.clicked() {
                                if def.id == DesignId::Ai {
                                    state.haptic(HapticEvent::Medium);
                                    state.open_overlay(Overlay::AiTheme);
                                } else {
                                    state.haptic(HapticEvent::Strong);
                                    state.data.selected_design = def.id;
                                    if def.requires_dark {
                                        state.data.is_dark_theme = true;
                                    }
                                    state.persist();
                                    state.show_toast("Theme Applied", format!("{} theme is now active.", def.name), false);
                                    state.overlay = Overlay::None;
                                    state.overlay_stack.clear();
                                }
                            }
                        }
                    }
                });
                ui.add_space(16.0);
            }
            ui.add_space(16.0 + bot_in);
        });
    });
}

/// Exact JS AIThemeModal: centered dialog over rgba(0,0,0,0.7).
pub fn render_ai_theme_modal(ui: &mut Ui, state: &mut AppState, palette: &Palette) {
    let full = ui.available_rect_before_wrap();
    ui.painter().rect_filled(full, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(0, 0, 0, 178));
    let card_r = Rect::from_center_size(full.center(), vec2((full.width() - 40.0).min(400.0), 260.0));
    ui.painter().rect_filled(card_r, CornerRadius::same(20), palette.surface);

    ui.scope_builder(egui::UiBuilder::new().max_rect(card_r.shrink(20.0)), |ui| {
        ui.label(bold_text(crate::lang_packs::tx(state.data.selected_language, "Create AI Theme"), 20.0, palette.text));
        ui.add_space(12.0);
        let tr = ui.add(
            egui::TextEdit::multiline(&mut state.ai_theme_prompt)
                .desired_rows(4)
                .hint_text(crate::lang_packs::tx(state.data.selected_language, "Describe your dream theme..."))
                .background_color(if palette.is_dark { Color32::from_rgb(51, 51, 51) } else { Color32::from_rgb(245, 245, 245) })
                .desired_width(f32::INFINITY),
        );
        crate::ui::widgets::bind_native_input(
            ui,
            &tr,
            &mut state.ai_theme_prompt,
            "ai_theme_prompt",
            "Describe your dream theme...",
            crate::platform::INPUT_MULTILINE,
            "Done",
            palette,
        );
        ui.add_space(18.0);
        let bw = ((ui.available_width() - 10.0) * 0.5).max(90.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
            if ui.add(egui::Button::new(bold_text(crate::lang_packs::tx(state.data.selected_language, "Cancel"), 15.0, palette.text)).fill(if palette.is_dark { Color32::from_rgb(51, 51, 51) } else { Color32::from_rgb(245, 245, 245) }).corner_radius(12.0).min_size(vec2(bw, 46.0))).clicked() {
                state.haptic(HapticEvent::Light);
                state.close_overlay();
            }
            let (gr, gresp) = ui.allocate_exact_size(vec2(bw, 46.0), Sense::click());
            ui.painter().rect_filled(gr, CornerRadius::same(12), Color32::from_rgb(139, 92, 246));
            let galley = ui.painter().layout_no_wrap(crate::lang_packs::tx(state.data.selected_language, "Generate").to_owned(), bold_font(15.0), Color32::WHITE);
            let tw = 18.0 + 8.0 + galley.size().x;
            let sx = gr.center().x - tw * 0.5;
            paint_icon(ui.painter(), Icon::Sparkles, pos2(sx + 9.0, gr.center().y), 18.0, Color32::WHITE);
            ui.painter().galley(pos2(sx + 26.0, gr.center().y - galley.size().y * 0.5), galley, Color32::WHITE);
            if gresp.clicked() {
                state.haptic(HapticEvent::Success);
                let prompt = if state.ai_theme_prompt.trim().is_empty() { "abstract cosmic neon waves".to_owned() } else { state.ai_theme_prompt.trim().to_owned() };
                let hex = suggest_ai_theme_hex(&prompt);
                state.data.ai_theme = Some(AiThemeConfig { color_hex: hex.to_owned(), image_url: ai_theme_image_url(&prompt), prompt });
                state.data.selected_design = DesignId::Ai;
                state.persist();
                state.show_toast("AI Theme Ready", format!("Applied {hex} custom theme."), false);
                state.overlay = Overlay::None;
                state.overlay_stack.clear();
            }
        });
    });
}

pub fn render_visual_search_modal(ui: &mut Ui, state: &mut AppState, loader: &mut ImageLoader, palette: &Palette) {
    let full = ui.available_rect_before_wrap();
    let bot_in = safe_bottom(ui);
    ui.painter().rect_filled(full, CornerRadius::ZERO, palette.bg);
    let (back, _) = screen_header(ui, tr(state.data.selected_language).visual_search_header, palette.surface, palette.text_strong, Some(palette.border_strong), None);
    if back {
        state.haptic(HapticEvent::Light);
        state.close_overlay();
        return;
    }

    ScrollArea::vertical().id_salt("vis_search_scroll").show(ui, |ui| {
        egui::Frame::new().inner_margin(20.0).show(ui, |ui| {
            ui.label(bold_text(crate::lang_packs::tx(state.data.selected_language, "Describe the item you see"), 18.0, palette.text_strong));
            ui.label(RichText::new(crate::lang_packs::tx(state.data.selected_language, "Matches across all 3,000 catalog items by name, origin, category, and description.")).size(12.5).color(palette.text_muted));
            ui.add_space(10.0);
            let vr = ui.add(egui::TextEdit::singleline(&mut state.visual_search_input).hint_text("e.g., yellow sour lemon, honey, truffle...").desired_width(f32::INFINITY));
            crate::ui::widgets::bind_native_input(
                ui,
                &vr,
                &mut state.visual_search_input,
                "visual_search",
                "e.g., yellow sour lemon, honey, truffle...",
                crate::platform::INPUT_SUBMIT_SEARCH,
                "Search",
                palette,
            );
            ui.add_space(14.0);
            let matches = match_product_by_description(&state.visual_search_input);
            if state.visual_search_input.trim().is_empty() {
                ui.horizontal_wrapped(|ui| {
                    for hint in ["lemon", "honey", "saffron", "matcha", "truffle", "apple"] {
                        if ui.add(egui::Button::new(bold_text(hint, 13.0, palette.accent)).fill(palette.accent_tint10).stroke(Stroke::new(1.0, palette.accent)).corner_radius(16.0)).clicked() {
                            state.haptic(HapticEvent::Selection);
                            state.visual_search_input = hint.to_owned();
                        }
                    }
                });
            } else if matches.is_empty() {
                ui.label(RichText::new(crate::lang_packs::tx(state.data.selected_language, "No matching products found.")).size(13.0).color(palette.text_muted));
            } else {
                for p in matches {
                    let resp = egui::Frame::new()
                        .fill(palette.surface)
                        .corner_radius(14.0)
                        .stroke(Stroke::new(1.0, palette.border))
                        .inner_margin(12.0)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let (ir, _) = ui.allocate_exact_size(vec2(56.0, 56.0), Sense::hover());
                                paint_cached_image(ui, loader, &query_url(p.image_query, palette.is_dark), ir, 10.0, 255, 160, palette.surface_subtle);
                                ui.vertical(|ui| {
                                    ui.label(bold_text(crate::lang_packs::prod_name(state.data.selected_language, p), 14.0, palette.text_strong));
                                    ui.label(RichText::new(format!("{} • {}", p.origin, p.category.label())).size(11.5).color(palette.text_muted));
                                    ui.label(bold_text(format_inr(p.discounted_price()), 13.0, palette.accent));
                                });
                            });
                        })
                        .response
                        .interact(Sense::click());
                    if resp.clicked() {
                        state.haptic(HapticEvent::Light);
                        state.open_overlay(Overlay::ProductDetails(p.id));
                    }
                    ui.add_space(8.0);
                }
            }
            ui.add_space(20.0 + bot_in);
        });
    });
}

/// Split Language Settings screen:
/// - Top box ("System Languages"): English, বঞ্জিও, Vangla — full system intensity (headings, buttons, tabs, settings, catalog).
/// - Bottom box ("Other Languages"): Hindi, Tamil, Bangla, French, German, Russian — standard content translation only.
pub fn render_language_screen(ui: &mut Ui, state: &mut AppState, palette: &Palette) {
    let t = tr(state.data.selected_language);
    let full = ui.available_rect_before_wrap();
    let bot_in = safe_bottom(ui);
    ui.painter().rect_filled(full, CornerRadius::ZERO, palette.bg);
    let (back, _) = screen_header(
        ui,
        t.language_settings,
        if palette.is_dark { Color32::from_rgb(42, 42, 42) } else { Color32::WHITE },
        palette.text_strong,
        Some(palette.border_strong),
        None,
    );
    if back {
        state.haptic(HapticEvent::Light);
        state.close_overlay();
        return;
    }

    ScrollArea::vertical().id_salt("lang_scroll").show(ui, |ui| {
        egui::Frame::new().inner_margin(20.0).show(ui, |ui| {
            // Top Box: Full-System Languages (English, বঞ্জিও, Vangla)
            egui::Frame::new()
                .fill(palette.surface)
                .corner_radius(20.0)
                .stroke(Stroke::new(1.5, palette.accent))
                .inner_margin(18.0)
                .show(ui, |ui| {
                    let inner_w = (ui.available_width() - 36.0).max(160.0);
                    ui.set_width(inner_w);
                    ui.horizontal(|ui| {
                        ui.label(bold_text(crate::lang_packs::tx(state.data.selected_language, "System Languages"), 18.0, palette.text_strong));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            egui::Frame::new()
                                .fill(palette.accent_tint20)
                                .corner_radius(10.0)
                                .inner_margin(egui::Margin::symmetric(8, 3))
                                .show(ui, |ui| {
                                    ui.label(bold_text(crate::lang_packs::tx(state.data.selected_language, "Full System"), 10.5, palette.accent));
                                });
                        });
                    });
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(crate::lang_packs::tx(state.data.selected_language, "Full intensity: changes system headings, buttons, tabs, settings, labels, and catalog text across the entire app."))
                            .size(12.0)
                            .color(palette.text_muted),
                    );
                    ui.add_space(12.0);
                    for lang in Language::SYSTEM_TIER {
                        if language_row_card(ui, lang, state.data.selected_language == lang, true, palette) {
                            state.haptic(HapticEvent::Selection);
                            state.data.selected_language = lang;
                            state.persist();
                            if !lang.has_translation_pack() {
                                state.show_toast(
                                    "Translation Pack Pending",
                                    format!("{} selected. Showing English until its pack is added.", lang.label()),
                                    false,
                                );
                            }
                        }
                        ui.add_space(8.0);
                    }
                });

            ui.add_space(16.0);

            // Bottom Box: Standard Languages (including Bangla)
            egui::Frame::new()
                .fill(palette.surface)
                .corner_radius(20.0)
                .stroke(Stroke::new(1.0, palette.border))
                .inner_margin(18.0)
                .show(ui, |ui| {
                    let inner_w = (ui.available_width() - 36.0).max(160.0);
                    ui.set_width(inner_w);
                    ui.horizontal(|ui| {
                        ui.label(bold_text(crate::lang_packs::tx(state.data.selected_language, "Other Languages"), 18.0, palette.text_strong));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            egui::Frame::new()
                                .fill(palette.surface_subtle)
                                .corner_radius(10.0)
                                .stroke(Stroke::new(1.0, palette.border))
                                .inner_margin(egui::Margin::symmetric(8, 3))
                                .show(ui, |ui| {
                                    ui.label(bold_text(crate::lang_packs::tx(state.data.selected_language, "Standard"), 10.5, palette.text_muted));
                                });
                        });
                    });
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(crate::lang_packs::tx(state.data.selected_language, "Standard intensity: translates core content, buttons, and shopping labels while keeping system headings and brand terms in English."))
                            .size(12.0)
                            .color(palette.text_muted),
                    );
                    ui.add_space(12.0);
                    for lang in Language::STANDARD_TIER {
                        if language_row_card(ui, lang, state.data.selected_language == lang, false, palette) {
                            state.haptic(HapticEvent::Selection);
                            state.data.selected_language = lang;
                            state.persist();
                        }
                        ui.add_space(8.0);
                    }
                });

            ui.add_space(20.0 + bot_in);
        });
    });
}

fn language_row_card(ui: &mut Ui, lang: Language, active: bool, is_system: bool, palette: &Palette) -> bool {
    let bg = if active && is_system {
        palette.accent_tint10
    } else {
        palette.surface_subtle
    };
    let resp = egui::Frame::new()
        .fill(bg)
        .corner_radius(12.0)
        .stroke(Stroke::new(if active { 2.0 } else { 1.0 }, if active { palette.accent } else { Color32::TRANSPARENT }))
        .inner_margin(13.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (ir, _) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::hover());
                ui.painter().circle_filled(
                    ir.center(),
                    19.0,
                    if active {
                        palette.accent_tint20
                    } else if palette.is_dark {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 26)
                    } else {
                        Color32::from_rgb(236, 238, 242)
                    },
                );
                paint_icon(ui.painter(), Icon::Language, ir.center(), 19.0, if active { palette.accent } else { palette.icon_muted });
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(bold_text(lang.label(), 16.0, palette.text_strong));
                        if !lang.has_translation_pack() {
                            egui::Frame::new()
                                .fill(if palette.is_dark { Color32::from_rgba_unmultiplied(255, 193, 7, 45) } else { Color32::from_rgb(255, 243, 205) })
                                .corner_radius(6.0)
                                .inner_margin(egui::Margin::symmetric(5, 1))
                                .show(ui, |ui| {
                                    ui.label(bold_text(crate::lang_packs::tx(lang, "Pending"), 9.5, if palette.is_dark { Color32::from_rgb(255, 213, 79) } else { Color32::from_rgb(161, 98, 7) }));
                                });
                        }
                    });
                    ui.label(RichText::new(lang.region()).size(12.0).color(palette.text_subtle));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if active {
                        let (cr, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
                        ui.painter().circle_filled(cr.center(), 12.0, palette.accent);
                        paint_icon(ui.painter(), Icon::Check, cr.center(), 14.0, Color32::WHITE);
                    }
                });
            });
        })
        .response
        .interact(Sense::click());
    resp.clicked()
}

/// Exact JS NotificationSettingsScreen: outer card, orange warning banner if no email, 40x40 icons, 50x30 switches, About card.
pub fn render_notifications_screen(ui: &mut Ui, state: &mut AppState, palette: &Palette) {
    let t = tr(state.data.selected_language);
    let full = ui.available_rect_before_wrap();
    let bot_in = safe_bottom(ui);
    ui.painter().rect_filled(full, CornerRadius::ZERO, palette.bg);
    let (back, _) = screen_header(ui, t.notifications, if palette.is_dark { Color32::from_rgb(42, 42, 42) } else { Color32::WHITE }, palette.text_strong, Some(palette.border_strong), None);
    if back {
        state.haptic(HapticEvent::Light);
        state.close_overlay();
        return;
    }

    let mut changed = false;
    let mut locked_tapped = false;
    ScrollArea::vertical().id_salt("notif_scroll").show(ui, |ui| {
        egui::Frame::new().inner_margin(20.0).show(ui, |ui| {
            egui::Frame::new().fill(palette.surface).corner_radius(20.0).stroke(Stroke::new(1.0, palette.border)).inner_margin(20.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(bold_text(t.email_notifications, 18.0, palette.text));
                ui.add_space(12.0);
                if state.data.account_email.is_empty() {
                    let warn_w = (ui.available_width() - 28.0).max(160.0);
                    egui::Frame::new()
                        .fill(if palette.is_dark { Color32::from_rgba_unmultiplied(255, 87, 34, 31) } else { Color32::from_rgb(251, 233, 231) })
                        .corner_radius(12.0)
                        .inner_margin(14.0)
                        .show(ui, |ui| {
                            ui.set_width(warn_w);
                            ui.horizontal(|ui| {
                                let (wr, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
                                paint_icon(ui.painter(), Icon::Warning, wr.center(), 22.0, Color32::from_rgb(255, 87, 34));
                                ui.add_sized(
                                    vec2((warn_w - 34.0).max(100.0), 0.0),
                                    egui::Label::new(
                                        RichText::new(crate::lang_packs::tx(state.data.selected_language, "Please set up your email address in account settings to receive notifications"))
                                            .size(13.0)
                                            .color(Color32::from_rgb(255, 87, 34)),
                                    )
                                    .wrap(),
                                );
                            });
                        });
                    ui.add_space(12.0);
                }

                state.data.notifications.security_alerts = true;
                let n = &mut state.data.notifications;
                changed |= notif_item(ui, state.data.selected_language, Icon::Cart, "Order Updates", "Get notifications about your orders", &mut n.orders, false, palette).0;
                changed |= notif_item(ui, state.data.selected_language, Icon::Wallet, "Qwik Balance", "Updates about your Qwik balance changes", &mut n.qwik_balance, false, palette).0;
                changed |= notif_item(ui, state.data.selected_language, Icon::Pricetag, "Promotions", "Receive promotional offers and deals", &mut n.promotions, false, palette).0;
                changed |= notif_item(ui, state.data.selected_language, Icon::Star, "New Products", "Be the first to know about new items", &mut n.new_products, false, palette).0;
                changed |= notif_item(ui, state.data.selected_language, Icon::TrendingDown, "Price Alerts", "Get notified about price changes", &mut n.price_alerts, false, palette).0;
                changed |= notif_item(ui, state.data.selected_language, Icon::Archive, "Stock Alerts", "Updates about item availability", &mut n.stock_alerts, false, palette).0;
                changed |= notif_item(ui, state.data.selected_language, Icon::Bicycle, "Delivery Updates", "Track your delivery status", &mut n.delivery_updates, false, palette).0;
                locked_tapped |= notif_item(ui, state.data.selected_language, Icon::Shield, "Security Alerts", "Essential account safety alerts (locked ON)", &mut n.security_alerts, true, palette).1;
                changed |= notif_item(ui, state.data.selected_language, Icon::Newspaper, "Weekly Digest", "Get a weekly summary of updates", &mut n.weekly_digest, false, palette).0;
                changed |= notif_item(ui, state.data.selected_language, Icon::Gift, "Special Offers", "Exclusive deals and offers", &mut n.special_offers, false, palette).0;
            });
            ui.add_space(16.0);
            let about_w = (ui.available_width() - 40.0).max(160.0);
            egui::Frame::new()
                .fill(if palette.is_dark { Color32::from_rgb(42, 42, 42) } else { Color32::WHITE })
                .corner_radius(20.0)
                .inner_margin(20.0)
                .show(ui, |ui| {
                    ui.set_width(about_w);
                    ui.label(bold_text(t.about_notifications, 16.0, palette.text));
                    ui.add_space(6.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(crate::lang_packs::tx(state.data.selected_language, "We'll send you email notifications based on your preferences above. You can change these settings at any time. Some notifications, like security alerts, are essential for your account's safety and cannot be disabled."))
                                .size(13.5)
                                .color(palette.text_subtle),
                        )
                        .wrap(),
                    );
                });
            ui.add_space(20.0 + bot_in);
        });
    });

    if locked_tapped {
        state.haptic(HapticEvent::Error);
        state.show_toast("Locked Setting", "Security alerts are required and stay enabled.", true);
    }
    if changed {
        state.haptic(HapticEvent::Tick);
        state.data.notifications.security_alerts = true;
        state.persist();
    }
}

fn notif_item(ui: &mut Ui, lang: Language, ic: Icon, title: &str, desc: &str, val: &mut bool, locked: bool, palette: &Palette) -> (bool, bool) {
    let mut toggled = false;
    let mut locked_hit = false;
    let inner_w = (ui.available_width() - 28.0).max(160.0);
    let text_w = (inner_w - 40.0 - 10.0 - 54.0 - 10.0).max(80.0);
    egui::Frame::new().fill(palette.surface_subtle).corner_radius(12.0).inner_margin(14.0).show(ui, |ui| {
        ui.set_width(inner_w);
        ui.horizontal(|ui| {
            let (ir, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
            ui.painter().circle_filled(ir.center(), 20.0, palette.accent_tint20);
            paint_icon(ui.painter(), ic, ir.center(), 20.0, palette.accent);
            ui.allocate_ui(vec2(text_w, 40.0), |ui| {
                ui.vertical(|ui| {
                    ui.set_width(text_w);
                    ui.label(bold_text(crate::lang_packs::tx(lang, title), 15.0, palette.text));
                    ui.add(egui::Label::new(RichText::new(crate::lang_packs::tx(lang, desc)).size(12.0).color(palette.text_subtle)).wrap());
                });
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let on = if locked { true } else { *val };
                let resp = toggle_switch(
                    ui,
                    on,
                    palette.accent,
                    if palette.is_dark { Color32::from_rgb(51, 51, 51) } else { Color32::from_rgb(221, 221, 221) },
                    true,
                );
                if resp.clicked() {
                    if locked {
                        locked_hit = true;
                    } else {
                        *val = !*val;
                        toggled = true;
                    }
                }
            });
        });
    });
    ui.add_space(10.0);
    (toggled, locked_hit)
}

/// Full-screen Aurora 540 micro-animations manager with presets, intensity selector, search,
/// and 12 expandable category cards offering per-group and per-animation toggle switches.
pub fn render_aurora_settings(ui: &mut Ui, state: &mut AppState, palette: &Palette) {
    use crate::animations::{AURORA_ANIMATIONS, AuroraConfig, AuroraGroup, AuroraIntensity, AuroraPreset};
    use crate::theme::alpha;
    use crate::ui::widgets::{paint_vertical_gradient_3, safe_top, toggle_switch_animated};

    let full = ui.available_rect_before_wrap();
    let top_in = safe_top(ui);
    let bot_in = safe_bottom(ui);
    let bg = palette.bg;
    ui.painter().rect_filled(full, CornerRadius::ZERO, bg);

    // Continuous aurora gradient header flowing seamlessly from y=0 behind the status bar
    let grad_h = top_in + 260.0;
    let sky_r = Rect::from_min_size(full.min, vec2(full.width(), grad_h));
    paint_vertical_gradient_3(
        ui.painter(),
        sky_r,
        Color32::from_rgb(17, 24, 58),
        Color32::from_rgb(20, 90, 118),
        bg,
    );
    if state.data.selected_animation == AnimationStyle::Aurora {
        let acfg_sky = state.data.aurora_config.clone();
        if acfg_sky.is_enabled(crate::animations::ids::RIBBON_AURORA_UI) {
            crate::ui::widgets::paint_aurora_ribbons(ui.painter(), sky_r, state.aurora.now(), 1.0 * acfg_sky.intensity.motion_scale());
        }
        if acfg_sky.is_enabled(crate::animations::ids::PARTICLES_AURORA_UI) {
            crate::ui::widgets::paint_aurora_particles(ui.painter(), sky_r, state.aurora.now(), 22, 1.0 * acfg_sky.intensity.motion_scale());
        }
    }

    let (back, _) = screen_header(ui, tr(state.data.selected_language).aurora_header, Color32::TRANSPARENT, Color32::WHITE, None, None);
    if back {
        state.haptic(HapticEvent::Light);
        state.close_overlay();
        return;
    }

    let mut changed = false;
    let total_n = AuroraConfig::total_count();
    let active_n = state.data.aurora_config.active_count();
    let master_on = state.data.selected_animation == AnimationStyle::Aurora;

    ScrollArea::vertical().id_salt("aurora_settings_scroll").show(ui, |ui| {
        egui::Frame::new().inner_margin(egui::Margin::symmetric(16, 4)).show(ui, |ui| {
            // Hero live status card
            egui::Frame::new()
                .fill(Color32::from_rgba_unmultiplied(12, 18, 36, 195))
                .corner_radius(20.0)
                .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(120, 220, 255, 70)))
                .inner_margin(16.0)
                .show(ui, |ui| {
                    ui.set_width((ui.available_width() - 32.0).max(160.0));
                    ui.horizontal(|ui| {
                        let (dot_r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                        let acfg_snap = state.data.aurora_config.clone();
                        let wave = state.aurora.ambient_wave(&acfg_snap, crate::animations::ids::AMBIENT_LIVE_DOT, 6.0, 0.0);
                        let dot_col = if master_on && active_n > 0 {
                            Color32::from_rgb(0, 230, 180)
                        } else {
                            Color32::from_rgb(148, 163, 184)
                        };
                        ui.painter().circle_filled(dot_r.center(), 4.5 + wave * 1.5, alpha(dot_col, 90));
                        ui.painter().circle_filled(dot_r.center(), 4.0, dot_col);
                        let hero_lbl = if master_on {
                            format!("{active_n} / {total_n} {}", crate::lang_packs::tx(state.data.selected_language, "Active"))
                        } else {
                            format!("{active_n} / {total_n} {}", crate::lang_packs::tx(state.data.selected_language, "Paused"))
                        };
                        ui.label(bold_text(hero_lbl, 20.0, Color32::WHITE));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let t = state.aurora.switch_pos(&acfg_snap, crate::animations::ids::TOGGLE_KNOB_SLIDE, 0xA0B0, master_on);
                            let sw = toggle_switch_animated(
                                ui,
                                t,
                                Color32::from_rgb(0, 188, 212),
                                Color32::from_rgba_unmultiplied(255, 255, 255, 58),
                                true,
                            );
                            if sw.clicked() {
                                state.haptic(HapticEvent::Medium);
                                state.data.selected_animation = if master_on {
                                    AnimationStyle::Default
                                } else {
                                    AnimationStyle::Aurora
                                };
                                changed = true;
                            }
                        });
                    });
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(crate::lang_packs::tx(state.data.selected_language, "Flowing sky ribbons, diagonal shimmers, drifting sparkles & elastic springs. Toggle any group or animation below."))
                            .size(12.0)
                            .color(Color32::from_rgba_unmultiplied(226, 232, 240, 220)),
                    );
                    ui.add_space(12.0);

                    // Quick presets: All On | Showcase | Minimal | All Off
                    let pw = ((ui.available_width() - 18.0) / 4.0).max(60.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
                        for preset in AuroraPreset::ALL {
                            let (pr, resp) = ui.allocate_exact_size(vec2(pw, 32.0), Sense::click());
                            let fill = Color32::from_rgba_unmultiplied(255, 255, 255, if resp.hovered() { 42 } else { 24 });
                            ui.painter().rect_filled(pr, CornerRadius::same(10), fill);
                            ui.painter().rect_stroke(
                                pr,
                                CornerRadius::same(10),
                                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 45)),
                                egui::StrokeKind::Inside,
                            );
                            ui.painter().text(pr.center(), Align2::CENTER_CENTER, crate::lang_packs::tx(state.data.selected_language, preset.label()), bold_font(11.5), Color32::WHITE);
                            if resp.clicked() {
                                state.haptic(HapticEvent::Selection);
                                state.data.aurora_config.apply_preset(preset);
                                if preset != AuroraPreset::AllOff {
                                    state.data.selected_animation = AnimationStyle::Aurora;
                                }
                                changed = true;
                            }
                        }
                    });
                    ui.add_space(10.0);

                    // Motion strength selector: Calm | Balanced | Vivid
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(crate::lang_packs::tx(state.data.selected_language, "Strength:")).size(11.5).color(Color32::from_rgb(186, 230, 253)));
                        ui.add_space(4.0);
                        let iw = ((ui.available_width() - 12.0) / 3.0).max(62.0);
                        ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
                        for level in AuroraIntensity::ALL {
                            let active = state.data.aurora_config.intensity == level;
                            let (ir, resp) = ui.allocate_exact_size(vec2(iw, 30.0), Sense::click());
                            let fill = if active {
                                Color32::from_rgb(0, 188, 212)
                            } else {
                                Color32::from_rgba_unmultiplied(255, 255, 255, 18)
                            };
                            ui.painter().rect_filled(ir, CornerRadius::same(10), fill);
                            ui.painter().text(
                                ir.center(),
                                Align2::CENTER_CENTER,
                                crate::lang_packs::tx(state.data.selected_language, level.label()),
                                if active { bold_font(11.5) } else { FontId::proportional(11.5) },
                                Color32::WHITE,
                            );
                            if resp.clicked() {
                                state.haptic(HapticEvent::Tick);
                                state.data.aurora_config.intensity = level;
                                changed = true;
                            }
                        }
                    });
                });

            ui.add_space(12.0);

            // Search bar across all 1,000 animations
            egui::Frame::new()
                .fill(palette.surface)
                .corner_radius(14.0)
                .stroke(Stroke::new(1.0, palette.border))
                .inner_margin(egui::Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.set_width((ui.available_width() - 24.0).max(160.0));
                    ui.horizontal(|ui| {
                        let (sr, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                        paint_icon(ui.painter(), Icon::Search, sr.center(), 16.0, palette.text_muted);
                        let ar = ui.add(
                            egui::TextEdit::singleline(&mut state.aurora_search)
                                .frame(egui::Frame::NONE)
                                .hint_text(format!("Search {total_n} animations (ribbon, shimmer, spring)..."))
                                .text_color(palette.text)
                                .desired_width((ui.available_width() - 26.0).max(120.0)),
                        );
                        crate::ui::widgets::bind_native_input(
                            ui,
                            &ar,
                            &mut state.aurora_search,
                            "aurora_search",
                            "Search animations...",
                            crate::platform::INPUT_SUBMIT_SEARCH,
                            "Search",
                            palette,
                        );
                        if !state.aurora_search.is_empty() {
                            let (cr, cresp) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::click());
                            paint_icon(ui.painter(), Icon::CloseCircle, cr.center(), 16.0, palette.text_muted);
                            if cresp.clicked() {
                                state.aurora_search.clear();
                            }
                        }
                    });
                });

            ui.add_space(12.0);

            let q = state.aurora_search.trim().to_ascii_lowercase();
            let searching = !q.is_empty();

            if searching {
                let matches: Vec<_> = AURORA_ANIMATIONS
                    .iter()
                    .filter(|a| {
                        a.name.to_ascii_lowercase().contains(&q)
                            || a.description.to_ascii_lowercase().contains(&q)
                            || a.group.label().to_ascii_lowercase().contains(&q)
                    })
                    .collect();
                ui.label(bold_text(format!("{} matching animations", matches.len()), 13.0, palette.text_muted));
                ui.add_space(6.0);
                for a in matches.iter().take(120) {
                    let on = state.data.aurora_config.is_enabled(a.id);
                    let rgb = a.group.accent_rgb();
                    let col = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                    let acfg_snap = state.data.aurora_config.clone();
                    let t = state.aurora.switch_pos(&acfg_snap, crate::animations::ids::TOGGLE_KNOB_SLIDE, 0xE000 + a.id as u64, on);
                    if aurora_anim_row(ui, crate::lang_packs::anim_name(state.data.selected_language, a.id, a.name), crate::lang_packs::anim_desc(state.data.selected_language, a.id, a.description), a.duration_ms, col, t, palette) {
                        state.haptic(HapticEvent::Tick);
                        state.data.aurora_config.toggle_anim(a.id);
                        state.data.selected_animation = AnimationStyle::Aurora;
                        changed = true;
                    }
                }
                if matches.len() > 120 {
                    ui.label(RichText::new("Refine search to see remaining matches.").size(11.5).color(palette.text_muted));
                }
            } else {
                // 12 expandable category cards with group switch + individual animation toggles
                for group in AuroraGroup::ALL {
                    let (g_active, g_total) = state.data.aurora_config.group_counts(group);
                    let g_enabled = g_active > 0;
                    let rgb = group.accent_rgb();
                    let col = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                    let expanded = state.aurora_expanded_group == Some(group);
                    let acfg_snap = state.data.aurora_config.clone();
                    let sw_t = state.aurora.switch_pos(
                        &acfg_snap,
                        crate::animations::ids::TOGGLE_KNOB_SLIDE,
                        0xD000 + group as u64,
                        g_enabled,
                    );

                    egui::Frame::new()
                        .fill(palette.surface)
                        .corner_radius(16.0)
                        .stroke(Stroke::new(1.0, if expanded { alpha(col, 130) } else { palette.border }))
                        .inner_margin(12.0)
                        .show(ui, |ui| {
                            let inner_w = (ui.available_width() - 24.0).max(160.0);
                            ui.set_width(inner_w);
                            ui.horizontal(|ui| {
                                let hdr_w = (inner_w - 60.0).max(100.0);
                                let hdr_resp = ui
                                    .allocate_ui(vec2(hdr_w, 42.0), |ui| {
                                        ui.horizontal(|ui| {
                                            let (ir, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
                                            ui.painter().circle_filled(ir.center(), 17.0, alpha(col, 34));
                                            let wave = state.aurora.ambient_wave(
                                                &acfg_snap,
                                                crate::animations::ids::AMBIENT_LIVE_DOT,
                                                7.5,
                                                (group as usize) as f64 * 0.7,
                                            );
                                            let rad = if g_enabled && master_on { 5.5 + wave * 1.6 } else { 5.0 };
                                            ui.painter().circle_filled(ir.center(), rad, if g_enabled { col } else { palette.text_muted });
                                            ui.vertical(|ui| {
                                                ui.label(bold_text(crate::lang_packs::tx(state.data.selected_language, group.label()), 14.0, palette.text_strong));
                                                ui.label(
                                                    RichText::new(format!("{g_active}/{g_total} • {}", crate::lang_packs::tx(state.data.selected_language, group.subtitle())))
                                                        .size(10.5)
                                                        .color(palette.text_muted),
                                                );
                                            });
                                        });
                                    })
                                    .response
                                    .interact(Sense::click());
                                if hdr_resp.clicked() {
                                    state.haptic(HapticEvent::Selection);
                                    state.aurora_expanded_group = if expanded { None } else { Some(group) };
                                }

                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let sw = toggle_switch_animated(
                                        ui,
                                        sw_t,
                                        col,
                                        if palette.is_dark { Color32::from_rgb(56, 56, 62) } else { Color32::from_rgb(218, 222, 228) },
                                        true,
                                    );
                                    if sw.clicked() {
                                        state.haptic(HapticEvent::Selection);
                                        state.data.aurora_config.set_group_enabled(group, !g_enabled);
                                        if !g_enabled {
                                            state.data.selected_animation = AnimationStyle::Aurora;
                                        }
                                        changed = true;
                                    }
                                });
                            });

                            if expanded {
                                ui.add_space(8.0);
                                ui.separator();
                                ui.add_space(6.0);
                                let acfg_inner = state.data.aurora_config.clone();
                                for a in AURORA_ANIMATIONS.iter().filter(|a| a.group == group) {
                                    let on = acfg_inner.is_enabled(a.id);
                                    let item_t = state.aurora.switch_pos(
                                        &acfg_inner,
                                        crate::animations::ids::TOGGLE_KNOB_SLIDE,
                                        0xE000 + a.id as u64,
                                        on,
                                    );
                                    if aurora_anim_row(ui, crate::lang_packs::anim_name(state.data.selected_language, a.id, a.name), crate::lang_packs::anim_desc(state.data.selected_language, a.id, a.description), a.duration_ms, col, item_t, palette) {
                                        state.haptic(HapticEvent::Tick);
                                        state.data.aurora_config.toggle_anim(a.id);
                                        state.data.selected_animation = AnimationStyle::Aurora;
                                        changed = true;
                                    }
                                }
                            }
                        });
                    ui.add_space(8.0);
                }
            }

            ui.add_space(28.0 + bot_in);
        });
    });

    if changed {
        state.persist();
    }
}

fn aurora_anim_row(
    ui: &mut Ui,
    name: &str,
    desc: &str,
    dur_ms: u16,
    accent: Color32,
    switch_t: f32,
    palette: &Palette,
) -> bool {
    use crate::ui::widgets::toggle_switch_animated;
    let mut toggled = false;
    let inner_w = (ui.available_width() - 16.0).max(150.0);
    let text_w = (inner_w - 60.0).max(90.0);
    egui::Frame::new()
        .fill(palette.surface_subtle)
        .corner_radius(10.0)
        .inner_margin(egui::Margin::symmetric(8, 7))
        .show(ui, |ui| {
            ui.set_width(inner_w);
            ui.horizontal(|ui| {
                ui.allocate_ui(vec2(text_w, 34.0), |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(text_w);
                        ui.label(bold_text(name, 12.0, palette.text));
                        let dur_label = if dur_ms >= 1000 {
                            format!("{desc} ({:.1}s)", dur_ms as f32 / 1000.0)
                        } else {
                            format!("{desc} ({dur_ms}ms)")
                        };
                        ui.add(egui::Label::new(RichText::new(dur_label).size(10.0).color(palette.text_muted)).wrap());
                    });
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let sw = toggle_switch_animated(
                        ui,
                        switch_t,
                        accent,
                        if palette.is_dark { Color32::from_rgb(56, 56, 62) } else { Color32::from_rgb(218, 222, 228) },
                        true,
                    );
                    if sw.clicked() {
                        toggled = true;
                    }
                });
            });
        });
    ui.add_space(5.0);
    toggled
}

fn simple_toggle_row(
    ui: &mut Ui,
    icon: Icon,
    title: &str,
    sub: &str,
    value: bool,
    palette: &Palette,
) -> bool {
    let text_w = (ui.available_width() - 30.0 - 8.0 - 62.0).max(110.0);
    let mut clicked = false;
    ui.horizontal(|ui| {
        let (ir, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
        ui.painter().circle_filled(ir.center(), 15.0, palette.accent_tint20);
        paint_icon(ui.painter(), icon, ir.center(), 15.0, palette.accent);
        ui.allocate_ui(vec2(text_w, 34.0), |ui| {
            ui.vertical(|ui| {
                ui.set_width(text_w);
                ui.label(bold_text(title, 13.5, palette.text_strong));
                ui.add(egui::Label::new(RichText::new(sub).size(10.8).color(palette.text_subtle)).wrap());
            });
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let sw = toggle_switch(
                ui,
                value,
                palette.accent,
                if palette.is_dark { Color32::from_rgb(56, 56, 62) } else { Color32::from_rgb(214, 218, 224) },
                true,
            );
            if sw.clicked() {
                clicked = true;
            }
        });
    });
    clicked
}

/// Dedicated Card Customisation screen with live preview product card, native segmented presets, shape, density & 20 toggles.
pub fn render_card_customisation(
    ui: &mut Ui,
    state: &mut AppState,
    loader: &mut ImageLoader,
    palette: &Palette,
) {
    let full = ui.available_rect_before_wrap();
    let bot_in = safe_bottom(ui);
    ui.painter().rect_filled(full, CornerRadius::ZERO, palette.bg);
    let (back, _) = screen_header(
        ui,
        "Card Customisation",
        palette.surface,
        palette.text_strong,
        Some(palette.border_strong),
        None,
    );
    if back {
        state.haptic(HapticEvent::Light);
        state.close_overlay();
        return;
    }

    let on_accent = if 0.299 * (palette.accent.r() as f32) + 0.587 * (palette.accent.g() as f32) + 0.114 * (palette.accent.b() as f32) > 182.0 {
        Color32::BLACK
    } else {
        Color32::WHITE
    };

    ScrollArea::vertical().id_salt("card_cust_scroll").show(ui, |ui| {
        egui::Frame::new().inner_margin(14.0).show(ui, |ui| {
            // Live Preview Card at the very top
            ui.horizontal(|ui| {
                ui.label(bold_text("Live Preview", 14.0, palette.text_muted));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(bold_text(format!("{} / 20 active", state.data.card_config.enabled_count()), 12.0, palette.accent));
                });
            });
            ui.add_space(6.0);
            if let Some(sample) = crate::data::find_product("5p").or_else(|| crate::data::PRODUCTS.first()) {
                let preview_w = (ui.available_width()).min(392.0);
                ui.vertical_centered(|ui| {
                    crate::ui::home::render_product_card_full(ui, state, loader, palette, sample, preview_w, 0);
                });
            }
            ui.add_space(14.0);

            // Detect active preset so segmented trough highlights the true current state
            let cfg_count = state.data.card_config.enabled_count();
            let active_preset = if cfg_count == 20 {
                2u8
            } else if cfg_count <= 4
                && state.data.card_config.show_price
                && state.data.card_config.show_volume
                && state.data.card_config.show_add_btn
                && state.data.card_config.show_select_btn
            {
                1u8
            } else {
                0u8
            };

            // Native Profile-style segmented pill trough for quick presets
            let mut changed = false;
            let trough_h = 46.0;
            let trough_bg = if palette.is_dark { Color32::BLACK } else { Color32::from_rgb(240, 240, 240) };
            let (tr, _) = ui.allocate_exact_size(vec2(ui.available_width(), trough_h), Sense::hover());
            ui.painter().rect_filled(tr, CornerRadius::same(23), trough_bg);
            let slot_w = (tr.width() - 8.0) / 3.0;
            for (idx, (lbl, code)) in [("Default", 0u8), ("Minimal", 1), ("All On", 2)].into_iter().enumerate() {
                let active = active_preset == code;
                let pr = Rect::from_min_size(pos2(tr.left() + 4.0 + idx as f32 * slot_w, tr.top() + 4.0), vec2(slot_w, trough_h - 8.0));
                let resp = ui.interact(pr, ui.scope_id().with(("card_preset", code)), Sense::click());
                if active {
                    ui.painter().rect_filled(pr, CornerRadius::same(19), palette.accent);
                }
                let fg = if active { on_accent } else { palette.text_muted };
                ui.painter().text(pr.center(), Align2::CENTER_CENTER, lbl, bold_font(12.8), fg);
                if resp.clicked() {
                    state.haptic(HapticEvent::Selection);
                    match code {
                        0 => state.data.card_config = crate::data::CardCustomization::default(),
                        1 => state.data.card_config = crate::data::CardCustomization {
                            show_price: true, show_volume: true, show_add_btn: true, show_select_btn: true,
                            show_mrp_strike: false, show_discount_badge: false, show_wishlist_btn: false,
                            ..Default::default()
                        },
                        _ => {
                            let c = &mut state.data.card_config;
                            c.show_price = true; c.show_mrp_strike = true; c.show_discount_badge = true;
                            c.show_volume = true; c.show_unit_price = true; c.show_veg_non_veg = true;
                            c.show_category_label = true; c.show_item_type = true; c.show_origin = true;
                            c.show_rating = true; c.show_freshness = true; c.show_protein = true;
                            c.show_calories = true; c.show_certification = true; c.show_description = true;
                            c.show_wishlist_btn = true; c.show_add_btn = true; c.show_select_btn = true;
                            c.show_ribbon = true; c.show_stock_dot = true;
                        }
                    }
                    changed = true;
                }
            }
            ui.add_space(12.0);

            // Shape & Density selectors in native ThemeOptions-style trough boxes
            egui::Frame::new().fill(palette.surface_subtle).corner_radius(20.0).inner_margin(14.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(bold_text("Corner Shape", 13.5, palette.text_strong));
                ui.add_space(8.0);
                let cs_all = crate::data::CardCornerStyle::ALL;
                let (csr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
                ui.painter().rect_filled(csr, CornerRadius::same(12), trough_bg);
                let csw = (csr.width() - 6.0) / cs_all.len() as f32;
                for (i, &cs) in cs_all.iter().enumerate() {
                    let active = state.data.card_config.corner_style == cs;
                    let pr = Rect::from_min_size(pos2(csr.left() + 3.0 + i as f32 * csw, csr.top() + 3.0), vec2(csw, 34.0));
                    let resp = ui.interact(pr, ui.scope_id().with(("cs_opt", i)), Sense::click());
                    if active {
                        ui.painter().rect_filled(pr, CornerRadius::same(9), palette.accent);
                    }
                    ui.painter().text(pr.center(), Align2::CENTER_CENTER, cs.label(), bold_font(12.0), if active { on_accent } else { palette.text });
                    if resp.clicked() {
                        state.haptic(HapticEvent::Tick);
                        state.data.card_config.corner_style = cs;
                        changed = true;
                    }
                }
                ui.add_space(12.0);
                ui.label(bold_text("Card Density", 13.5, palette.text_strong));
                ui.add_space(8.0);
                let d_all = crate::data::CardDensity::ALL;
                let (dr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
                ui.painter().rect_filled(dr, CornerRadius::same(12), trough_bg);
                let dw = (dr.width() - 6.0) / d_all.len() as f32;
                for (i, &d) in d_all.iter().enumerate() {
                    let active = state.data.card_config.density == d;
                    let pr = Rect::from_min_size(pos2(dr.left() + 3.0 + i as f32 * dw, dr.top() + 3.0), vec2(dw, 34.0));
                    let resp = ui.interact(pr, ui.scope_id().with(("d_opt", i)), Sense::click());
                    if active {
                        ui.painter().rect_filled(pr, CornerRadius::same(9), palette.accent);
                    }
                    ui.painter().text(pr.center(), Align2::CENTER_CENTER, d.label(), bold_font(12.0), if active { on_accent } else { palette.text });
                    if resp.clicked() {
                        state.haptic(HapticEvent::Tick);
                        state.data.card_config.density = d;
                        changed = true;
                    }
                }
            });
            ui.add_space(12.0);

            macro_rules! toggle_group {
                ($heading:expr, [$(($ic:expr, $title:expr, $sub:expr, $field:ident)),+ $(,)?]) => {
                    egui::Frame::new().fill(palette.surface_subtle).corner_radius(20.0).inner_margin(14.0).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(bold_text($heading, 14.5, palette.text_strong));
                        ui.add_space(10.0);
                        $(
                            if simple_toggle_row(ui, $ic, $title, $sub, state.data.card_config.$field, palette) {
                                state.haptic(HapticEvent::Selection);
                                state.data.card_config.$field = !state.data.card_config.$field;
                                changed = true;
                            }
                            ui.add_space(9.0);
                        )+
                    });
                    ui.add_space(12.0);
                };
            }

            toggle_group!("Pricing & Pack", [
                (Icon::Wallet, "Price", "Display final discounted sale price", show_price),
                (Icon::Pricetag, "MRP Strikethrough", "Show original crossed-out price", show_mrp_strike),
                (Icon::Flash, "Discount % Badge", "Top-left savings pill on discounted items", show_discount_badge),
                (Icon::Layers, "Volume / Pack Size", "Weight or pack count (ON by default)", show_volume),
                (Icon::StatsChart, "Unit Sale Price", "₹/g or ₹/ml Legal Metrology hint", show_unit_price),
            ]);

            toggle_group!("Food, Nutrition & Badges", [
                (Icon::Shield, "FSSAI Veg / Non-Veg", "Green/red dietary square symbol", show_veg_non_veg),
                (Icon::Diamond, "Protein Highlight", "Total protein grams per pack", show_protein),
                (Icon::Pulse, "Calorie Badge", "Total kcal energy per pack", show_calories),
                (Icon::Star, "Rating Stars", "Customer score out of 5.0", show_rating),
                (Icon::CheckCircle, "Certification", "PDO / Organic / FSSAI mark", show_certification),
                (Icon::Clock, "Freshness / Shelf Life", "Days remaining until expiry", show_freshness),
            ]);

            toggle_group!("Labels & Metadata", [
                (Icon::Layers, "Category Label", "Premium / New Collection / Casual / Daily", show_category_label),
                (Icon::Pricetag, "Item Type", "Seafood, Flowers, Spices, Dairy, etc.", show_item_type),
                (Icon::Globe, "Origin Region", "India, Japan, Italy, France, etc.", show_origin),
                (Icon::TextAa, "Short Description", "One-line tasting / sourcing summary", show_description),
                (Icon::Sparkles, "Top Ribbon Tag", "RESERVE / NEW / PICK badge", show_ribbon),
                (Icon::Check, "Live Stock Dot", "Green in-stock availability dot", show_stock_dot),
            ]);

            toggle_group!("Action Buttons", [
                (Icon::Heart, "Wishlist Heart", "Save favorite items directly from card", show_wishlist_btn),
                (Icon::Cart, "Quick Add (+) Button", "One-tap add to cart on every card", show_add_btn),
                (Icon::Sparkles, "Select for AI Button", "Select products to pass into the AI Agent", show_select_btn),
            ]);

            if changed {
                state.persist();
            }
            ui.add_space(32.0 + bot_in);
        });
    });
}

/// Dedicated Pro Customisations screen: equal-height 6 Layout Modes, Collapse Banner, and extra Minimal Category Strip selectors.
pub fn render_pro_customisations(ui: &mut Ui, state: &mut AppState, palette: &Palette) {
    let full = ui.available_rect_before_wrap();
    let bot_in = safe_bottom(ui);
    ui.painter().rect_filled(full, CornerRadius::ZERO, palette.bg);
    let (back, _) = screen_header(
        ui,
        "Pro Customisations",
        palette.surface,
        palette.text_strong,
        Some(palette.border_strong),
        None,
    );
    if back {
        state.haptic(HapticEvent::Light);
        state.close_overlay();
        return;
    }

    let mut changed = false;
    ScrollArea::vertical().id_salt("pro_cust_scroll").show(ui, |ui| {
        egui::Frame::new().inner_margin(14.0).show(ui, |ui| {
            // Layout Selector (1 / 2 / 3 / 4 Col, Compact Horizontal, Tree View) with uniform equal-height cards
            egui::Frame::new().fill(palette.surface_subtle).corner_radius(20.0).inner_margin(14.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(bold_text("Product Layout Mode", 15.5, palette.text_strong));
                ui.label(RichText::new("Switch between classic cards, 2/3/4-column grids, compact rows, or Category / Type / Product tree.").size(11.5).color(palette.text_subtle));
                ui.add_space(12.0);
                let col_w = ((ui.available_width() - 10.0) * 0.5).max(120.0);
                let card_h = 74.0;
                for (pair_i, pair) in crate::data::ProductLayoutMode::ALL.chunks(2).enumerate() {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                        for (col_i, &mode) in pair.iter().enumerate() {
                            let active = state.data.layout_mode == mode;
                            let (cr, resp) = ui.allocate_exact_size(vec2(col_w, card_h), Sense::click());
                            let fill = if active {
                                palette.accent_tint15
                            } else if palette.is_dark {
                                Color32::from_rgba_unmultiplied(0, 0, 0, 82)
                            } else {
                                Color32::WHITE
                            };
                            let stroke = if active {
                                Stroke::new(1.8, palette.accent)
                            } else {
                                Stroke::new(1.0, palette.border)
                            };
                            let p = ui.painter();
                            p.rect_filled(cr, CornerRadius::same(14), fill);
                            p.rect_stroke(cr, CornerRadius::same(14), stroke, egui::StrokeKind::Inside);

                            if active {
                                let dc = pos2(cr.right() - 16.0, cr.top() + 16.0);
                                p.circle_filled(dc, 8.0, palette.accent);
                                paint_icon(p, Icon::Check, dc, 9.5, Color32::WHITE);
                            }

                            let text_inner = Rect::from_min_max(
                                pos2(cr.left() + 12.0, cr.top() + 11.0),
                                pos2(cr.right() - if active { 28.0 } else { 12.0 }, cr.bottom() - 8.0),
                            );
                            let mut cui = ui.new_child(egui::UiBuilder::new().max_rect(text_inner));
                            cui.vertical(|ui| {
                                ui.label(bold_text(mode.label(), 13.0, if active { palette.accent } else { palette.text_strong }));
                                ui.add_space(3.0);
                                ui.add(egui::Label::new(RichText::new(mode.subtitle()).size(10.5).color(palette.text_subtle)).wrap());
                            });

                            let _ = (pair_i, col_i);
                            if resp.clicked() {
                                state.haptic(HapticEvent::Selection);
                                state.data.layout_mode = mode;
                                state.data.selected_ui = UiStyle::Pro;
                                state.last_home_scroll_y = 0.0;
                                changed = true;
                            }
                        }
                    });
                    ui.add_space(10.0);
                }
            });
            ui.add_space(12.0);

            // Header Cleanup
            egui::Frame::new().fill(palette.surface_subtle).corner_radius(20.0).inner_margin(14.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(bold_text("Header & Chrome", 15.5, palette.text_strong));
                ui.add_space(10.0);
                if simple_toggle_row(ui, Icon::Layers, "Collapse Banner on Scroll", "Pin Search + Category Strip to top while scrolling", state.data.collapse_banner_on_scroll, palette) {
                    state.haptic(HapticEvent::Selection);
                    state.data.collapse_banner_on_scroll = !state.data.collapse_banner_on_scroll;
                    changed = true;
                }
                ui.add_space(9.0);
                if simple_toggle_row(ui, Icon::Sparkles, "Persistent AI Pill", "Keep the expandable AI Agent pill above the menu button", state.data.show_ai_pill, palette) {
                    state.haptic(HapticEvent::Selection);
                    state.data.show_ai_pill = !state.data.show_ai_pill;
                    changed = true;
                }
            });
            ui.add_space(12.0);

            // Minimal Category Strip Customization (base + extra Pro selectors)
            egui::Frame::new().fill(palette.surface_subtle).corner_radius(20.0).inner_margin(14.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(bold_text("Minimal Category Strip", 15.5, palette.text_strong));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let lbl = "Enable All Pro";
                        let tw = ui.painter().layout_no_wrap(lbl.to_owned(), bold_font(11.5), palette.accent).size().x + 20.0;
                        let (br, bresp) = ui.allocate_exact_size(vec2(tw, 28.0), Sense::click());
                        ui.painter().rect_filled(br, CornerRadius::same(14), palette.accent_tint15);
                        ui.painter().rect_stroke(br, CornerRadius::same(14), Stroke::new(1.0, palette.accent_tint20), egui::StrokeKind::Inside);
                        ui.painter().text(br.center(), Align2::CENTER_CENTER, lbl, bold_font(11.5), palette.accent);
                        if bresp.clicked() {
                            state.haptic(HapticEvent::Selection);
                            let sc = &mut state.data.strip_config;
                            sc.enabled = true; sc.show_sort = true; sc.show_item_types = true;
                            sc.show_price_ranges = true; sc.show_dietary = true; sc.show_high_protein = true;
                            sc.show_low_calorie = true; sc.show_certified = true; sc.show_discount_filter = true;
                            sc.show_top_rated = true; sc.show_origin_filter = true; sc.show_selected_only = true;
                            sc.show_count_badge = true; sc.show_clear_btn = true;
                            changed = true;
                        }
                    });
                });
                ui.add_space(10.0);
                macro_rules! strip_tgl {
                    ($ic:expr, $title:expr, $sub:expr, $field:ident) => {
                        if simple_toggle_row(ui, $ic, $title, $sub, state.data.strip_config.$field, palette) {
                            state.haptic(HapticEvent::Tick);
                            state.data.strip_config.$field = !state.data.strip_config.$field;
                            changed = true;
                        }
                        ui.add_space(8.0);
                    };
                }
                strip_tgl!(Icon::Menu, "Show Category Strip", "Scrollable filter row directly below search bar", enabled);
                strip_tgl!(Icon::StatsChart, "Sort Selector", "Price, Protein, Calories, Discount, Rating", show_sort);
                strip_tgl!(Icon::Pricetag, "Item Type Pills", "Seafood, Flowers, Meat, Spices, Fruits & all 18 types", show_item_types);
                strip_tgl!(Icon::Wallet, "Price Range Selector", "<₹500, ₹500–2k, ₹2k–10k, >₹10k", show_price_ranges);
                strip_tgl!(Icon::Shield, "Dietary Filter", "All / Veg / Non-Veg FSSAI switch", show_dietary);
                ui.add_space(2.0);
                ui.separator();
                ui.add_space(8.0);
                ui.label(bold_text("Pro Extra Selectors", 13.0, palette.accent));
                ui.add_space(8.0);
                strip_tgl!(Icon::Diamond, "High Protein Pill", "Filter high-protein packs quickly", show_high_protein);
                strip_tgl!(Icon::Pulse, "Low Calorie Pill", "Filter light under 220 kcal/100g options", show_low_calorie);
                strip_tgl!(Icon::CheckCircle, "Certified / Organic", "Only show certified specialty items", show_certified);
                strip_tgl!(Icon::Flash, "15%+ Off Deals", "Quick filter for discounted items", show_discount_filter);
                strip_tgl!(Icon::Star, "4.6+ Top Rated", "Highlight highest-rated reserve items", show_top_rated);
                strip_tgl!(Icon::Globe, "Origin Region Picker", "Filter by India, Japan, Italy, France, etc.", show_origin_filter);
                strip_tgl!(Icon::Sparkles, "Selected-for-AI Pill", "Show only products selected for the AI Agent", show_selected_only);
                strip_tgl!(Icon::Layers, "Result Count Badge", "Live matching product counter chip", show_count_badge);
                strip_tgl!(Icon::Close, "Quick Reset Button", "One-tap clear active strip filters", show_clear_btn);
            });
            ui.add_space(32.0 + bot_in);
        });
    });

    if changed {
        state.persist();
    }
}


