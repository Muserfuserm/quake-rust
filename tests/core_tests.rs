use std::collections::HashSet;

use quake_rust::ai_service::{match_product_by_description, suggest_ai_theme_hex};
use quake_rust::animations::{AURORA_ANIMATIONS, AuroraConfig, AuroraGroup, AuroraPreset};
use quake_rust::data::{Category, Language, PRODUCTS, PaymentMethod, find_product};
use quake_rust::formatters::{
    civil_from_days, format_card_expiry, format_card_number, format_commas, validate_card,
};
use quake_rust::i18n::tr;
use quake_rust::nutrition::product_details_data;
use quake_rust::state::{AppState, Overlay, TradeMode};
use quake_rust::theme::{THEMES, parse_hex_color};

#[test]
fn catalog_has_3000_unique_products_with_cohesive_4_shots() {
    assert_eq!(PRODUCTS.len(), 3000);
    let mut ids = HashSet::new();
    let mut tuples = HashSet::new();
    for p in PRODUCTS {
        assert!(ids.insert(p.id), "duplicate product id: {}", p.id);
        let key = (p.name, p.volume, p.price);
        assert!(tuples.insert(key), "exact duplicate product: {key:?}");
        assert!(!p.description.is_empty(), "empty description for {}", p.id);
        assert!(!p.origin.is_empty(), "empty origin for {}", p.id);
        assert!(!p.storage.is_empty(), "empty storage for {}", p.id);

        let shots = p.gallery_shots();
        assert_eq!(shots.len(), 4);
        let mut labels = HashSet::new();
        for s in shots {
            assert!(labels.insert(s.label), "duplicate shot label on {}", p.id);
            assert!(s.zoom >= 1.0 && s.zoom <= 2.2);
            assert!((0.0..=1.0).contains(&s.fx));
            assert!((0.0..=1.0).contains(&s.fy));
        }
    }
    // Verify O(1) index works across start, middle, and tail of 3,000-item catalog
    assert_eq!(find_product(PRODUCTS[0].id).unwrap().name, PRODUCTS[0].name);
    assert_eq!(find_product(PRODUCTS[1500].id).unwrap().name, PRODUCTS[1500].name);
    assert_eq!(find_product(PRODUCTS[2999].id).unwrap().name, PRODUCTS[2999].name);
    assert!(find_product("missing_xyz").is_none());
}

#[test]
fn aurora_catalog_has_1000_unique_toggleable_animations() {
    assert_eq!(AURORA_ANIMATIONS.len(), 1000);
    assert_eq!(AuroraGroup::ALL.len(), 16);
    let mut ids = HashSet::new();
    let mut keys = HashSet::new();
    let mut names = HashSet::new();
    for (idx, a) in AURORA_ANIMATIONS.iter().enumerate() {
        assert_eq!(a.id as usize, idx, "non-contiguous animation id at {idx}");
        assert!(ids.insert(a.id));
        assert!(keys.insert(a.key), "duplicate animation key: {}", a.key);
        assert!(names.insert(a.name), "duplicate animation name: {}", a.name);
        assert!(!a.description.is_empty());
        assert!(a.duration_ms >= 100);
    }
    for g in AuroraGroup::ALL {
        let count = AURORA_ANIMATIONS.iter().filter(|a| a.group == g).count();
        assert!(count >= 60, "group {:?} has too few animations: {count}", g);
    }

    let mut cfg = AuroraConfig::default();
    assert_eq!(cfg.active_count(), 1000);

    cfg.toggle_group(AuroraGroup::AuroraRibbons);
    assert_eq!(cfg.group_counts(AuroraGroup::AuroraRibbons).0, 0);
    assert!(!cfg.is_enabled(quake_rust::animations::ids::RIBBON_QUAKE_PLUS));
    assert!(cfg.active_count() < 1000);

    // Re-enabling a single item inside a muted group enables just that one item
    cfg.toggle_anim(quake_rust::animations::ids::RIBBON_QUAKE_PLUS);
    assert_eq!(cfg.group_counts(AuroraGroup::AuroraRibbons).0, 1);

    cfg.apply_preset(AuroraPreset::Minimal);
    let min_cnt = cfg.active_count();
    assert!(min_cnt > 500 && min_cnt < 1000);

    cfg.apply_preset(AuroraPreset::AllOff);
    assert_eq!(cfg.active_count(), 0);

    cfg.apply_preset(AuroraPreset::AllOn);
    assert_eq!(cfg.active_count(), 1000);

    let json = serde_json::to_string(&cfg).unwrap();
    let decoded: AuroraConfig = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded.active_count(), 1000);
}

