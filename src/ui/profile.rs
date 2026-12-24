use egui::{Color32, FontId, RichText, ScrollArea, Sense, Stroke, Ui, vec2};

use crate::data::constants::{APP_BUILD, APP_NAME, APP_VERSION};
use crate::data::find_product;
use crate::email_service::generate_otp;
use crate::formatters::format_inr;
use crate::i18n::tr;
use crate::image_loader::{ImageLoader, query_url};
use crate::state::{AppState, LoginStep, Overlay, ProfileTab};
use crate::theme::{Palette, alpha};
use crate::ui::icons::{Icon, paint_icon};
use crate::ui::widgets::{card_frame, paint_cached_image, paint_vertical_gradient, pill_button, screen_header};

const GREEN: Color32 = Color32::from_rgb(76, 175, 80);
const RED: Color32 = Color32::from_rgb(244, 67, 54);

pub fn render_profile(
    ui: &mut Ui,
    tab: ProfileTab,
    state: &mut AppState,
    loader: &mut ImageLoader,
    palette: &Palette,
) {
    let t = tr(state.data.selected_language);
    let rect = ui.available_rect_before_wrap();
    ui.painter().rect_filled(rect, 0.0, palette.bg);

    // Theme-aware header gradient (fixes JS hardcoded orange under Space theme)
    let hdr_rect = egui::Rect::from_min_size(rect.min, vec2(rect.width(), 196.0));
    paint_vertical_gradient(
        ui.painter(),
        hdr_rect,
        alpha(palette.accent, if palette.is_dark { 170 } else { 225 }),
        palette.bg,
    );

    let (back, edit) = screen_header(ui, t.profile, Color32::TRANSPARENT, Color32::WHITE, None, Some(Icon::Pencil));
    if back {
        state.close_overlay();
        return;
    }
    if edit {
        state.open_overlay(Overlay::EditProfile);
        return;
    }

    ScrollArea::vertical().show(ui, |ui| {
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(16, 4))
            .show(ui, |ui| {
                // Avatar & identity card
                ui.vertical_centered(|ui| {
                    let (av_rect, _) = ui.allocate_exact_size(vec2(78.0, 78.0), Sense::hover());
                    if let Some(ref url) = state.data.avatar_url {
                        if !url.is_empty() {
                            paint_cached_image(ui, loader, url, av_rect, 39.0, 255, 220, alpha(Color32::WHITE, 45));
                        } else {
                            ui.painter().circle_filled(av_rect.center(), 39.0, alpha(Color32::WHITE, 50));
                            paint_icon(ui.painter(), Icon::Person, av_rect.center(), 42.0, Color32::WHITE);
                        }
                    } else {
                        ui.painter().circle_filled(av_rect.center(), 39.0, alpha(Color32::WHITE, 50));
                        paint_icon(ui.painter(), Icon::Person, av_rect.center(), 42.0, Color32::WHITE);
                    }
                    ui.painter().circle_stroke(av_rect.center(), 39.0, Stroke::new(2.0, Color32::WHITE));
                    ui.add_space(8.0);
                    ui.label(RichText::new(&state.data.account_name).size(20.0).strong().color(palette.text_strong));
                    let email_txt = if state.data.account_email.is_empty() {
                        "Tap below to sign in or continue as guest"
                    } else {
                        &state.data.account_email
                    };
                    ui.label(RichText::new(email_txt).size(12.0).color(palette.text_muted));
                });

                ui.add_space(16.0);
                // Tabs
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
                    let w = (ui.available_width() - 16.0) / 3.0;
                    for (pt, lbl) in [
                        (ProfileTab::Orders, t.orders),
                        (ProfileTab::Wishlist, t.wishlist),
                        (ProfileTab::Account, t.account),
                    ] {
                        let active = tab == pt;
                        let bg = if active { palette.accent } else { palette.surface };
                        let fg = if active { Color32::WHITE } else { palette.text };
                        if pill_button(ui, w, 38.0, bg, fg, Some(palette.border), None, lbl, 19.0).clicked() {
                            state.overlay = Overlay::Profile(pt);
                        }
                    }
                });

                ui.add_space(14.0);
                match tab {
                    ProfileTab::Orders => render_orders_tab(ui, state, loader, palette),
                    ProfileTab::Wishlist => render_wishlist_tab(ui, state, loader, palette),
                    ProfileTab::Account => render_account_tab(ui, state, loader, palette),
                }
                ui.add_space(32.0);
            });
    });
}

