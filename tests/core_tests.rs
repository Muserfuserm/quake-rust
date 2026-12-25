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
fn aurora_catalog_has_540_unique_toggleable_animations() {
    assert!(AURORA_ANIMATIONS.len() >= 500);
    assert_eq!(AURORA_ANIMATIONS.len(), 540);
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
        assert!(count >= 40, "group {:?} has too few animations: {count}", g);
    }

    let mut cfg = AuroraConfig::default();
    assert_eq!(cfg.active_count(), 540);

    cfg.toggle_group(AuroraGroup::CalmAmbient);
    assert_eq!(cfg.group_counts(AuroraGroup::CalmAmbient).0, 0);
    assert!(!cfg.is_enabled(quake_rust::animations::ids::AMBIENT_PLUS_TITLE));
    assert!(cfg.active_count() < 540);

    // Re-enabling a single item inside a muted group enables just that one item
    cfg.toggle_anim(quake_rust::animations::ids::AMBIENT_PLUS_TITLE);
    assert_eq!(cfg.group_counts(AuroraGroup::CalmAmbient).0, 1);

    cfg.apply_preset(AuroraPreset::CalmQol);
    let calm_cnt = cfg.active_count();
    assert!(calm_cnt > 150 && calm_cnt < 540);

    cfg.apply_preset(AuroraPreset::AllOff);
    assert_eq!(cfg.active_count(), 0);

    cfg.apply_preset(AuroraPreset::AllOn);
    assert_eq!(cfg.active_count(), 540);

    let json = serde_json::to_string(&cfg).unwrap();
    let decoded: AuroraConfig = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded.active_count(), 540);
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
fn civil_date_calendar_math() {
    assert_eq!(civil_from_days(0), (1970, 1, 1));
    assert_eq!(civil_from_days(19_782), (2024, 2, 29)); // leap day
    assert_eq!(civil_from_days(20_811), (2026, 12, 24));
    assert_eq!(format_commas(1_250_000), "1,250,000");
}

#[test]
fn nutrition_serials_and_family_compounds_are_authentic() {
    let p = find_product("1p").unwrap();
    let a = product_details_data(p);
    let b = product_details_data(p);
    assert_eq!(a.serial, b.serial);
    assert!(a.nutrition.calories > 0);

    // Beef/wagyu gets Heme Iron rather than "Natural Fertilizer"
    let beef = PRODUCTS.iter().find(|x| x.name.to_ascii_lowercase().contains("wagyu")).unwrap();
    let beef_info = product_details_data(beef);
    assert_ne!(beef_info.chemicals[0].0, "Natural Fertilizer");
    assert!(beef_info.chemicals[0].0.contains("Iron"));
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

    // Full System tier (Bonjio & Vangla) translates EVERYTHING including system headers, Aurora 540, and 3,000 products!
    for lang in [Language::Bonjio, Language::Vangla] {
        let (ui_n, anim_n, prod_n) = quake_rust::lang_packs::pack_counts(lang);
        assert!(ui_n >= 1020, "{lang:?} UI count too low: {ui_n}");
        assert_eq!(anim_n, 540, "{lang:?} Aurora anim count mismatch: {anim_n}");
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