#[test]
fn discounted_price_is_consistent() {
    let casual = PRODUCTS.iter().find(|p| p.category == Category::Casual).unwrap();
    let expected_c = ((casual.price as f32) * 0.85).round() as u32;
    assert_eq!(casual.discounted_price(), expected_c);
    assert_eq!(casual.discount_percent(), 15);

    let daily = PRODUCTS.iter().find(|p| p.category == Category::Daily).unwrap();
    let expected_d = ((daily.price as f32) * 0.92).round() as u32;
    assert_eq!(daily.discounted_price(), expected_d);
    assert_eq!(daily.discount_percent(), 8);

    let premium = PRODUCTS.iter().find(|p| p.category == Category::Premium).unwrap();
    assert_eq!(premium.discounted_price(), premium.price);
    assert_eq!(premium.discount_percent(), 0);
}

#[test]
fn card_validation_and_formatting() {
    assert_eq!(format_card_number("1234567890123456"), "1234 5678 9012 3456");
    assert_eq!(format_card_expiry("1228"), "12/28");
    assert!(validate_card("1234 5678 9012 3456", "Alice", "12/28", "123").is_ok());
    assert!(validate_card("1234", "Alice", "12/28", "123").is_err());
    assert!(validate_card("1234 5678 9012 3456", "Alice", "15/28", "123").is_err());
    assert!(validate_card("1234 5678 9012 3456", "Alice", "12/28", "12").is_err());
}

#[test]
fn civil_date_and_indian_currency_formatting() {
    assert_eq!(civil_from_days(0), (1970, 1, 1));
    assert_eq!(civil_from_days(19_782), (2024, 2, 29)); // leap day
    assert_eq!(civil_from_days(20_811), (2026, 12, 24));
    assert_eq!(format_commas(1_250_000), "1,250,000");
    assert_eq!(quake_rust::formatters::format_inr(950), "₹950");
    assert_eq!(quake_rust::formatters::format_inr(12_000), "₹12,000");
    assert_eq!(quake_rust::formatters::format_inr(125_000), "₹1,25,000");
    assert_eq!(quake_rust::formatters::format_inr(1_250_000), "₹12,50,000");
}