fn render_orders_tab(ui: &mut Ui, state: &mut AppState, loader: &mut ImageLoader, palette: &Palette) {
    if state.data.orders.is_empty() {
        empty_placeholder(ui, Icon::Receipt, "No orders yet", "Place an order from your cart to track deliveries here.", palette);
        return;
    }
    let orders = state.data.orders.clone();
    for (idx, order) in orders.iter().enumerate() {
        card_frame(palette, state.data.selected_ui, palette.surface, 16).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let resp = ui
                .horizontal(|ui| {
                    if let Some(first) = order.items.first() {
                        let (ir, _) = ui.allocate_exact_size(vec2(52.0, 52.0), Sense::hover());
                        paint_cached_image(ui, loader, &query_url(&first.image_query, false), ir, 10.0, 255, 160, palette.surface_subtle);
                    }
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&order.id).size(13.0).strong().color(palette.text_strong));
                        ui.label(
                            RichText::new(format!("{} • {} items", order.date_label, order.items.len()))
                                .size(12.0)
                                .color(palette.text_muted),
                        );
                        ui.label(
                            RichText::new(format!("Est. Delivery: {}", order.delivery_date_label))
                                .size(11.0)
                                .color(GREEN),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format_inr(order.total)).size(15.0).strong().color(palette.accent));
                    });
                })
                .response
                .interact(Sense::click());
            if resp.clicked() {
                state.open_overlay(Overlay::OrderDetails(idx));
            }
        });
        ui.add_space(10.0);
    }
}

fn render_wishlist_tab(ui: &mut Ui, state: &mut AppState, loader: &mut ImageLoader, palette: &Palette) {
    if state.data.wishlist_ids.is_empty() {
        empty_placeholder(ui, Icon::HeartOutline, "Your wishlist is empty", "Tap the heart on any product to save it here.", palette);
        return;
    }
    let ids = state.data.wishlist_ids.clone();
    for id in ids {
        if let Some(p) = find_product(&id) {
            card_frame(palette, state.data.selected_ui, palette.surface, 14).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (ir, ir_resp) = ui.allocate_exact_size(vec2(56.0, 56.0), Sense::click());
                    paint_cached_image(ui, loader, &query_url(p.image_query, false), ir, 10.0, 255, 180, palette.surface_subtle);
                    if ir_resp.clicked() {
                        state.open_overlay(Overlay::ProductDetails(p.id));
                    }
                    ui.vertical(|ui| {
                        ui.label(RichText::new(p.name).size(14.0).strong().color(palette.text_strong));
                        ui.label(RichText::new(format!("{} • {}", format_inr(p.discounted_price()), p.volume)).size(12.0).color(palette.accent));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if pill_button(ui, 38.0, 34.0, alpha(RED, 28), RED, None, Some(Icon::Trash), "", 10.0).clicked() {
                            state.toggle_wishlist(p);
                        }
                        if pill_button(ui, 64.0, 34.0, palette.accent, Color32::WHITE, None, Some(Icon::Cart), "", 10.0).clicked() {
                            state.add_or_increment_cart(p);
                        }
                    });
                });
            });
            ui.add_space(8.0);
        }
    }
}

