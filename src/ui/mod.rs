mod ai_pill;
mod analytics_tests;
mod cart_checkout;
mod home;
pub mod icons;
mod product_details;
mod profile;
mod quake_plus;
mod qwik_wallet;
mod settings;
mod wallet_flows;
pub mod widgets;

use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily, Visuals};

use crate::data::AppTab;
use crate::image_loader::ImageLoader;
use crate::state::{AppState, Overlay};
use crate::ui::widgets::render_success_overlay;

pub struct QuakeApp {
    pub state: AppState,
    pub loader: ImageLoader,
    fonts_loaded: bool,
    scroll_fling_vy: f32,
    drag_last_vy: f32,
    #[cfg(not(target_os = "android"))]
    screenshot_target: Option<(String, std::time::Duration, bool)>,
    #[cfg(not(target_os = "android"))]
    screenshot_saved: Arc<std::sync::atomic::AtomicBool>,
}

impl QuakeApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut app = Self {
            state: AppState::load(),
            loader: ImageLoader::new(),
            fonts_loaded: false,
            scroll_fling_vy: 0.0,
            drag_last_vy: 0.0,
            #[cfg(not(target_os = "android"))]
            screenshot_target: None,
            #[cfg(not(target_os = "android"))]
            screenshot_saved: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        };
        app.install_fonts(&cc.egui_ctx);
        app.loader.bind_context(&cc.egui_ctx);
        app
    }

    pub fn with_state(cc: &eframe::CreationContext<'_>, state: AppState) -> Self {
        let mut app = Self {
            state,
            loader: ImageLoader::new(),
            fonts_loaded: false,
            scroll_fling_vy: 0.0,
            drag_last_vy: 0.0,
            #[cfg(not(target_os = "android"))]
            screenshot_target: None,
            #[cfg(not(target_os = "android"))]
            screenshot_saved: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        };
        app.install_fonts(&cc.egui_ctx);
        app.loader.bind_context(&cc.egui_ctx);
        app
    }

    #[cfg(not(target_os = "android"))]
    pub fn with_screenshot(mut self, path: String, wait_ms: u64) -> Self {
        self.screenshot_target = Some((path, std::time::Duration::from_millis(wait_ms), false));
        self
    }

    /// Bundles Noto Sans + Devanagari + Tamil + Bengali so every glyph (₹, Hindi, Tamil, Bangla, Cyrillic, accents) renders crisply.
    fn install_fonts(&mut self, ctx: &egui::Context) {
        if self.fonts_loaded {
            return;
        }
        let mut fonts = FontDefinitions::default();
        let bundled: &[(&str, &[u8])] = &[
            ("noto_regular", include_bytes!("../../assets/fonts/NotoSans-Regular.ttf")),
            ("noto_bold", include_bytes!("../../assets/fonts/NotoSans-Bold.ttf")),
            ("noto_deva", include_bytes!("../../assets/fonts/NotoSansDevanagari-Regular.ttf")),
            ("noto_tamil", include_bytes!("../../assets/fonts/NotoSansTamil-Regular.ttf")),
            ("noto_beng", include_bytes!("../../assets/fonts/NotoSansBengali-Regular.ttf")),
        ];
        for (name, bytes) in bundled {
            fonts
                .font_data
                .insert((*name).to_owned(), Arc::new(FontData::from_static(bytes)));
        }
        if let Some(prop) = fonts.families.get_mut(&FontFamily::Proportional) {
            prop.insert(0, "noto_regular".to_owned());
            prop.insert(1, "noto_deva".to_owned());
            prop.insert(2, "noto_tamil".to_owned());
            prop.insert(3, "noto_beng".to_owned());
        }
        fonts.families.insert(
            FontFamily::Name("bold".into()),
            vec![
                "noto_bold".to_owned(),
                "noto_deva".to_owned(),
                "noto_tamil".to_owned(),
                "noto_beng".to_owned(),
            ],
        );
        if let Some(mono) = fonts.families.get_mut(&FontFamily::Monospace) {
            mono.push("noto_regular".to_owned());
        }
        ctx.set_fonts(fonts);
        self.fonts_loaded = true;
    }
}