#[test]
fn distinct_4_real_photos_and_unique_product_details_for_all_3000() {
    let mut distinct_cert_codes = HashSet::new();
    let mut distinct_fssai = HashSet::new();
    for p in PRODUCTS {
        // 4 genuinely DISTINCT verified Pexels photo URLs per product!
        let urls = quake_rust::data::distinct_gallery_urls(p);
        assert_eq!(urls[0], p.image_query, "primary hero URL must match catalog image_query on {}", p.id);
        let uniq: HashSet<&str> = urls.into_iter().collect();
        assert_eq!(uniq.len(), 4, "product {} does not have 4 distinct photos: {:?}", p.id, urls);
        for u in urls {
            assert!(u.starts_with("https://images.pexels.com/photos/"), "non-Pexels gallery URL on {}: {u}", p.id);
        }

        // Complementary products: 3 distinct real products excluding self
        let comp = quake_rust::data::complementary_products(p);
        let cids: HashSet<&str> = comp.iter().map(|c| c.id).collect();
        assert_eq!(cids.len(), 3, "complementary products must be distinct for {}", p.id);
        assert!(!cids.contains(p.id), "product {} recommended itself", p.id);

        // FSSAI 14-digit license & rich details
        let d = product_details_data(p);
        assert_eq!(d.fssai_license.len(), 14, "invalid FSSAI length on {}", p.id);
        assert!(d.fssai_license.bytes().all(|b| b.is_ascii_digit()), "non-digit FSSAI on {}", p.id);
        assert!(!d.ingredients.is_empty() && !d.allergens.is_empty());
        assert!(!d.variants.is_empty() && d.variants.len() >= 3);
        assert!(d.expiry_days >= 2 && d.expiry_days <= 1500);
        assert!(!d.recipes[0].title.is_empty() && !d.serving_guide.tip.is_empty());
        distinct_cert_codes.insert(d.certifications[0].0.clone());
        distinct_fssai.insert(d.fssai_license);
    }
    assert!(distinct_fssai.len() > 2500, "FSSAI numbers should vary across catalog: {}", distinct_fssai.len());
    assert!(distinct_cert_codes.len() > 2500, "cert numbers should vary across catalog: {}", distinct_cert_codes.len());

    // Authentic Veg vs Non-Veg, expiry, metrics, and seasonality distinctions
    let caviar = PRODUCTS.iter().find(|x| x.name.to_ascii_lowercase().contains("caviar")).unwrap();
    let wagyu = PRODUCTS.iter().find(|x| x.name.to_ascii_lowercase().contains("wagyu")).unwrap();
    let berry = find_product("27n").unwrap(); // Golden Berries (fresh)
    let dried_berry = find_product("35c").unwrap(); // Dried Cranberries
    let preserve = find_product("q0021").unwrap(); // Small-Batch Strawberry Preserve
    let honey = PRODUCTS.iter().find(|x| x.name.to_ascii_lowercase().contains("honey") && !x.name.to_ascii_lowercase().contains("honeycrisp") && !x.name.to_ascii_lowercase().contains("honeydew")).unwrap();
    let lemon = PRODUCTS.iter().find(|x| x.name.to_ascii_lowercase().contains("lemon") && !x.name.to_ascii_lowercase().contains("lemonade") && !x.name.to_ascii_lowercase().contains("marmalade") && !x.name.to_ascii_lowercase().contains("tea")).unwrap();
    let mango = PRODUCTS.iter().find(|x| x.name.to_ascii_lowercase().contains("mango") && !x.name.to_ascii_lowercase().contains("preserve") && !x.name.to_ascii_lowercase().contains("juice")).unwrap();

    let d_cav = product_details_data(caviar);
    let d_wag = product_details_data(wagyu);
    let d_bry = product_details_data(berry);
    let d_dry = product_details_data(dried_berry);
    let d_prv = product_details_data(preserve);
    let d_hon = product_details_data(honey);
    let d_lem = product_details_data(lemon);
    let d_mng = product_details_data(mango);

    assert!(!d_cav.is_veg && !d_wag.is_veg);
    assert!(d_bry.is_veg && d_dry.is_veg && d_prv.is_veg && d_hon.is_veg && d_lem.is_veg && d_mng.is_veg);
    assert!(d_bry.expiry_days <= 8, "fresh berries ({}) expiry too high: {}", berry.name, d_bry.expiry_days);
    assert!(d_dry.expiry_days >= 120, "dried cranberries expiry too low: {}", d_dry.expiry_days);
    assert!(d_prv.expiry_days >= 180, "strawberry preserve expiry too low: {}", d_prv.expiry_days);
    assert!(d_hon.expiry_days >= 365, "honey ({}) expiry too low: {}", honey.name, d_hon.expiry_days);
    assert_ne!(d_cav.quality_metrics[0].label, d_hon.quality_metrics[0].label);
    assert_ne!(d_lem.seasonal_months, d_mng.seasonal_months);
    assert!(d_wag.chemicals[0].0.contains("Iron"));
}

#[test]
fn visual_search_matches_catalog_not_hardcoded_fallback() {
    let lemons = match_product_by_description("lemon");
    assert!(!lemons.is_empty());
    assert!(lemons.iter().any(|p| p.name.to_ascii_lowercase().contains("lemon")));

    let none = match_product_by_description("zzzzqqqqnonexistent");
    assert!(none.is_empty());

    assert_eq!(suggest_ai_theme_hex("deep ocean wave"), "#00BCD4");
}