fn render_account_tab(ui: &mut Ui, state: &mut AppState, loader: &mut ImageLoader, palette: &Palette) {
    let t = tr(state.data.selected_language);
    let logged_in = !state.data.account_email.is_empty();

    if !logged_in {
        card_frame(palette, state.data.selected_ui, palette.surface, 16).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("Account Access").size(16.0).strong().color(palette.text_strong));
            ui.label(RichText::new("Sign in with email OTP or continue as a guest.").size(12.0).color(palette.text_muted));
            ui.add_space(10.0);
            if pill_button(ui, ui.available_width(), 44.0, palette.accent, Color32::WHITE, None, Some(Icon::Mail), "Sign In / Create Account", 22.0).clicked() {
                state.open_overlay(Overlay::Signup);
            }
        });
        ui.add_space(12.0);
    }

    // Settings navigation rows
    let rows: &[(Icon, &str, &str, u8)] = &[
        (Icon::Brush, t.choose_theme, palette.def.name, 0),
        (Icon::Language, t.language_settings, state.data.selected_language.label(), 1),
        (Icon::Bell, t.notifications, "Manage alert preferences", 2),
        (Icon::Pencil, "Edit Profile", "Update name & avatar", 3),
    ];
    for (ic, title, sub, code) in rows {
        let resp = card_frame(palette, state.data.selected_ui, palette.surface, 14)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (ir, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
                    ui.painter().circle_filled(ir.center(), 17.0, palette.accent_tint10);
                    paint_icon(ui.painter(), *ic, ir.center(), 18.0, palette.accent);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(*title).size(14.0).strong().color(palette.text_strong));
                        ui.label(RichText::new(*sub).size(11.0).color(palette.text_muted));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (cr, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
                        paint_icon(ui.painter(), Icon::ChevronRight, cr.center(), 16.0, palette.text_muted);
                    });
                });
            })
            .response
            .interact(Sense::click());
        if resp.clicked() {
            match *code {
                0 => state.open_overlay(Overlay::ThemeOptions),
                1 => state.open_overlay(Overlay::Language),
                2 => state.open_overlay(Overlay::Notifications),
                _ => state.open_overlay(Overlay::EditProfile),
            }
        }
        ui.add_space(8.0);
    }

    // Live Image Cache Diagnostics & App Info (Rust showcase!)
    let stats = loader.stats();
    let hit_rate = if stats.hits + stats.misses > 0 {
        (stats.hits as f64 / (stats.hits + stats.misses) as f64) * 100.0
    } else {
        100.0
    };
    ui.add_space(6.0);
    card_frame(palette, state.data.selected_ui, palette.surface, 16).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new("Image Cache & Engine").size(15.0).strong().color(palette.text_strong));
        ui.add_space(6.0);
        info_line(ui, "Engine", "Pure Rust (egui/eframe)", palette);
        info_line(ui, "GPU Textures (L1)", &format!("{} / 160", stats.memory_textures), palette);
        info_line(ui, "Disk Cache (L2)", &format!("{} files • {:.2} MB", stats.disk_files, stats.disk_bytes as f64 / (1024.0 * 1024.0)), palette);
        info_line(ui, "Cache Hit Rate", &format!("{hit_rate:.1}% ({} workers)", stats.active_workers), palette);
        info_line(ui, "App Version", &format!("{APP_NAME} v{APP_VERSION} ({APP_BUILD})"), palette);
        info_line(ui, "Device ID", &state.data.device_id, palette);
        ui.add_space(10.0);
        ui.columns(2, |cols| {
            let w0 = cols[0].available_width();
            if pill_button(&mut cols[0], w0, 38.0, palette.accent_tint10, palette.accent, Some(palette.accent), Some(Icon::Sparkles), "Retry Failed", 12.0).clicked() {
                loader.retry_failed();
                state.show_toast("Image Loader", "Queued failed images for retry.", false);
            }
            let w1 = cols[1].available_width();
            if pill_button(&mut cols[1], w1, 38.0, alpha(RED, 28), RED, Some(RED), Some(Icon::Trash), "Clear Cache", 12.0).clicked() {
                loader.clear_cache();
                state.show_toast("Cache Cleared", "Freed L1 GPU and L2 disk image caches.", false);
            }
        });
    });

    ui.add_space(12.0);
    if pill_button(ui, ui.available_width(), 44.0, alpha(RED, 26), RED, Some(RED), Some(Icon::Logout), t.logout, 22.0).clicked() {
        state.open_overlay(Overlay::LogoutConfirm);
    }
}

fn info_line(ui: &mut Ui, k: &str, v: &str, palette: &Palette) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(k).size(12.0).color(palette.text_muted));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(v).size(12.0).strong().color(palette.text_strong));
        });
    });
    ui.add_space(3.0);
}

fn empty_placeholder(ui: &mut Ui, icon: Icon, title: &str, sub: &str, palette: &Palette) {
    ui.vertical_centered(|ui| {
        ui.add_space(60.0);
        let (ir, _) = ui.allocate_exact_size(vec2(54.0, 54.0), Sense::hover());
        paint_icon(ui.painter(), icon, ir.center(), 42.0, palette.text_muted);
        ui.add_space(10.0);
        ui.label(RichText::new(title).size(16.0).strong().color(palette.text_strong));
        ui.label(RichText::new(sub).size(12.0).color(palette.text_muted));
    });
}

