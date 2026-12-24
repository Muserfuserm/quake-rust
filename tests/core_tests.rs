use std::collections::HashSet;

use quake_rust::ai_service::{match_product_by_description, suggest_ai_theme_hex};
use quake_rust::data::{Category, Language, PRODUCTS, PaymentMethod, find_product};
use quake_rust::formatters::{
    civil_from_days, format_card_expiry, format_card_number, format_commas, validate_card,
};
use quake_rust::i18n::tr;
use quake_rust::nutrition::product_details_data;
use quake_rust::state::{AppState, TradeMode};
use quake_rust::theme::{THEMES, parse_hex_color};

#[test]
fn catalog_has_211_unique_products() {
    assert_eq!(PRODUCTS.len(), 211);
    let mut ids = HashSet::new();
    let mut tuples = HashSet::new();
    for p in PRODUCTS {
        assert!(ids.insert(p.id), "duplicate product id: {}", p.id);
        let key = (p.name, p.volume, p.price);
        assert!(tuples.insert(key), "exact duplicate product: {key:?}");
    }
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
fn nutrition_serials_are_deterministic() {
    let p = find_product("1p").unwrap();
    let a = product_details_data(p);
    let b = product_details_data(p);
    assert_eq!(a.serial, b.serial);
    assert!(a.nutrition.calories > 0);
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

    let mut profiles = HashSet::new();
    for lang in Language::ALL {
        profiles.insert(tr(lang).shopping_cart);
    }
    assert_eq!(profiles.len(), 7);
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