#[test]
fn all_themes_and_languages_present() {
    assert_eq!(THEMES.len(), 10);
    assert!(parse_hex_color("#8B5CF6").is_some());
    assert!(parse_hex_color("#abc").is_some());
    assert!(parse_hex_color("zzz").is_none());

    assert_eq!(Language::SYSTEM_TIER, [Language::English, Language::Bonjio, Language::Vangla]);
    assert_eq!(Language::STANDARD_TIER.len(), 6);
    assert!(Language::STANDARD_TIER.contains(&Language::Bangla));
    assert_eq!(Language::ALL.len(), 9);
    assert!(Language::Bonjio.is_system_tier());
    assert!(Language::Vangla.is_system_tier());
    assert!(!Language::Bangla.is_system_tier());
    for lang in Language::ALL {
        assert!(lang.has_translation_pack(), "{lang:?} should have live pack");
    }

    // Standard tier translates content (shopping_cart) while preserving system headers in English
    assert_ne!(tr(Language::Bangla).shopping_cart, tr(Language::English).shopping_cart);
    assert_eq!(tr(Language::Bangla).verification_test_header, "Verification Test");
    assert_eq!(tr(Language::Hindi).aurora_header, "Aurora Animations");

    // Full System tier (Bonjio & Vangla) packs load cleanly (uploaded pack covers 540 original anims + 3,000 products)
    for lang in [Language::Bonjio, Language::Vangla] {
        let (ui_n, anim_n, prod_n) = quake_rust::lang_packs::pack_counts(lang);
        assert!(ui_n >= 1020, "{lang:?} UI count too low: {ui_n}");
        assert!(anim_n >= 540, "{lang:?} Aurora anim count too low: {anim_n}");
        assert_eq!(prod_n, 3000, "{lang:?} catalog count mismatch: {prod_n}");
        assert_ne!(tr(lang).shopping_cart, tr(Language::English).shopping_cart);
        assert_ne!(tr(lang).verification_test_header, "Verification Test");
        assert_ne!(tr(lang).aurora_header, "Aurora Animations");
        let p = find_product("1p").unwrap();
        assert_ne!(quake_rust::lang_packs::prod_name(lang, p), p.name);
        assert_ne!(quake_rust::lang_packs::prod_desc(lang, p), p.description);
    }

    let mut profiles = HashSet::new();
    for lang in Language::ALL {
        profiles.insert(tr(lang).shopping_cart);
    }
    // All 9 languages now have distinct live shopping_cart translations!
    assert_eq!(profiles.len(), 9);
}

#[test]
fn v3_3_defaults_dark_default_anim_and_sticky_bar_on() {
    let data = quake_rust::data::PersistedData::default();
    assert!(data.is_dark_theme, "dark mode must default to ON in v3.3.1");
    assert_eq!(data.selected_animation, quake_rust::data::AnimationStyle::Default, "Default animation must be default in v3.3.1");
    assert!(data.sticky_product_bar, "sticky product bottom bar must default to ON in v3.3.1");
    assert!((data.scroll_speed - 1.8).abs() < 0.01, "scroll_speed must default to snappier 1.8x");
    assert_eq!(quake_rust::data::constants::APP_VERSION, "3.4.0-test");
    assert!(data.card_config.show_volume, "volume must be ON on cards by default");
    assert!(!data.card_config.show_veg_non_veg, "veg/non-veg starts OFF so AI toggle visibly enables it");
    assert!(data.collapse_banner_on_scroll, "collapse banner on scroll must default to ON even in Clean");
    assert!(data.show_ai_pill, "persistent AI pill must default to ON");
    assert!(data.strip_config.enabled, "minimal category strip must default to ON");
    // Ensure old JSON missing new QuakeTEST fields deserializes cleanly with defaults
    let j = serde_json::to_value(&data).unwrap();
    let mut obj = j.as_object().unwrap().clone();
    obj.remove("sticky_product_bar");
    obj.remove("scroll_speed");
    obj.remove("card_config");
    obj.remove("layout_mode");
    obj.remove("collapse_banner_on_scroll");
    obj.remove("show_ai_pill");
    let decoded: quake_rust::data::PersistedData = serde_json::from_value(serde_json::Value::Object(obj)).unwrap();
    assert!(decoded.sticky_product_bar);
    assert!(decoded.card_config.show_volume);
    assert!(decoded.collapse_banner_on_scroll);
    assert!(decoded.show_ai_pill);
    assert!((decoded.scroll_speed - 1.8).abs() < 0.01);
}