pub fn render_edit_profile(ui: &mut Ui, state: &mut AppState, palette: &Palette) {
    let rect = ui.available_rect_before_wrap();
    ui.painter().rect_filled(rect, 0.0, palette.bg);
    let (back, _) = screen_header(ui, "Edit Profile", palette.surface, palette.text_strong, Some(palette.border), None);
    if back {
        state.close_overlay();
        return;
    }

    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(18, 20))
        .show(ui, |ui| {
            ui.label(RichText::new("Display Name").size(13.0).color(palette.text_muted));
            ui.add_space(4.0);
            ui.add(
                egui::TextEdit::singleline(&mut state.edit_name_buf)
                    .hint_text("Your name")
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(14.0);
            ui.label(RichText::new("Avatar Image URL (optional)").size(13.0).color(palette.text_muted));
            ui.add_space(4.0);
            ui.add(
                egui::TextEdit::singleline(&mut state.edit_avatar_buf)
                    .hint_text("https://...")
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(24.0);
            if pill_button(ui, ui.available_width(), 48.0, palette.accent, Color32::WHITE, None, Some(Icon::Check), "Save Changes", 24.0).clicked() {
                let name = state.edit_name_buf.trim();
                if name.is_empty() {
                    state.show_toast("Invalid Name", "Display name cannot be empty.", true);
                } else {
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

pub fn render_logout_confirm(ui: &mut Ui, state: &mut AppState, palette: &Palette) {
    let rect = ui.available_rect_before_wrap();
    ui.painter().rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(0, 0, 0, 175));
    let card_r = egui::Rect::from_center_size(rect.center(), vec2((rect.width() - 48.0).min(340.0), 220.0));
    ui.painter().rect_filled(card_r, 20.0, palette.surface);
    ui.painter().rect_stroke(card_r, 20.0, Stroke::new(1.0, palette.border), egui::StrokeKind::Inside);

    ui.scope_builder(egui::UiBuilder::new().max_rect(card_r.shrink(20.0)), |ui| {
        ui.vertical_centered(|ui| {
            let (ir, _) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::hover());
            ui.painter().circle_filled(ir.center(), 24.0, alpha(RED, 35));
            paint_icon(ui.painter(), Icon::Logout, ir.center(), 24.0, RED);
            ui.add_space(10.0);
            ui.label(RichText::new("Confirm Logout").size(19.0).strong().color(palette.text_strong));
            ui.label(RichText::new("This clears local account info, cart, and order history.").size(12.0).color(palette.text_muted));
            ui.add_space(18.0);
            ui.columns(2, |cols| {
                let w0 = cols[0].available_width();
                if pill_button(&mut cols[0], w0, 42.0, palette.surface_subtle, palette.text, None, None, "Cancel", 21.0).clicked() {
                    state.close_overlay();
                }
                let w1 = cols[1].available_width();
                if pill_button(&mut cols[1], w1, 42.0, RED, Color32::WHITE, None, None, "Logout", 21.0).clicked() {
                    state.logout();
                    state.overlay = Overlay::None;
                }
            });
        });
    });
}

pub fn render_signup(ui: &mut Ui, state: &mut AppState, palette: &Palette) {
    let rect = ui.available_rect_before_wrap();
    paint_vertical_gradient(ui.painter(), rect, palette.accent, palette.bg);
    let (back, _) = screen_header(ui, "Welcome to Quake", Color32::TRANSPARENT, Color32::WHITE, None, None);
    if back {
        state.close_overlay();
        return;
    }

    ui.vertical_centered(|ui| {
        ui.add_space(40.0);
        let (ir, _) = ui.allocate_exact_size(vec2(88.0, 88.0), Sense::hover());
        ui.painter().circle_filled(ir.center(), 44.0, alpha(Color32::WHITE, 45));
        paint_icon(ui.painter(), Icon::Rocket, ir.center(), 46.0, Color32::WHITE);
        ui.add_space(18.0);
        ui.label(RichText::new("Fresh Groceries & Qwik Coin").size(22.0).strong().color(Color32::WHITE));
        ui.label(
            RichText::new("Sign in with Email OTP or browse immediately as a Guest.")
                .size(13.0)
                .color(Color32::from_rgba_unmultiplied(255, 255, 255, 215)),
        );
        ui.add_space(36.0);
        let bw = (rect.width() - 48.0).min(340.0);
        if pill_button(ui, bw, 50.0, Color32::WHITE, palette.accent, None, Some(Icon::Mail), "Continue with Email", 25.0).clicked() {
            state.login_step = LoginStep::Email;
            state.login_otp_input.clear();
            state.open_overlay(Overlay::EmailLogin);
        }
        ui.add_space(12.0);
        // Working Guest login (fixes JS "Coming Soon" stub!)
        if pill_button(ui, bw, 50.0, Color32::from_rgba_unmultiplied(255, 255, 255, 36), Color32::WHITE, Some(Color32::WHITE), Some(Icon::Person), "Continue as Guest", 25.0).clicked() {
            state.data.account_name = "Guest".to_owned();
            state.data.account_email = "guest@quake.local".to_owned();
            state.persist();
            state.show_toast("Welcome", "Signed in as Guest.", false);
            state.overlay = Overlay::None;
        }
    });
}

pub fn render_email_login(ui: &mut Ui, state: &mut AppState, palette: &Palette) {
    let rect = ui.available_rect_before_wrap();
    ui.painter().rect_filled(rect, 0.0, palette.bg);
    let (back, _) = screen_header(ui, "Email Verification", palette.surface, palette.text_strong, Some(palette.border), None);
    if back {
        state.close_overlay();
        return;
    }

    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(20, 24))
        .show(ui, |ui| match state.login_step {
            LoginStep::Email => {
                ui.label(RichText::new("Enter your email").size(20.0).strong().color(palette.text_strong));
                ui.label(RichText::new("We will generate a local 6-digit demo OTP code.").size(12.0).color(palette.text_muted));
                ui.add_space(14.0);
                ui.add(
                    egui::TextEdit::singleline(&mut state.login_email)
                        .hint_text("you@example.com")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(20.0);
                if pill_button(ui, ui.available_width(), 48.0, palette.accent, Color32::WHITE, None, Some(Icon::Send), "Send OTP Code", 24.0).clicked() {
                    if !state.login_email.contains('@') || state.login_email.trim().len() < 5 {
                        state.show_toast("Invalid Email", "Enter a valid email address.", true);
                    } else {
                        let otp = generate_otp();
                        state.login_otp_expected = otp.clone();
                        state.login_step = LoginStep::Otp;
                        state.show_toast("OTP Generated", format!("Your verification code: {otp}"), false);
                    }
                }
            }
            LoginStep::Otp => {
                ui.label(RichText::new("Enter 6-digit OTP").size(20.0).strong().color(palette.text_strong));
                ui.label(
                    RichText::new(format!("Demo OTP for {}: {}", state.login_email, state.login_otp_expected))
                        .size(12.0)
                        .color(palette.accent),
                );
                ui.add_space(14.0);
                ui.add(
                    egui::TextEdit::singleline(&mut state.login_otp_input)
                        .hint_text("123456")
                        .font(FontId::proportional(22.0))
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(20.0);
                if pill_button(ui, ui.available_width(), 48.0, palette.accent, Color32::WHITE, None, Some(Icon::Check), "Verify Code", 24.0).clicked() {
                    if state.login_otp_input.trim() == state.login_otp_expected {
                        state.login_step = LoginStep::Setup;
                        if state.login_name.is_empty() {
                            state.login_name = state
                                .login_email
                                .split('@')
                                .next()
                                .unwrap_or("Quake User")
                                .to_owned();
                        }
                    } else {
                        state.show_toast("Wrong Code", "Check the 6-digit OTP shown above.", true);
                    }
                }
            }
            LoginStep::Setup => {
                ui.label(RichText::new("Complete Profile").size(20.0).strong().color(palette.text_strong));
                ui.add_space(12.0);
                ui.label(RichText::new("Display Name").size(12.0).color(palette.text_muted));
                ui.add(egui::TextEdit::singleline(&mut state.login_name).desired_width(f32::INFINITY));
                ui.add_space(10.0);
                ui.label(RichText::new("Avatar URL (optional)").size(12.0).color(palette.text_muted));
                ui.add(egui::TextEdit::singleline(&mut state.login_avatar_url).desired_width(f32::INFINITY));
                ui.add_space(20.0);
                if pill_button(ui, ui.available_width(), 48.0, GREEN, Color32::WHITE, None, Some(Icon::CheckCircle), "Finish Sign In", 24.0).clicked() {
                    state.data.account_email = state.login_email.trim().to_owned();
                    state.data.account_name = if state.login_name.trim().is_empty() {
                        "Quake User".to_owned()
                    } else {
                        state.login_name.trim().to_owned()
                    };
                    let av = state.login_avatar_url.trim();
                    state.data.avatar_url = if av.is_empty() { None } else { Some(av.to_owned()) };
                    state.persist();
                    state.show_toast("Signed In", format!("Welcome, {}!", state.data.account_name), false);
                    state.overlay = Overlay::None;
                }
            }
        });
}