impl eframe::App for QuakeApp {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        let speed = self.state.data.scroll_speed.clamp(0.5, 4.0);
        for ev in &mut raw_input.events {
            if let egui::Event::MouseWheel { delta, .. } = ev {
                *delta *= speed;
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.loader.drain_uploads(&ctx);
        self.state.tick_timers();

        // Poll real Android EditText dock state (zero allocations when text version is unchanged).
        let native_poll = crate::platform::poll_native_input();
        let native_open = native_poll.open;
        if native_open {
            ctx.request_repaint_after(std::time::Duration::from_millis(45));
        }
        crate::ui::widgets::store_native_poll(&ctx, native_poll);

        // Sync copy events from egui widgets back to real Android system clipboard.
        let copy_cmds: Vec<String> = ctx.output(|o| {
            o.commands
                .iter()
                .filter_map(|c| match c {
                    egui::OutputCommand::CopyText(s) => Some(s.clone()),
                    _ => None,
                })
                .collect()
        });
        for s in copy_cmds {
            crate::platform::set_clipboard_text(&s);
        }

        // Boost vertical touch-drag & flick momentum scrolling using user's Scroll Speed slider.
        let scroll_speed = self.state.data.scroll_speed.clamp(0.5, 4.0);
        let toast_dragging = self.state.toast.as_ref().is_some_and(|t| t.drag_y > 0.5);
        if !toast_dragging && self.state.swipe_back_progress.is_none() {
            let (pressed, is_down, released, delta, dt) = ctx.input(|i| {
                (i.pointer.primary_pressed(), i.pointer.primary_down(), i.pointer.primary_released(), i.pointer.delta(), i.stable_dt.max(0.008))
            });
            if pressed {
                self.scroll_fling_vy = 0.0;
            }
            let active_vertical = is_down && delta.y.abs() > 1.2 && delta.y.abs() > delta.x.abs() * 1.35;
            if active_vertical {
                let extra = delta.y * (scroll_speed - 1.0);
                if extra.abs() > 0.1 {
                    ctx.input_mut(|i| {
                        i.smooth_scroll_delta.y += extra;
                    });
                }
                self.drag_last_vy = (delta.y / dt).clamp(-4500.0, 4500.0);
                self.scroll_fling_vy = 0.0;
            } else if released && scroll_speed > 1.05 && self.drag_last_vy.abs() > 260.0 {
                self.scroll_fling_vy = self.drag_last_vy * (scroll_speed - 0.85).min(2.6);
                self.drag_last_vy = 0.0;
            } else if !is_down {
                self.drag_last_vy *= 0.5;
            }
            if !is_down && self.scroll_fling_vy.abs() > 12.0 {
                let step = self.scroll_fling_vy * dt;
                ctx.input_mut(|i| {
                    i.smooth_scroll_delta.y += step;
                });
                self.scroll_fling_vy *= (-4.6 * dt).exp();
                ctx.request_repaint();
            } else if !is_down {
                self.scroll_fling_vy = 0.0;
            }
        }

        let ppp = ctx.pixels_per_point();
        let (top_in, bot_in) = crate::platform::system_insets_pt(ppp);
        let ime_in = crate::platform::ime_bottom_pt(ppp);
        let ime_open = ime_in > 24.0 || native_open;
        let eff_bot_in = if ime_open { 0.0 } else { bot_in };
        self.state.top_inset = top_in;
        self.state.bottom_inset = eff_bot_in;
        crate::ui::widgets::set_safe_insets(&ctx, top_in, eff_bot_in);
        crate::ui::widgets::set_ime_bottom(&ctx, ime_in);

        let palette = self.state.palette();
        let has_overlay = !matches!(self.state.overlay, Overlay::None);
        let dark_status_bar = palette.is_dark
            || (!has_overlay && matches!(self.state.active_tab, AppTab::QuakePlus | AppTab::Qwik))
            || matches!(
                self.state.overlay,
                Overlay::Profile(_)
                    | Overlay::OrderDetails(_)
                    | Overlay::TradeQwik(_)
                    | Overlay::SendQwik
                    | Overlay::TransactionHistory
                    | Overlay::QwikGraph
                    | Overlay::VerificationTest
                    | Overlay::NetworkTest
                    | Overlay::ProductDetails(_)
                    | Overlay::AuroraSettings
                    | Overlay::Security
            );
        crate::platform::sync_status_bar_theme(dark_status_bar);

        // Android Back button / system gesture (winit maps Keycode::Back -> BrowserBack) & Escape key.
        let back_key = ctx.input_mut(|i| {
            i.consume_key(egui::Modifiers::NONE, egui::Key::BrowserBack)
                || i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
        });
        if back_key {
            if native_open {
                crate::platform::close_native_input();
            } else if self.state.navigate_back() {
                self.state.haptic(crate::platform::HapticEvent::Light);
            }
        }

        let mut visuals = if palette.is_dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };
        visuals.panel_fill = palette.bg;
        visuals.window_fill = palette.surface;
        ctx.set_visuals(visuals);

        // Frame-rate independent Aurora micro-animation tick
        let t_now = ctx.input(|i| i.time);
        let aurora_master = self.state.data.selected_animation == crate::data::AnimationStyle::Aurora;
        let aurora_intensity = self.state.data.aurora_config.intensity;
        self.state.aurora.begin_frame(t_now, aurora_master, aurora_intensity);

        // Request periodic repaint while transient banners/toasts, Koa Smart Search, or active Aurora animations are settling.
        if self.state.toast.is_some()
            || self.state.success.is_some()
            || self.state.net_test_running_since.is_some()
            || self.state.smart_search_pending.is_some()
            || self.state.swipe_back_progress.is_some()
            || (self.state.active_tab == AppTab::QuakePlus
                && aurora_master
                && self.state.data.aurora_config.is_enabled(crate::animations::ids::AMBIENT_PLUS_TITLE))
        {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }

        let screen_rect = ui.max_rect();
        // egui::Margin fields are i8 (max 127px), so shrink a child rect directly above the real IME + native EditText dock.
        let usable_rect = egui::Rect::from_min_max(
            screen_rect.min,
            egui::pos2(screen_rect.right(), (screen_rect.bottom() - ime_in).max(screen_rect.top() + 180.0)),
        );

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(palette.bg))
            .show(ui, |ui| {
                if ime_in > 24.0 {
                    let ime_bg = egui::Rect::from_min_max(
                        egui::pos2(screen_rect.left(), usable_rect.bottom()),
                        screen_rect.max,
                    );
                    ui.painter().rect_filled(
                        ime_bg,
                        egui::CornerRadius::ZERO,
                        if palette.is_dark { egui::Color32::from_rgb(16, 16, 18) } else { egui::Color32::from_rgb(232, 234, 238) },
                    );
                }

                let mut app_ui = ui.new_child(egui::UiBuilder::new().max_rect(usable_rect));
                let ui = &mut app_ui;
                ui.set_clip_rect(usable_rect);
                let full_rect = usable_rect;

                // In-app left-edge & right-edge swipe-to-go-back gesture across every screen!
                let can_go_back = has_overlay
                    || self.state.edit_menu_open
                    || self.state.editing_name_inline
                    || self.state.expanded_ai_product.is_some()
                    || self.state.show_search_icons
                    || self.state.active_tab != AppTab::Home;
                let mut swipe_indicator: Option<(bool, f32, f32)> = None;
                if can_go_back {
                    let (press_orig, cur_pos, is_down, released) = ui.input(|i| {
                        (
                            i.pointer.press_origin(),
                            i.pointer.interact_pos(),
                            i.pointer.primary_down(),
                            i.pointer.primary_released(),
                        )
                    });
                    if let (Some(orig), Some(cur)) = (press_orig, cur_pos) {
                        let from_left = orig.x <= full_rect.left() + 30.0;
                        let from_right = orig.x >= full_rect.right() - 30.0;
                        if (from_left || from_right) && orig.y > full_rect.top() + top_in + 40.0 {
                            let dx = if from_left { cur.x - orig.x } else { orig.x - cur.x };
                            let dy = (cur.y - orig.y).abs();
                            if dx > 14.0 && dx > dy * 1.3 {
                                let p = (dx / 86.0).clamp(0.0, 1.0);
                                if p >= 0.99 && !self.state.swipe_back_armed {
                                    self.state.swipe_back_armed = true;
                                    self.state.haptic(crate::platform::HapticEvent::Tick);
                                } else if p < 0.85 {
                                    self.state.swipe_back_armed = false;
                                }
                                if is_down {
                                    self.state.swipe_back_progress = Some(p);
                                    swipe_indicator = Some((from_left, p, cur.y));
                                }
                                if released && p >= 0.72 {
                                    self.state.swipe_back_progress = None;
                                    self.state.swipe_back_armed = false;
                                    if self.state.navigate_back() {
                                        self.state.haptic(crate::platform::HapticEvent::Light);
                                    }
                                }
                            }
                        }
                    }
                    if released || !is_down {
                        self.state.swipe_back_progress = None;
                        self.state.swipe_back_armed = false;
                    }
                } else {
                    self.state.swipe_back_progress = None;
                    self.state.swipe_back_armed = false;
                }

                if !has_overlay {
                    match self.state.active_tab {
                        AppTab::Home => {
                            home::render_header(ui, &mut self.state, &mut self.loader, &palette);
                            home::render_home(ui, &mut self.state, &mut self.loader, &palette);
                        }
                        AppTab::QuakePlus => {
                            // Continuous full-bleed blue -> black gradient from y=0 behind status bar & transparent header
                            ui.painter().rect_filled(full_rect, egui::CornerRadius::ZERO, egui::Color32::BLACK);
                            let sky_r = egui::Rect::from_min_size(full_rect.min, egui::vec2(full_rect.width(), top_in + 420.0));
                            crate::ui::widgets::paint_vertical_gradient(
                                ui.painter(),
                                sky_r,
                                egui::Color32::from_rgb(33, 150, 243),
                                egui::Color32::BLACK,
                            );
                            if aurora_master && self.state.data.aurora_config.is_enabled(crate::animations::ids::RIBBON_QUAKE_PLUS) {
                                crate::ui::widgets::paint_aurora_ribbons(ui.painter(), sky_r, t_now, 1.0 * aurora_intensity.motion_scale());
                            }
                            if aurora_master && self.state.data.aurora_config.is_enabled(crate::animations::ids::PARTICLES_PLUS) {
                                crate::ui::widgets::paint_aurora_particles(ui.painter(), sky_r, t_now, 24, 1.0 * aurora_intensity.motion_scale());
                            }
                            home::render_header_transparent(ui, &mut self.state, &mut self.loader, &palette);
                            quake_plus::render_quake_plus(ui, &mut self.state);
                        }
                        AppTab::Qwik => {
                            let bg = egui::Color32::from_rgb(18, 18, 18);
                            ui.painter().rect_filled(full_rect, egui::CornerRadius::ZERO, bg);
                            let sky_r = egui::Rect::from_min_size(full_rect.min, egui::vec2(full_rect.width(), top_in + 420.0));
                            crate::ui::widgets::paint_vertical_gradient_3(
                                ui.painter(),
                                sky_r,
                                egui::Color32::from_rgb(139, 92, 246),
                                egui::Color32::from_rgb(109, 40, 217),
                                bg,
                            );
                            if aurora_master && self.state.data.aurora_config.is_enabled(crate::animations::ids::RIBBON_QWIK_SKY) {
                                crate::ui::widgets::paint_aurora_ribbons(ui.painter(), sky_r, t_now, 1.0 * aurora_intensity.motion_scale());
                            }
                            if aurora_master && self.state.data.aurora_config.is_enabled(crate::animations::ids::PARTICLES_QWIK) {
                                crate::ui::widgets::paint_aurora_particles(ui.painter(), sky_r, t_now, 24, 1.0 * aurora_intensity.motion_scale());
                            }
                            home::render_header_transparent(ui, &mut self.state, &mut self.loader, &palette);
                            qwik_wallet::render_qwik_wallet(ui, &mut self.state, &mut self.loader);
                        }
                    }
                    if !ime_open {
                        home::render_bottom_bar(ui, full_rect, &mut self.state, &palette);
                    }
                } else {
                    let current = self.state.overlay.clone();
                    match current {
                        Overlay::None => {}
                        Overlay::ProductDetails(id) => {
                            product_details::render_product_details(ui, id, &mut self.state, &mut self.loader, &palette);
                        }
                        Overlay::Cart => cart_checkout::render_cart(ui, &mut self.state, &mut self.loader, &palette),
                        Overlay::Checkout => cart_checkout::render_checkout(ui, &mut self.state, &mut self.loader, &palette),
                        Overlay::OrderDetails(idx) => {
                            cart_checkout::render_order_details(ui, idx, &mut self.state, &mut self.loader, &palette);
                        }
                        Overlay::Profile(tab) => {
                            profile::render_profile(ui, tab, &mut self.state, &mut self.loader, &palette);
                        }
                        Overlay::ThemeOptions => settings::render_theme_options(ui, &mut self.state, &mut self.loader, &palette),
                        Overlay::ThemeGallery => {
                            settings::render_theme_gallery(ui, &mut self.state, &mut self.loader, &palette);
                        }
                        Overlay::AiTheme => settings::render_ai_theme_modal(ui, &mut self.state, &palette),
                        Overlay::TradeQwik(mode) => wallet_flows::render_trade_qwik(ui, mode, &mut self.state),
                        Overlay::SendQwik => wallet_flows::render_send_qwik(ui, &mut self.state, &mut self.loader),
                        Overlay::TransactionHistory => {
                            wallet_flows::render_transaction_history(ui, &mut self.state, &palette);
                        }
                        Overlay::QwikGraph => analytics_tests::render_qwik_graph(ui, &mut self.state),
                        Overlay::VerificationTest => analytics_tests::render_verification_test(ui, &mut self.state),
                        Overlay::NetworkTest => analytics_tests::render_network_test(ui, &mut self.state),
                        Overlay::Language => settings::render_language_screen(ui, &mut self.state, &palette),
                        Overlay::Notifications => settings::render_notifications_screen(ui, &mut self.state, &palette),
                        Overlay::Signup => profile::render_signup(ui, &mut self.state, &palette),
                        Overlay::EmailLogin => profile::render_email_login(ui, &mut self.state, &palette),
                        Overlay::VisualSearch => {
                            settings::render_visual_search_modal(ui, &mut self.state, &mut self.loader, &palette);
                        }
                        Overlay::EditProfile => profile::render_edit_profile(ui, &mut self.state, &palette),
                        Overlay::LogoutConfirm => profile::render_logout_confirm(ui, &mut self.state, &palette),
                        Overlay::AuroraSettings => settings::render_aurora_settings(ui, &mut self.state, &palette),
                        Overlay::Security => profile::render_security_screen(ui, &mut self.state, &palette),
                        Overlay::CardCustomisation => settings::render_card_customisation(ui, &mut self.state, &mut self.loader, &palette),
                        Overlay::ProCustomisations => settings::render_pro_customisations(ui, &mut self.state, &palette),
                    }
                }

                // Request next frame only while Aurora values are actively settling (battery friendly!).
                if self.state.aurora.needs_repaint() {
                    ctx.request_repaint_after(std::time::Duration::from_millis(16));
                }

                // Draw springy edge swipe-back pill indicator when swiping from left/right edge
                if let Some((from_left, p, y)) = swipe_indicator {
                    let cy = y.clamp(full_rect.top() + top_in + 60.0, full_rect.bottom() - bot_in - 60.0);
                    let w = 22.0 + p * 26.0;
                    let pill_c = if from_left {
                        egui::pos2(full_rect.left() + w * 0.5 + 2.0, cy)
                    } else {
                        egui::pos2(full_rect.right() - w * 0.5 - 2.0, cy)
                    };
                    let pill_r = egui::Rect::from_center_size(pill_c, egui::vec2(w, 46.0));
                    let fill_a = (150.0 + p * 90.0) as u8;
                    let pill_bg = if p >= 0.72 {
                        egui::Color32::from_rgba_unmultiplied(palette.accent.r(), palette.accent.g(), palette.accent.b(), fill_a)
                    } else {
                        egui::Color32::from_rgba_unmultiplied(24, 24, 24, fill_a)
                    };
                    ui.painter().rect_filled(pill_r, egui::CornerRadius::same(23), pill_bg);
                    icons::paint_icon(ui.painter(), icons::Icon::Back, pill_r.center(), 18.0 + p * 4.0, egui::Color32::WHITE);
                }

                if let Some(ref banner) = self.state.success {
                    render_success_overlay(ui, full_rect, self.state.data.selected_language, &banner.title, &banner.subtitle);
                }

                let bot_in_cur = self.state.bottom_inset;
                let pill_bottom_offset = if matches!(self.state.overlay, Overlay::None) && self.state.active_tab == AppTab::Home {
                    let fab_bottom = (if self.state.data.show_categories {
                        if self.state.bottom_bar_visible { 206.0 } else { 130.0 }
                    } else if self.state.bottom_bar_visible {
                        90.0
                    } else {
                        24.0
                    }) + bot_in_cur;
                    fab_bottom + 45.0 + 8.0
                } else if matches!(self.state.overlay, Overlay::ProductDetails(_)) {
                    92.0 + bot_in_cur
                } else {
                    84.0 + bot_in_cur
                };

                // Transient notification toast uses the pill slot for 3s (swipe down dismisses back to AI pill).
                if self.state.toast.is_some() && !self.state.ai_pill_expanded {
                    let mut dismiss = false;
                    let mut haptic_toggle = false;
                    let lang = self.state.data.selected_language;
                    if let Some(ref mut toast) = self.state.toast {
                        match crate::ui::widgets::toast_pill_overlay(ui, full_rect, lang, toast, pill_bottom_offset, aurora_master) {
                            crate::ui::widgets::ToastPillAction::ToggleExpand => {
                                toast.expanded = !toast.expanded;
                                toast.drag_y = 0.0;
                                haptic_toggle = true;
                            }
                            crate::ui::widgets::ToastPillAction::Dismiss => dismiss = true,
                            crate::ui::widgets::ToastPillAction::None => {}
                        }
                    }
                    if haptic_toggle {
                        self.state.haptic(crate::platform::HapticEvent::Selection);
                    }
                    if dismiss {
                        self.state.haptic(crate::platform::HapticEvent::Light);
                        self.state.toast = None;
                    }
                } else {
                    // Persistent sleek AI Agent pill on main browsing screens (never obscures settings/keyboard).
                    let show_idle_here = !ime_open && matches!(self.state.overlay, Overlay::None | Overlay::ProductDetails(_));
                    if self.state.ai_pill_expanded || show_idle_here {
                        ai_pill::render_ai_pill_and_sheet(ui, full_rect, &mut self.state, &mut self.loader, &palette, pill_bottom_offset);
                    }
                }
            });