#[test]
fn auth_validation_lockout_and_constant_time_eq() {
    use quake_rust::auth::{
        AuthConfig, AuthRateLimiter, constant_time_eq, password_strength_score,
        validate_email, validate_https_domain_url, validate_password_strong,
    };

    assert_eq!(validate_email("  Alice@Example.COM ").unwrap(), "alice@example.com");
    assert!(validate_email("bad-email").is_err());
    assert!(validate_email("a..b@example.com").is_err());
    assert!(validate_email("alice@example.c").is_err());
    assert!(validate_email("alice bob@example.com").is_err());

    assert!(validate_https_domain_url("https://images.pexels.com/photos/123.jpg"));
    assert!(!validate_https_domain_url("http://images.pexels.com/photos/123.jpg"));
    assert!(!validate_https_domain_url("https://127.0.0.1/secret"));
    assert!(!validate_https_domain_url("https://user:pass@example.com/a"));
    assert!(!validate_https_domain_url("https://example.com/has space"));
    assert!(!validate_https_domain_url("https://"));

    assert!(validate_password_strong("StrongPass1").is_ok());
    assert!(validate_password_strong("weak").is_err());
    assert!(validate_password_strong("alllowercase1").is_err());
    assert!(validate_password_strong("NoDigitsHere").is_err());
    assert!(password_strength_score("Str0ng!Pass123").0 >= 4);

    assert!(constant_time_eq(b"secret-tok", b"secret-tok"));
    assert!(!constant_time_eq(b"secret-tok", b"secret-toX"));
    assert!(!constant_time_eq(b"short", b"longer"));

    let mut rl = AuthRateLimiter::default();
    for _ in 0..4 {
        rl.record_failure(1000);
        assert!(!rl.is_locked(1000));
    }
    rl.record_failure(1000);
    assert!(rl.is_locked(1000));
    assert_eq!(rl.remaining_lockout_secs(1000), 60);
    rl.record_success();
    assert!(!rl.is_locked(1000));

    let bad_http = AuthConfig {
        api_key: "AIzaTest".to_owned(),
        custom_base_url: "http://insecure.example.com".to_owned(),
    };
    assert!(bad_http.effective_base_url().is_err(), "plaintext http:// auth endpoints must be rejected");
}

#[test]
fn per_card_shimmer_is_strictly_isolated_and_toast_pauses_when_expanded() {
    use quake_rust::animations::{AuroraConfig, AuroraEngine, AuroraIntensity, ids};

    let cfg = AuroraConfig::default();
    let mut eng = AuroraEngine::new();
    eng.begin_frame(1.0, true, AuroraIntensity::Balanced);
    // Active card A shines; untouched card B NEVER shines in the same frame!
    assert!(eng.per_card_shimmer(&cfg, ids::SHIMMER_CARD, 1001, true, 0.85).is_some());
    assert!(eng.per_card_shimmer(&cfg, ids::SHIMMER_CARD, 2002, false, 0.85).is_none());

    // Toast pauses expiry while expanded, expires after 3.0s when collapsed
    let tmp = std::env::temp_dir().join("quake_rust_toast_tests");
    let _ = std::fs::remove_dir_all(&tmp);
    quake_rust::storage::init_dirs(tmp.join("data"), tmp.join("cache"));
    let mut state = AppState::load();
    let p = find_product("1p").unwrap();
    state.add_or_increment_cart(p);
    let t = state.toast.as_mut().expect("toast should appear on add to cart");
    assert!(!t.details.is_empty(), "Added to Cart pill must include structured details");
    t.expanded = true;
    t.created_at = std::time::Instant::now() - std::time::Duration::from_secs(10);
    state.tick_timers();
    assert!(state.toast.is_some(), "expanded toast must NOT time out");
    state.toast.as_mut().unwrap().expanded = false;
    state.tick_timers();
    assert!(state.toast.is_none(), "collapsed toast must expire after 3.0s");
}

