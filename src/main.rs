use quake_rust::data::{AppTab, DesignId};
use quake_rust::init_tls;
use quake_rust::state::{AppState, Overlay, ProfileTab, TradeMode};
use quake_rust::ui::QuakeApp;

fn main() -> eframe::Result<()> {
    init_tls();

    let args: Vec<String> = std::env::args().collect();
    let mut state = AppState::load();

    let mut screenshot_path: Option<String> = None;
    let mut wait_ms: u64 = 2500;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--screenshot" if i + 1 < args.len() => {
                screenshot_path = Some(args[i + 1].clone());
                i += 1;
            }
            "--wait-ms" if i + 1 < args.len() => {
                if let Ok(ms) = args[i + 1].parse() {
                    wait_ms = ms;
                }
                i += 1;
            }
            "--tab" if i + 1 < args.len() => {
                state.active_tab = match args[i + 1].as_str() {
                    "plus" | "quakeplus" => AppTab::QuakePlus,
                    "qwik" | "wallet" => AppTab::Qwik,
                    _ => AppTab::Home,
                };
                i += 1;
            }
            "--dark" => {
                state.data.is_dark_theme = true;
            }
            "--light" => {
                state.data.is_dark_theme = false;
            }
            "--design" if i + 1 < args.len() => {
                state.data.selected_design = match args[i + 1].as_str() {
                    "space" => DesignId::Space,
                    "cyberpunk" => DesignId::Cyberpunk,
                    "forest" => DesignId::Forest,
                    "painting" => DesignId::Painting,
                    "premium" => DesignId::Premium,
                    "ocean" => DesignId::Ocean,
                    "desert" => DesignId::Desert,
                    "mountain" => DesignId::Mountain,
                    "ai" => DesignId::Ai,
                    _ => DesignId::Farm,
                };
                i += 1;
            }
            "--overlay" if i + 1 < args.len() => {
                state.overlay = match args[i + 1].as_str() {
                    "cart" => Overlay::Cart,
                    "checkout" => Overlay::Checkout,
                    "themes" => Overlay::ThemeOptions,
                    "gallery" => Overlay::ThemeGallery,
                    "graph" => Overlay::QwikGraph,
                    "verify" => Overlay::VerificationTest,
                    "network" => Overlay::NetworkTest,
                    "buy" => Overlay::TradeQwik(TradeMode::Buy),
                    "sell" => Overlay::TradeQwik(TradeMode::Sell),
                    "send" => Overlay::SendQwik,
                    "history" => Overlay::TransactionHistory,
                    "profile" => Overlay::Profile(ProfileTab::Orders),
                    "wishlist" => Overlay::Profile(ProfileTab::Wishlist),
                    "account" => Overlay::Profile(ProfileTab::Account),
                    "edit_profile" => Overlay::EditProfile,
                    "email_login" => Overlay::EmailLogin,
                    "logout" => Overlay::LogoutConfirm,
                    "ai_theme" => Overlay::AiTheme,
                    "order_details" => Overlay::OrderDetails(0),
                    "language" => Overlay::Language,
                    "notifications" => Overlay::Notifications,
                    "signup" => Overlay::Signup,
                    "aurora" => Overlay::AuroraSettings,
                    "security" => Overlay::Security,
                    "card_cust" => Overlay::CardCustomisation,
                    "pro_cust" => Overlay::ProCustomisations,
                    "product" => Overlay::ProductDetails("1p"),
                    _ => Overlay::None,
                };
                i += 1;
            }
            "--pro" => {
                state.data.selected_ui = quake_rust::data::UiStyle::Pro;
                if state.data.layout_mode == quake_rust::data::ProductLayoutMode::SingleList {
                    state.data.layout_mode = quake_rust::data::ProductLayoutMode::Grid2;
                }
            }
            "--layout" if i + 1 < args.len() => {
                state.data.layout_mode = match args[i + 1].as_str() {
                    "grid2" | "2" => quake_rust::data::ProductLayoutMode::Grid2,
                    "grid3" | "3" => quake_rust::data::ProductLayoutMode::Grid3,
                    "grid4" | "4" => quake_rust::data::ProductLayoutMode::Grid4,
                    "compact" => quake_rust::data::ProductLayoutMode::CompactHorizontal,
                    "tree" => quake_rust::data::ProductLayoutMode::TreeView,
                    _ => quake_rust::data::ProductLayoutMode::SingleList,
                };
                state.data.selected_ui = quake_rust::data::UiStyle::Pro;
                i += 1;
            }
            "--card-veg" => {
                state.data.card_config.show_veg_non_veg = true;
            }
            "--card-all" => {
                let c = &mut state.data.card_config;
                c.show_price = true; c.show_mrp_strike = true; c.show_discount_badge = true;
                c.show_volume = true; c.show_unit_price = true; c.show_veg_non_veg = true;
                c.show_category_label = true; c.show_item_type = true; c.show_origin = true;
                c.show_rating = true; c.show_freshness = true; c.show_protein = true;
                c.show_calories = true; c.show_certification = true; c.show_description = true;
                c.show_wishlist_btn = true; c.show_add_btn = true; c.show_select_btn = true;
                c.show_ribbon = true; c.show_stock_dot = true;
            }
            "--strip-pro" => {
                let sc = &mut state.data.strip_config;
                sc.show_high_protein = true;
                sc.show_low_calorie = true;
                sc.show_certified = true;
                sc.show_discount_filter = true;
                sc.show_top_rated = true;
                sc.show_origin_filter = true;
            }
            "--select" if i + 1 < args.len() => {
                for id in args[i + 1].split(',') {
                    if let Some(p) = quake_rust::data::find_product(id.trim()) {
                        state.toggle_ai_select(p.id);
                    }
                }
                i += 1;
            }
            "--ai-open" => {
                state.ai_pill_expanded = true;
                state.ai_pill_expand_t = 1.0;
            }
            "--ai-settings" => {
                state.ai_pill_expanded = true;
                state.ai_pill_expand_t = 1.0;
            }
            "--ime" if i + 1 < args.len() => {
                if let Ok(pt) = args[i + 1].parse::<f32>() {
                    quake_rust::platform::set_debug_ime(pt);
                }
                i += 1;
            }
            "--ai-prompt" if i + 1 < args.len() => {
                state.ai_pill_expanded = true;
                state.ai_pill_expand_t = 1.0;
                state.submit_agent_prompt(args[i + 1].clone());
                i += 1;
            }
            "--scroll-home" if i + 1 < args.len() => {
                if let Ok(y) = args[i + 1].parse::<f32>() {
                    state.last_home_scroll_y = y;
                    state.home_pending_scroll_y = Some(y);
                    state.banner_collapse_t = (y / 76.0).clamp(0.0, 1.0);
                }
                i += 1;
            }
            "--shot" if i + 1 < args.len() => {
                if let Ok(idx) = args[i + 1].parse::<usize>() {
                    state.details_image_index = idx % 4;
                    state.details_prev_image_index = idx % 4;
                }
                i += 1;
            }
            "--category" if i + 1 < args.len() => {
                state.data.selected_category = match args[i + 1].as_str() {
                    "all" => quake_rust::data::FilterCategory::All,
                    "premium" => quake_rust::data::FilterCategory::Premium,
                    "new" => quake_rust::data::FilterCategory::NewCollection,
                    "casual" => quake_rust::data::FilterCategory::Casual,
                    "daily" => quake_rust::data::FilterCategory::Daily,
                    _ => quake_rust::data::FilterCategory::FrequentlyPurchased,
                };
                i += 1;
            }
            "--expand-aurora" => {
                state.aurora_expanded_group = Some(quake_rust::animations::AuroraGroup::AuroraRibbons);
            }
            "--aurora-on" => {
                state.data.selected_animation = quake_rust::data::AnimationStyle::Aurora;
            }
            "--anim" if i + 1 < args.len() => {
                state.data.selected_animation = match args[i + 1].as_str() {
                    "default" | "off" => quake_rust::data::AnimationStyle::Default,
                    _ => quake_rust::data::AnimationStyle::Aurora,
                };
                i += 1;
            }
            "--sticky-bar" => {
                state.data.sticky_product_bar = true;
            }
            "--toast-demo" => {
                if let Some(p) = quake_rust::data::find_product("5p") {
                    state.add_variant_to_cart(p, "50g", p.discounted_price(), 2, None);
                }
            }
            "--toast-expanded" => {
                if let Some(p) = quake_rust::data::find_product("5p") {
                    state.add_variant_to_cart(p, "50g", p.discounted_price(), 2, None);
                    if let Some(ref mut t) = state.toast {
                        t.expanded = true;
                        t.expand_t = 1.0;
                    }
                }
            }
            "--scroll-details" if i + 1 < args.len() => {
                if let Ok(y) = args[i + 1].parse::<f32>() {
                    state.details_pending_scroll_y = Some(y);
                }
                i += 1;
            }
            "--lang" if i + 1 < args.len() => {
                state.data.selected_language = match args[i + 1].as_str() {
                    "bonjio" | "bnj" => quake_rust::data::Language::Bonjio,
                    "vangla" | "vng" => quake_rust::data::Language::Vangla,
                    "hi" | "hindi" => quake_rust::data::Language::Hindi,
                    "ta" | "tamil" => quake_rust::data::Language::Tamil,
                    "bn" | "bangla" => quake_rust::data::Language::Bangla,
                    "fr" | "french" => quake_rust::data::Language::French,
                    "de" | "german" => quake_rust::data::Language::German,
                    "ru" | "russian" => quake_rust::data::Language::Russian,
                    _ => quake_rust::data::Language::English,
                };
                i += 1;
            }
            "--product" if i + 1 < args.len() => {
                let target_id = args[i + 1].clone();
                if let Some(p) = quake_rust::data::find_product(&target_id) {
                    state.overlay = Overlay::ProductDetails(p.id);
                }
                i += 1;
            }
            "--categories" => {
                state.data.show_categories = true;
            }
            "--search" if i + 1 < args.len() => {
                state.search_query = args[i + 1].clone();
                i += 1;
            }
            "--insets" if i + 1 < args.len() => {
                let mut parts = args[i + 1].split(',');
                let top = parts.next().and_then(|s| s.parse::<f32>().ok()).unwrap_or(0.0);
                let bot = parts.next().and_then(|s| s.parse::<f32>().ok()).unwrap_or(0.0);
                quake_rust::platform::set_debug_insets(top, bot);
                i += 1;
            }
            "--demo-data" => {
                if let (Some(p1), Some(p2)) = (quake_rust::data::find_product("1p"), quake_rust::data::find_product("2p")) {
                    state.data.cart.clear();
                    state.data.cart.push(quake_rust::data::CartItem::from_product(p1, 2));
                    state.data.cart.push(quake_rust::data::CartItem::from_product(p2, 1));
                    let now_secs = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_secs())
                        .unwrap_or(0);
                    let total = state.cart_subtotal() + quake_rust::data::constants::DELIVERY_FEE;
                    state.data.orders.insert(
                        0,
                        quake_rust::data::Order {
                            id: "ORD-DEMO-101".to_owned(),
                            timestamp_secs: now_secs,
                            date_label: quake_rust::formatters::short_date_plus_days(0),
                            delivery_date_label: quake_rust::formatters::short_date_plus_days(1),
                            total,
                            items: state.data.cart.clone(),
                            payment_method: quake_rust::data::PaymentMethod::Qwik,
                            crypto_type: None,
                            delivery_location: "New Delhi, India".to_owned(),
                        },
                    );
                    state.data.qwik_transactions.insert(
                        0,
                        quake_rust::data::QwikTransaction {
                            timestamp_secs: now_secs,
                            date_label: quake_rust::formatters::short_date_plus_days(0),
                            amount_delta: -5050,
                            description: "Purchase: 2 items".to_owned(),
                            wallet_address: "QWIK-STORE".to_owned(),
                        },
                    );
                    state.data.qwik_transactions.push(quake_rust::data::QwikTransaction {
                        timestamp_secs: now_secs.saturating_sub(3600),
                        date_label: quake_rust::formatters::short_date_plus_days(0),
                        amount_delta: 5000,
                        description: "Qwik Received".to_owned(),
                        wallet_address: "@moisty".to_owned(),
                    });
                }
            }
            _ => {}
        }
        i += 1;
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([430.0, 900.0])
            .with_min_inner_size([360.0, 640.0])
            .with_title("QuakeTEST"),
        ..Default::default()
    };

    eframe::run_native(
        "Quake",
        options,
        Box::new(move |cc| {
            let mut app = QuakeApp::with_state(cc, state);
            if let Some(path) = screenshot_path {
                app = app.with_screenshot(path, wait_ms);
            }
            Ok(Box::new(app))
        }),
    )
}