        #[cfg(not(target_os = "android"))]
        if let Some((ref path, delay, ref mut sent)) = self.screenshot_target {
            if self.screenshot_saved.load(std::sync::atomic::Ordering::SeqCst) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else if self.state.app_started_at.elapsed() >= delay {
                if !*sent {
                    *sent = true;
                    let out_path = path.clone();
                    let saved = Arc::clone(&self.screenshot_saved);
                    let ctx_cb = ctx.clone();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                        egui::ScreenshotCallback::new(move |img| {
                            let w = img.width() as u32;
                            let h = img.height() as u32;
                            let mut bytes = Vec::with_capacity((w * h * 4) as usize);
                            for c in img.pixels() {
                                bytes.extend_from_slice(&c.to_srgba_unmultiplied());
                            }
                            if let Err(e) = image::save_buffer(&out_path, &bytes, w, h, image::ColorType::Rgba8) {
                                eprintln!("screenshot save error: {e}");
                            } else {
                                eprintln!("saved screenshot: {out_path} ({w}x{h})");
                            }
                            saved.store(true, std::sync::atomic::Ordering::SeqCst);
                            ctx_cb.request_repaint();
                        }),
                    ));
                }
                ctx.request_repaint_after(std::time::Duration::from_millis(50));
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
            }
        }
    }
}