#[test]
fn catalog_images_contain_zero_known_bad_mismatches() {
    for p in PRODUCTS {
        assert!(!p.image_query.contains("30278116"), "tea mug leaked on {}", p.id);
        assert!(!p.image_query.contains("5202126"), "sparse table leaked on {}", p.id);
        assert!(!p.image_query.contains("5187658"), "forbidden id leaked on {}", p.id);
        let l = p.name.to_ascii_lowercase();
        if l.contains("caviar") {
            assert!(!p.image_query.contains("14062142"), "salmon leaked onto caviar {}", p.id);
        }
        if l.contains("broccoli") {
            assert!(!p.image_query.contains("15279926"), "carrots leaked onto broccoli {}", p.id);
        }
        if l.contains("spinach") {
            assert!(!p.image_query.contains("41497878"), "cucumbers leaked onto spinach {}", p.id);
        }
        if l.contains("basmati") {
            assert!(!p.image_query.contains("1640767"), "granola jar leaked onto rice {}", p.id);
        }
        if l.contains("bird’s nest") || l.contains("bird's nest") {
            assert!(!p.image_query.contains("4480158"), "honey jar leaked onto bird's nest {}", p.id);
        }
        if l.contains("biscotti") {
            assert!(!p.image_query.contains("3252137"), "Oreo cookie leaked onto biscotti {}", p.id);
        }
    }
}

#[test]
fn state_cart_qty_trade_and_deterministic_graph() {
    let tmp = std::env::temp_dir().join("quake_rust_unit_tests");
    let _ = std::fs::remove_dir_all(&tmp);
    quake_rust::storage::init_dirs(tmp.join("data"), tmp.join("cache"));
    let mut state = AppState::load();
    state.data.cart.clear();
    let p = find_product("1p").unwrap();
    state.add_or_increment_cart(p);
    state.add_or_increment_cart(p);
    assert_eq!(state.data.cart.len(), 1);
    assert_eq!(state.cart_total_qty(), 2);

    // Security alerts always true invariant
    assert!(state.data.notifications.security_alerts);

    // Graph series deterministic across calls
    assert_eq!(state.graph_series(), state.graph_series());

    // Trade validation rejects overdraft & zero
    state.data.qwik_balance = 100;
    state.trade_amount = "500".to_owned();
    assert!(state.record_qwik_trade(TradeMode::Sell).is_err());
    state.trade_amount = "0".to_owned();
    assert!(state.record_qwik_trade(TradeMode::Buy).is_err());

    // Card checkout validation rejects empty card details
    state.data.selected_payment = PaymentMethod::Card;
    state.data.delivery_location = "Mumbai".to_owned();
    assert!(state.place_order().is_err());
}

#[test]
fn all_product_and_theme_images_use_verified_pexels_cdn() {
    for p in PRODUCTS {
        assert!(
            p.image_query.starts_with("https://images.pexels.com/photos/"),
            "product {} still uses non-Pexels URL: {}",
            p.id,
            p.image_query
        );
        assert!(!p.image_query.contains("a.asim.sh"), "legacy URL leaked in {}", p.id);
    }
    for def in THEMES {
        assert!(
            def.image_query.starts_with("https://images.pexels.com/photos/"),
            "theme {} still uses non-Pexels URL: {}",
            def.name,
            def.image_query
        );
        for b in def.banner_queries {
            assert!(
                b.starts_with("https://images.pexels.com/photos/"),
                "banner for {} still uses non-Pexels URL: {}",
                def.name,
                b
            );
        }
    }
    for (handle, avatar) in quake_rust::data::constants::QWIK_CONTACTS {
        assert!(
            avatar.starts_with("https://images.pexels.com/photos/"),
            "contact {} uses non-Pexels URL: {}",
            handle,
            avatar
        );
    }
}

#[test]
fn multi_level_back_stack_includes_aurora_and_haptic_default() {
    use quake_rust::data::AppTab;
    use quake_rust::platform::HapticStrength;
    use quake_rust::state::ProfileTab;

    let tmp = std::env::temp_dir().join("quake_rust_nav_tests");
    let _ = std::fs::remove_dir_all(&tmp);
    quake_rust::storage::init_dirs(tmp.join("data"), tmp.join("cache"));
    let mut state = AppState::load();

    assert_eq!(state.data.haptic_strength, HapticStrength::Medium);
    let json = serde_json::to_string(&HapticStrength::Strong).unwrap();
    assert_eq!(serde_json::from_str::<HapticStrength>(&json).unwrap(), HapticStrength::Strong);

    // Push 4 overlays: Profile -> ThemeOptions -> AuroraSettings -> ProductDetails("1p")
    state.overlay = Overlay::None;
    state.overlay_stack.clear();
    state.active_tab = AppTab::Qwik;
    state.open_overlay(Overlay::Profile(ProfileTab::Orders));
    state.open_overlay(Overlay::ThemeOptions);
    state.open_overlay(Overlay::AuroraSettings);
    state.open_overlay(Overlay::ProductDetails("1p"));

    assert!(state.navigate_back());
    assert!(matches!(state.overlay, Overlay::AuroraSettings));
    assert!(state.navigate_back());
    assert!(matches!(state.overlay, Overlay::ThemeOptions));
    assert!(state.navigate_back());
    assert!(matches!(state.overlay, Overlay::Profile(ProfileTab::Orders)));
    assert!(state.navigate_back());
    assert!(matches!(state.overlay, Overlay::None));
    // Next back switches non-Home tab back to Home
    assert!(state.navigate_back());
    assert_eq!(state.active_tab, AppTab::Home);
    // At root Home nothing left to pop
    assert!(!state.navigate_back());
}

#[test]
fn ai_db_and_agent_tools_execute_all_user_examples() {
    let tmp = std::env::temp_dir().join("quake_test_agent_unit");
    let _ = std::fs::remove_dir_all(&tmp);
    quake_rust::storage::init_dirs(tmp.join("data"), tmp.join("cache"));

    // 1. Cached DB indexes all 3,000 products cleanly
    let db = quake_rust::ai_db::AiCatalogDb::build_in_memory_for_test();
    assert_eq!(db.records.len(), PRODUCTS.len());
    assert!(db.item_types.len() >= 10, "expected rich item types, got {:?}", db.item_types);
    assert!(db.veg_count() > 0 && db.non_veg_count() > 0);
    for rec in &db.records {
        if rec.name.to_ascii_lowercase().contains("avocado") {
            assert!(rec.is_veg, "avocado cultivar '{}' must be Veg", rec.name);
            assert_ne!(rec.item_type, "Meat & Poultry", "avocado '{}' must not be Meat", rec.name);
        }
    }

    let mut state = AppState::load();
    state.data.cart.clear();
    state.data.is_dark_theme = false;
    state.data.selected_design = quake_rust::data::DesignId::Farm;
    state.data.card_config.show_veg_non_veg = false;

    // Example 1: "food i want to order under 70,000 with more than 300gm protein"
    state.submit_agent_prompt("food i want to order under 70,000 with more than 300gm protein".to_owned());
    let sub = state.cart_subtotal();
    assert!(sub > 0 && sub <= 70_000, "bundle subtotal {sub} must be within ₹70,000");
    let total_prot: f32 = state
        .data
        .cart
        .iter()
        .filter_map(|ci| db.get(&ci.product_id).map(|r| r.protein_pack * ci.quantity as f32))
        .sum();
    assert!(total_prot >= 300.0, "bundle protein {total_prot}g must meet >300g target");

    // Example 2: "I would like to see if a product is veg or non veg on the card , please make sure I can do that"
    state.submit_agent_prompt("I would like to see if a product is veg or non veg on the card , please make sure I can do that".to_owned());
    assert!(state.data.card_config.show_veg_non_veg, "agent must turn ON veg/non-veg card symbol");

    // Undo reverts Example 2 cleanly
    let last_idx = state.ai_chat.len() - 1;
    state.undo_agent_message(last_idx);
    assert!(!state.data.card_config.show_veg_non_veg, "undo must revert card setting");

    // Example 3: "switch me to dark mode and paint theme"
    state.submit_agent_prompt("switch me to dark mode and paint theme".to_owned());
    assert!(state.data.is_dark_theme, "agent must switch to dark mode");
    assert_eq!(state.data.selected_design, quake_rust::data::DesignId::Painting, "agent must switch to Painting theme");

    // Layout Pro command: "switch to 2-column grid"
    state.submit_agent_prompt("switch to 2-column grid".to_owned());
    assert_eq!(state.data.selected_ui, quake_rust::data::UiStyle::Pro);
    assert_eq!(state.data.layout_mode, quake_rust::data::ProductLayoutMode::Grid2);
}

