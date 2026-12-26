use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::ai_db::global_db;
use crate::data::{
    AnimationStyle, CardCornerStyle, CardCustomization, CardDensity, CartItem,
    CatalogSort, CategoryStripConfig, DesignId, DietaryFilter, Language,
    PersistedData, PriceRangeFilter, ProductLayoutMode, UiStyle, find_product,
};
use crate::formatters::format_inr;
use crate::storage;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AgentProvider {
    #[default]
    KoaDecisions,
    OpenRouter,
    Gemini,
    OpenAiCompat,
    LocalFast,
}

impl AgentProvider {
    pub const ALL: [Self; 5] = [
        Self::KoaDecisions,
        Self::OpenRouter,
        Self::Gemini,
        Self::OpenAiCompat,
        Self::LocalFast,
    ];
    pub const fn label(self) -> &'static str {
        match self {
            Self::KoaDecisions => "Koa",
            Self::OpenRouter => "OpenRouter",
            Self::Gemini => "Gemini",
            Self::OpenAiCompat => "Custom",
            Self::LocalFast => "Local",
        }
    }
}

pub const DEFAULT_KOA_BASE_URL: &str = "https://labs.agentforce.com/v1";
pub const DEFAULT_KOA_MODEL: &str = "koa-decisions";
pub const DEFAULT_OPENROUTER_BASE_URL: &str = "https://openrouter.ai/api/v1";
pub const DEFAULT_OPENROUTER_MODEL: &str = "mistralai/mistral-5-nano";

/// Build-time injected credentials (set via QUAKE_KOA_API_KEY / QUAKE_OPENROUTER_API_KEY; never committed to git).
const BUILD_KOA_API_KEY: Option<&str> = option_env!("QUAKE_KOA_API_KEY");
const BUILD_OPENROUTER_API_KEY: Option<&str> = option_env!("QUAKE_OPENROUTER_API_KEY");

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AgentConfig {
    pub provider: AgentProvider,
    pub koa_api_key: String,
    pub koa_base_url: String,
    pub koa_model: String,
    pub openrouter_api_key: String,
    pub openrouter_model: String,
    pub api_key: String,
    pub base_url: String,
    pub model: String,
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            provider: AgentProvider::KoaDecisions,
            koa_api_key: String::new(),
            koa_base_url: DEFAULT_KOA_BASE_URL.to_owned(),
            koa_model: DEFAULT_KOA_MODEL.to_owned(),
            openrouter_api_key: String::new(),
            openrouter_model: DEFAULT_OPENROUTER_MODEL.to_owned(),
            api_key: String::new(),
            base_url: DEFAULT_OPENROUTER_BASE_URL.to_owned(),
            model: DEFAULT_OPENROUTER_MODEL.to_owned(),
        }
    }
}

impl AgentConfig {
    pub fn effective_koa_key(&self) -> &str {
        if let Some(k) = BUILD_KOA_API_KEY {
            let t = k.trim();
            if !t.is_empty() {
                return t;
            }
        }
        self.koa_api_key.trim()
    }

    pub fn effective_koa_base_url(&self) -> &str {
        let b = self.koa_base_url.trim();
        if b.is_empty() { DEFAULT_KOA_BASE_URL } else { b }
    }

    pub fn effective_koa_model(&self) -> &str {
        let m = self.koa_model.trim();
        if m.is_empty() { DEFAULT_KOA_MODEL } else { m }
    }

    pub fn effective_openrouter_key(&self) -> &str {
        if let Some(k) = BUILD_OPENROUTER_API_KEY {
            let t = k.trim();
            if !t.is_empty() {
                return t;
            }
        }
        let k = self.openrouter_api_key.trim();
        if !k.is_empty() {
            k
        } else {
            ""
        }
    }

    pub fn effective_openrouter_model(&self) -> &str {
        let m = self.openrouter_model.trim();
        if !m.is_empty() { m } else { DEFAULT_OPENROUTER_MODEL }
    }

    pub fn has_koa_key(&self) -> bool {
        !self.effective_koa_key().is_empty()
    }

    pub fn has_openrouter_key(&self) -> bool {
        !self.effective_openrouter_key().is_empty()
    }

    pub fn is_live_llm(&self) -> bool {
        self.has_koa_key() || self.has_openrouter_key()
    }

    pub fn badge_label(&self) -> String {
        if self.has_koa_key() && self.has_openrouter_key() {
            "Koa Decisions + Mistral 5 Nano".to_owned()
        } else if self.has_koa_key() {
            "Koa Decisions".to_owned()
        } else if self.has_openrouter_key() {
            "Mistral 5 Nano".to_owned()
        } else {
            "Koa Decisions • Offline fallback".to_owned()
        }
    }

    pub fn effective_base_url(&self) -> &str {
        match self.provider {
            AgentProvider::KoaDecisions => self.effective_koa_base_url(),
            AgentProvider::OpenRouter => {
                let b = self.base_url.trim();
                if b.is_empty() || !b.contains("openrouter.ai") { DEFAULT_OPENROUTER_BASE_URL } else { b }
            }
            AgentProvider::OpenAiCompat => self.base_url.trim(),
            AgentProvider::Gemini => "https://generativelanguage.googleapis.com/v1beta",
            AgentProvider::LocalFast => "",
        }
    }
}

fn config_path() -> PathBuf {
    storage::files_dir().join("ai_agent_config.json")
}

#[cfg(unix)]
fn write_private_file(path: &PathBuf, data: &str) {
    use std::os::unix::fs::PermissionsExt;
    let tmp = path.with_extension("json.tmp");
    if fs::write(&tmp, data).is_ok() {
        let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600));
        let _ = fs::rename(&tmp, path);
    }
}

#[cfg(not(unix))]
fn write_private_file(path: &PathBuf, data: &str) {
    let tmp = path.with_extension("json.tmp");
    if fs::write(&tmp, data).is_ok() {
        let _ = fs::rename(&tmp, path);
    }
}

pub fn load_agent_config() -> AgentConfig {
    fs::read_to_string(config_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_agent_config(cfg: &AgentConfig) {
    if let Ok(json) = serde_json::to_string(cfg) {
        write_private_file(&config_path(), &json);
    }
}

#[derive(Debug, Clone)]
pub struct AgentToolTrace {
    pub tool: String,
    pub args_summary: String,
    pub result_summary: String,
    pub ok: bool,
}

#[derive(Debug, Clone)]
pub struct AgentProductChip {
    pub id: String,
    pub name: String,
    pub price: u32,
    pub subtitle: String,
}

#[derive(Debug, Clone)]
pub struct AgentUndoSnapshot {
    pub cart: Vec<CartItem>,
    pub card_config: CardCustomization,
    pub is_dark_theme: bool,
    pub selected_design: DesignId,
    pub selected_ui: UiStyle,
    pub layout_mode: ProductLayoutMode,
    pub strip_config: CategoryStripConfig,
    pub collapse_banner_on_scroll: bool,
    pub selected_animation: AnimationStyle,
    pub show_ai_pill: bool,
}

#[derive(Debug, Clone)]
pub struct AgentChatMessage {
    pub is_user: bool,
    pub text: String,
    pub traces: Vec<AgentToolTrace>,
    pub product_chips: Vec<AgentProductChip>,
    pub undo: Option<AgentUndoSnapshot>,
    pub undone: bool,
    pub engine_label: Option<String>,
    pub can_think_harder: bool,
}

/// Typed snapshot of non-persistent catalog filters passed to/from the agent.
#[derive(Debug, Clone, Default)]
pub struct FilterPatch {
    pub search_query: Option<String>,
    pub sort: Option<CatalogSort>,
    pub item_type: Option<Option<String>>,
    pub price_range: Option<PriceRangeFilter>,
    pub dietary: Option<DietaryFilter>,
    pub high_protein_only: Option<bool>,
    pub low_calorie_only: Option<bool>,
    pub certified_only: Option<bool>,
    pub discount_20_only: Option<bool>,
    pub top_rated_only: Option<bool>,
    pub selected_only: Option<bool>,
    pub origin_region: Option<Option<String>>,
    pub reset_all: bool,
}

#[derive(Debug, Clone)]
pub struct CardConfigPatch {
    pub show_price: Option<bool>,
    pub show_mrp_strike: Option<bool>,
    pub show_discount_badge: Option<bool>,
    pub show_volume: Option<bool>,
    pub show_unit_price: Option<bool>,
    pub show_veg_non_veg: Option<bool>,
    pub show_category_label: Option<bool>,
    pub show_item_type: Option<bool>,
    pub show_origin: Option<bool>,
    pub show_rating: Option<bool>,
    pub show_freshness: Option<bool>,
    pub show_protein: Option<bool>,
    pub show_calories: Option<bool>,
    pub show_certification: Option<bool>,
    pub show_description: Option<bool>,
    pub show_wishlist_btn: Option<bool>,
    pub show_add_btn: Option<bool>,
    pub show_select_btn: Option<bool>,
    pub show_ribbon: Option<bool>,
    pub show_stock_dot: Option<bool>,
    pub corner_style: Option<CardCornerStyle>,
    pub density: Option<CardDensity>,
    pub preset_reset: bool,
    pub preset_all_on: bool,
    pub preset_minimal: bool,
}

impl Default for CardConfigPatch {
    fn default() -> Self {
        Self {
            show_price: None,
            show_mrp_strike: None,
            show_discount_badge: None,
            show_volume: None,
            show_unit_price: None,
            show_veg_non_veg: None,
            show_category_label: None,
            show_item_type: None,
            show_origin: None,
            show_rating: None,
            show_freshness: None,
            show_protein: None,
            show_calories: None,
            show_certification: None,
            show_description: None,
            show_wishlist_btn: None,
            show_add_btn: None,
            show_select_btn: None,
            show_ribbon: None,
            show_stock_dot: None,
            corner_style: None,
            density: None,
            preset_reset: false,
            preset_all_on: false,
            preset_minimal: false,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ThemePatch {
    pub is_dark_theme: Option<bool>,
    pub selected_design: Option<DesignId>,
    pub selected_animation: Option<AnimationStyle>,
    pub sticky_product_bar: Option<bool>,
    pub collapse_banner_on_scroll: Option<bool>,
    pub show_ai_pill: Option<bool>,
    pub scroll_speed: Option<f32>,
    pub language: Option<Language>,
}

#[derive(Debug, Clone, Default)]
pub struct LayoutPatch {
    pub ui_style: Option<UiStyle>,
    pub layout_mode: Option<ProductLayoutMode>,
    pub strip_enabled: Option<bool>,
    pub extra_strip_selectors: Option<bool>,
}

#[derive(Debug, Clone)]
pub enum AgentScreenTarget {
    Home,
    Cart,
    Checkout,
    Profile,
    Themes,
    CardCustomisation,
    ProCustomisations,
    ProductDetails(String),
    Qwik,
    QuakePlus,
}

/// Every tool the AI agent can invoke against the QuakeTEST app.
#[derive(Debug, Clone)]
pub enum AgentToolCall {
    SearchCatalog {
        keyword: Option<String>,
        item_type: Option<String>,
        veg_only: Option<bool>,
        max_price: Option<u32>,
        min_protein_pack: Option<f32>,
        max_calories_pack: Option<u32>,
        limit: usize,
    },
    BuildNutritionBundle {
        max_budget_inr: u32,
        min_protein_g: f32,
        max_calories: Option<u32>,
        veg_only: Option<bool>,
        item_type: Option<String>,
        keyword: Option<String>,
        auto_add_to_cart: bool,
    },
    AddToCart {
        product_id: String,
        qty: u32,
    },
    AddSelectedToCart,
    RemoveFromCart {
        query: String,
    },
    ClearCart,
    GetCartSummary,
    ClearSelected,
    CompareSelected,
    DescribeSelected,
    UpdateCardConfig(CardConfigPatch),
    UpdateThemeSettings(ThemePatch),
    UpdateLayout(LayoutPatch),
    SetCatalogFilters(FilterPatch),
    OpenScreen(AgentScreenTarget),
    GetAppState,
}

pub struct PendingAgentReply {
    pub rx: Receiver<AgentLlmOutcome>,
    pub started_label: &'static str,
}

pub enum AgentLlmOutcome {
    Done {
        reply_text: String,
        tool_calls: Vec<AgentToolCall>,
        engine_label: String,
        can_think_harder: bool,
    },
    FallbackLocal {
        reason: String,
    },
}

pub struct PendingSmartSearch {
    pub rx: Receiver<SmartSearchOutcome>,
    pub query: String,
}

#[derive(Debug, Clone)]
pub struct SmartSearchOutcome {
    pub patch: FilterPatch,
    pub summary: String,
    pub used_koa: bool,
}

/// Context passed to the live LLM or local planner so it sees selected products & live app state.
#[derive(Debug, Clone)]
pub struct AgentAppContext {
    pub selected_ids: Vec<String>,
    pub cart_items_count: u32,
    pub cart_subtotal_inr: u32,
    pub is_dark: bool,
    pub design_name: String,
    pub ui_style_name: String,
    pub layout_name: String,
    pub card_veg_non_veg: bool,
    pub card_volume: bool,
    pub selected_summary: String,
}

/// Capture an undo snapshot of mutable state before executing agent tool calls.
pub fn snapshot_undo(data: &PersistedData) -> AgentUndoSnapshot {
    AgentUndoSnapshot {
        cart: data.cart.clone(),
        card_config: data.card_config.clone(),
        is_dark_theme: data.is_dark_theme,
        selected_design: data.selected_design,
        selected_ui: data.selected_ui,
        layout_mode: data.layout_mode,
        strip_config: data.strip_config.clone(),
        collapse_banner_on_scroll: data.collapse_banner_on_scroll,
        selected_animation: data.selected_animation,
        show_ai_pill: data.show_ai_pill,
    }
}

pub fn restore_undo(data: &mut PersistedData, snap: &AgentUndoSnapshot) {
    data.cart = snap.cart.clone();
    data.card_config = snap.card_config.clone();
    data.is_dark_theme = snap.is_dark_theme;
    data.selected_design = snap.selected_design;
    data.selected_ui = snap.selected_ui;
    data.layout_mode = snap.layout_mode;
    data.strip_config = snap.strip_config.clone();
    data.collapse_banner_on_scroll = snap.collapse_banner_on_scroll;
    data.selected_animation = snap.selected_animation;
    data.show_ai_pill = snap.show_ai_pill;
}

/// Extract numeric Indian/Western rupee amounts like "70,000", "70k", "₹12,500", "5000".
fn extract_budget_inr(low: &str) -> Option<u32> {
    let markers = ["under ", "below ", "within ", "budget ", "max ", "upto ", "up to ", "less than ", "₹", "rs ", "rs.", "inr "];
    for m in markers {
        if let Some(pos) = low.find(m) {
            let tail = &low[pos + m.len()..];
            if let Some(n) = parse_amount_prefix(tail) {
                if n >= 50 && !tail.trim_start().starts_with("g") {
                    return Some(n);
                }
            }
        }
    }
    // Fallback: look for any standalone number with commas or 'k' or >= 500 not tied to protein/cal/gm
    for tok in low.split_whitespace() {
        let clean = tok.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != ',' && c != '.');
        if clean.ends_with('g') || clean.ends_with("gm") || clean.ends_with("kg") || clean.ends_with("kcal") {
            continue;
        }
        if let Some(n) = parse_amount_prefix(clean) {
            if n >= 500 {
                return Some(n);
            }
        }
    }
    None
}

fn parse_amount_prefix(s: &str) -> Option<u32> {
    let s = s.trim_start_matches(|c: char| c == '₹' || c == ' ' || c == ':' || c == '=');
    let mut digits = String::new();
    let mut saw_dot = false;
    let mut chars = s.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_ascii_digit() {
            digits.push(c);
            chars.next();
        } else if c == ',' {
            chars.next();
        } else if c == '.' && !saw_dot {
            saw_dot = true;
            digits.push(c);
            chars.next();
        } else {
            break;
        }
    }
    if digits.is_empty() {
        return None;
    }
    let val: f64 = digits.parse().ok()?;
    let mult = match chars.peek().copied() {
        Some('k') | Some('K') => 1_000.0,
        Some('l') | Some('L') => 100_000.0,
        _ => 1.0,
    };
    Some((val * mult).round().clamp(0.0, 10_000_000.0) as u32)
}

fn extract_protein_g(low: &str) -> Option<f32> {
    let mut best: Option<f32> = None;
    let words: Vec<&str> = low.split_whitespace().collect();
    for (i, w) in words.iter().enumerate() {
        let next_is_prot = words.get(i + 1).is_some_and(|nw| nw.contains("protein") || nw.starts_with("prot"));
        let prev_is_prot = i > 0 && (words[i - 1].contains("protein") || words[i - 1] == "than" && i > 1 && words[i - 2].contains("protein"));
        let clean = w.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '.');
        let stripped = clean
            .strip_suffix("grams")
            .or_else(|| clean.strip_suffix("gram"))
            .or_else(|| clean.strip_suffix("gm"))
            .or_else(|| clean.strip_suffix("g"))
            .unwrap_or(clean);
        let has_g_unit = stripped.len() < clean.len()
            || words.get(i + 1).is_some_and(|nw| {
                let nw = nw.trim_matches(|c: char| !c.is_ascii_alphabetic());
                matches!(nw, "g" | "gm" | "gram" | "grams")
            });
        let near_prot = next_is_prot
            || prev_is_prot
            || (words.get(i + 2).is_some_and(|nw| nw.contains("protein")) && has_g_unit);
        if near_prot {
            if let Ok(v) = stripped.parse::<f32>() {
                if v > 0.0 && v <= 10_000.0 {
                    best = Some(v);
                    break;
                }
            }
        }
    }
    best
}

fn extract_max_calories(low: &str) -> Option<u32> {
    if !low.contains("cal") && !low.contains("kcal") {
        return None;
    }
    let words: Vec<&str> = low.split_whitespace().collect();
    for (i, w) in words.iter().enumerate() {
        let clean = w.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        let stripped = clean.strip_suffix("kcal").or_else(|| clean.strip_suffix("cal")).unwrap_or(clean);
        let near_cal = stripped.len() < clean.len()
            || words.get(i + 1).is_some_and(|nw| nw.contains("cal"))
            || (i > 0 && words[i - 1].contains("cal"));
        if near_cal {
            if let Ok(v) = stripped.parse::<u32>() {
                if (10..=20_000).contains(&v) {
                    return Some(v);
                }
            }
        }
    }
    None
}

fn detect_turn_off(low: &str) -> bool {
    let neg = ["hide ", "turn off", "disable ", "remove ", "stop showing", "don't show", "dont show", "no longer show", "switch off", "off "];
    neg.iter().any(|p| low.contains(p)) && !low.contains("non veg") && !low.contains("turn on") && !low.contains("show ")
}

fn detect_item_type_mention(low: &str) -> Option<String> {
    let map: &[(&[&str], &str)] = &[
        (&["seafood", "sea food", "caviar", "salmon", "oyster", "lobster", "fish"], "Seafood"),
        (&["flower", "flowers", "blossom", "petal", "rose", "botanical"], "Flowers"),
        (&["meat", "poultry", "wagyu", "steak", "beef", "lamb", "duck", "chicken"], "Meat & Poultry"),
        (&["truffle", "mushroom", "fungi", "morel"], "Truffles & Fungi"),
        (&["cheese", "dairy", "butter", "milk", "ghee", "yogurt"], "Dairy & Cheese"),
        (&["spice", "spices", "saffron", "vanilla", "pepper", "herb"], "Spices & Herbs"),
        (&["tea", "matcha", "coffee", "espresso", "oolong"], "Tea & Coffee"),
        (&["chocolate", "cacao", "cocoa"], "Chocolate"),
        (&["honey", "manuka", "jam", "syrup"], "Honey & Jams"),
        (&["olive oil", "vinegar", "balsamic", "oil", "sauce"], "Oils & Sauces"),
        (&["nut", "nuts", "almond", "pistachio", "walnut", "seed", "seeds"], "Nuts & Seeds"),
        (&["berry", "berries", "strawberry", "blueberry"], "Berries"),
        (&["fruit", "fruits", "mango", "apple", "avocado", "citrus"], "Fruits"),
        (&["bakery", "bread", "pasta", "pastry", "cookie"], "Bakery & Pasta"),
        (&["grain", "grains", "rice", "quinoa", "oats", "lentil"], "Grains & Pulses"),
        (&["beverage", "drink", "juice", "kombucha", "water"], "Beverages"),
        (&["vegetable", "vegetables", "veggie", "greens"], "Vegetables"),
    ];
    for (words, ty) in map {
        if words.iter().any(|w| low.contains(w)) {
            return Some((*ty).to_owned());
        }
    }
    None
}

fn detect_design(low: &str) -> Option<DesignId> {
    if low.contains("paint") || low.contains("painting") {
        Some(DesignId::Painting)
    } else if low.contains("cyberpunk") || low.contains("cyber") || low.contains("neon") {
        Some(DesignId::Cyberpunk)
    } else if low.contains("space") || low.contains("cosmic") {
        Some(DesignId::Space)
    } else if low.contains("forest") || low.contains("woods") {
        Some(DesignId::Forest)
    } else if low.contains("ocean") || low.contains("sea theme") || low.contains("aqua") {
        Some(DesignId::Ocean)
    } else if low.contains("desert") || low.contains("sand") {
        Some(DesignId::Desert)
    } else if low.contains("mountain") || low.contains("alpine") {
        Some(DesignId::Mountain)
    } else if low.contains("premium theme") || low.contains("gold theme") || low.contains("luxury theme") {
        Some(DesignId::Premium)
    } else if low.contains("farm") || low.contains("organic theme") {
        Some(DesignId::Farm)
    } else if low.contains("ai theme") {
        Some(DesignId::Ai)
    } else {
        None
    }
}

/// Smart local multi-intent planner that decomposes natural language into typed tool calls.
/// Zero naive echo — extracts budgets, macros, card fields, themes, layouts, filters, and selected context.
pub fn plan_local_agent(prompt: &str, ctx: &AgentAppContext) -> Vec<AgentToolCall> {
    let low = prompt.trim().to_ascii_lowercase();
    let mut calls: Vec<AgentToolCall> = Vec::new();

    // 1. Theme / Mode / Animation / Pill / Header / Scroll / Language settings
    let mut theme = ThemePatch::default();
    let mut has_theme = false;
    if low.contains("dark mode") || low.contains("dark theme") || low.contains("go dark") || low.contains("switch to dark") || low.contains("enable dark") {
        theme.is_dark_theme = Some(true);
        has_theme = true;
    } else if low.contains("light mode") || low.contains("light theme") || low.contains("go light") || low.contains("switch to light") || low.contains("enable light") {
        theme.is_dark_theme = Some(false);
        has_theme = true;
    }
    if let Some(design) = detect_design(&low) {
        theme.selected_design = Some(design);
        has_theme = true;
    }
    if low.contains("aurora") {
        theme.selected_animation = Some(if detect_turn_off(&low) { AnimationStyle::Default } else { AnimationStyle::Aurora });
        has_theme = true;
    } else if low.contains("default anim") || low.contains("no anim") || low.contains("disable anim") {
        theme.selected_animation = Some(AnimationStyle::Default);
        has_theme = true;
    }
    if low.contains("sticky bar") || low.contains("sticky bottom") {
        theme.sticky_product_bar = Some(!detect_turn_off(&low));
        has_theme = true;
    }
    if low.contains("banner") && (low.contains("collapse") || low.contains("clean up header") || low.contains("hide") || low.contains("pin")) {
        theme.collapse_banner_on_scroll = Some(!low.contains("don't collapse") && !low.contains("keep banner"));
        has_theme = true;
    }
    if low.contains("ai pill") || (low.contains("pill") && low.contains("hide")) {
        theme.show_ai_pill = Some(!detect_turn_off(&low));
        has_theme = true;
    }
    if low.contains("scroll speed") || low.contains("faster scroll") || low.contains("slower scroll") {
        if low.contains("turbo") || low.contains("max") {
            theme.scroll_speed = Some(3.5);
            has_theme = true;
        } else if low.contains("fast") || low.contains("faster") {
            theme.scroll_speed = Some(2.5);
            has_theme = true;
        } else if low.contains("slow") || low.contains("normal") {
            theme.scroll_speed = Some(1.0);
            has_theme = true;
        }
    }
    if low.contains("hindi") { theme.language = Some(Language::Hindi); has_theme = true; }
    else if low.contains("tamil") { theme.language = Some(Language::Tamil); has_theme = true; }
    else if low.contains("bangla") && !low.contains("vangla") { theme.language = Some(Language::Bangla); has_theme = true; }
    else if low.contains("vangla") { theme.language = Some(Language::Vangla); has_theme = true; }
    else if low.contains("french") { theme.language = Some(Language::French); has_theme = true; }
    else if low.contains("german") { theme.language = Some(Language::German); has_theme = true; }
    else if low.contains("russian") { theme.language = Some(Language::Russian); has_theme = true; }
    else if low.contains("english") && (low.contains("switch") || low.contains("language")) { theme.language = Some(Language::English); has_theme = true; }

    if has_theme {
        calls.push(AgentToolCall::UpdateThemeSettings(theme));
    }

    // 2. Card Customisation tool (explicit check for "card" OR direct field toggle phrases)
    let mentions_card = low.contains("card") || low.contains("veg or non veg") || low.contains("veg/non-veg") || low.contains("veg non veg") || low.contains("on each item") || low.contains("on products") || low.contains("all the details") || low.contains("all details") || low.contains("every detail");
    if mentions_card {
        let off = detect_turn_off(&low);
        let on = !off;
        let mut cp = CardConfigPatch::default();
        let mut changed = false;

        if low.contains("reset card") || low.contains("default card") {
            cp.preset_reset = true;
            changed = true;
        } else if low.contains("show all on card") || low.contains("turn on everything") || low.contains("all card options") || low.contains("all the details") || low.contains("all details") || low.contains("every detail") {
            cp.preset_all_on = true;
            changed = true;
        } else if low.contains("minimal card") || low.contains("clean card") {
            cp.preset_minimal = true;
            changed = true;
        }
        if low.contains("veg") || low.contains("non-veg") || low.contains("non veg") || low.contains("fssai") || low.contains("dietary") {
            cp.show_veg_non_veg = Some(on);
            changed = true;
        }
        if low.contains("volume") || low.contains("weight") || low.contains("pack size") || low.contains("size") {
            cp.show_volume = Some(on);
            changed = true;
        }
        if low.contains("unit price") || low.contains("per gram") || low.contains("₹/g") {
            cp.show_unit_price = Some(on);
            changed = true;
        } else if low.contains("price") {
            cp.show_price = Some(on);
            changed = true;
        }
        if low.contains("mrp") || low.contains("strike") || low.contains("original price") {
            cp.show_mrp_strike = Some(on);
            changed = true;
        }
        if low.contains("discount") || low.contains("% off") {
            cp.show_discount_badge = Some(on);
            changed = true;
        }
        if low.contains("category") || low.contains("label") {
            cp.show_category_label = Some(on);
            changed = true;
        }
        if low.contains("type") {
            cp.show_item_type = Some(on);
            changed = true;
        }
        if low.contains("origin") || low.contains("country") {
            cp.show_origin = Some(on);
            changed = true;
        }
        if low.contains("rating") || low.contains("star") {
            cp.show_rating = Some(on);
            changed = true;
        }
        if low.contains("fresh") || low.contains("expiry") || low.contains("shelf") {
            cp.show_freshness = Some(on);
            changed = true;
        }
        if low.contains("protein") && !low.contains("order") && !low.contains("under") {
            cp.show_protein = Some(on);
            changed = true;
        }
        if low.contains("calorie") || low.contains("kcal") {
            cp.show_calories = Some(on);
            changed = true;
        }
        if low.contains("certif") || low.contains("organic badge") || low.contains("pdo") {
            cp.show_certification = Some(on);
            changed = true;
        }
        if low.contains("description") || low.contains("desc") {
            cp.show_description = Some(on);
            changed = true;
        }
        if low.contains("wishlist") || low.contains("heart") {
            cp.show_wishlist_btn = Some(on);
            changed = true;
        }
        if low.contains("ribbon") || low.contains("glow") {
            cp.show_ribbon = Some(on);
            changed = true;
        }
        if low.contains("sharp") || low.contains("crisp corner") {
            cp.corner_style = Some(CardCornerStyle::Sharp);
            changed = true;
        } else if low.contains("pill corner") || low.contains("soft corner") {
            cp.corner_style = Some(CardCornerStyle::Soft);
            changed = true;
        }
        if low.contains("compact density") {
            cp.density = Some(CardDensity::Compact);
            changed = true;
        } else if low.contains("spacious") || low.contains("comfortable") {
            cp.density = Some(CardDensity::Comfortable);
            changed = true;
        }
        if changed {
            calls.push(AgentToolCall::UpdateCardConfig(cp));
        } else if low.contains("customiz") || low.contains("customis") || low.contains("card settings") {
            calls.push(AgentToolCall::OpenScreen(AgentScreenTarget::CardCustomisation));
        }
    }

    // 3. Layout / Pro UI Style tool
    let mut lp = LayoutPatch::default();
    let mut has_layout = false;
    if low.contains("pro mode") || low.contains("pro ui") || low.contains("switch to pro") || low.contains("enable pro") {
        lp.ui_style = Some(UiStyle::Pro);
        has_layout = true;
    } else if low.contains("clean mode") || low.contains("clean ui") || low.contains("non pro") {
        lp.ui_style = Some(UiStyle::Clean);
        has_layout = true;
    }
    if low.contains("4 column") || low.contains("4-col") || low.contains("four column") || low.contains("4 col") {
        lp.layout_mode = Some(ProductLayoutMode::Grid4);
        lp.ui_style = Some(UiStyle::Pro);
        has_layout = true;
    } else if low.contains("3 column") || low.contains("3-col") || low.contains("three column") || low.contains("3 col") {
        lp.layout_mode = Some(ProductLayoutMode::Grid3);
        lp.ui_style = Some(UiStyle::Pro);
        has_layout = true;
    } else if low.contains("2 column") || low.contains("2-col") || low.contains("two column") || low.contains("2 col") || (low.contains("grid") && !low.contains("3") && !low.contains("4")) {
        lp.layout_mode = Some(ProductLayoutMode::Grid2);
        lp.ui_style = Some(UiStyle::Pro);
        has_layout = true;
    } else if low.contains("compact horizontal") || low.contains("compact row") || low.contains("horizontal card") || low.contains("compact card") {
        lp.layout_mode = Some(ProductLayoutMode::CompactHorizontal);
        lp.ui_style = Some(UiStyle::Pro);
        has_layout = true;
    } else if low.contains("tree view") || low.contains("tree layout") || low.contains("hierarchy") {
        lp.layout_mode = Some(ProductLayoutMode::TreeView);
        lp.ui_style = Some(UiStyle::Pro);
        has_layout = true;
    } else if low.contains("1 column") || low.contains("single list") || low.contains("single column") || low.contains("one row") || low.contains("1 row") || low.contains("two to one") || low.contains("2 to 1") || low.contains("one column") {
        lp.layout_mode = Some(ProductLayoutMode::SingleList);
        lp.ui_style = Some(UiStyle::Clean);
        has_layout = true;
    }
    if low.contains("category strip") || low.contains("more selector") || low.contains("extra filter") {
        if low.contains("hide") || low.contains("turn off") {
            lp.strip_enabled = Some(false);
        } else {
            lp.strip_enabled = Some(true);
            lp.extra_strip_selectors = Some(true);
            lp.ui_style = Some(UiStyle::Pro);
        }
        has_layout = true;
    }
    if has_layout {
        calls.push(AgentToolCall::UpdateLayout(lp));
    }

    // 4. Budget + Protein Nutrition Bundle optimizer (e.g. "food under 70,000 with >300gm protein")
    let budget_opt = extract_budget_inr(&low);
    let protein_opt = extract_protein_g(&low);
    let max_cal_opt = extract_max_calories(&low);
    let wants_order = low.contains("order") || low.contains("add") || low.contains("cart") || low.contains("combo") || low.contains("bundle") || low.contains("combination") || low.contains("meal") || low.contains("plan") || low.contains("buy") || low.contains("find") || low.contains("suggest");
    let card_only_protein = mentions_card && (protein_opt.is_none() && budget_opt.is_none());

    if !card_only_protein && (protein_opt.is_some() || (budget_opt.is_some() && wants_order && !low.contains("remove") && !low.contains("clear"))) {
        let veg_only = if low.contains("non-veg") || low.contains("non veg") || low.contains("nonveg") {
            Some(false)
        } else if low.contains("vegetarian") || (low.contains("veg") && !low.contains("veg or non")) {
            Some(true)
        } else {
            None
        };
        let item_type = detect_item_type_mention(&low);
        let auto_add = low.contains("order") || low.contains("add") || low.contains("cart") || low.contains("buy") || (budget_opt.is_some() && protein_opt.is_some());
        calls.push(AgentToolCall::BuildNutritionBundle {
            max_budget_inr: budget_opt.unwrap_or(75_000),
            min_protein_g: protein_opt.unwrap_or(0.0),
            max_calories: max_cal_opt,
            veg_only,
            item_type,
            keyword: None,
            auto_add_to_cart: auto_add,
        });
    }

    // 5. Selected products context actions
    if low.contains("compare") {
        calls.push(AgentToolCall::CompareSelected);
    } else if low.contains("add selected") || (low.contains("selected") && (low.contains("cart") || low.contains("buy"))) {
        calls.push(AgentToolCall::AddSelectedToCart);
    } else if low.contains("clear select") || low.contains("deselect") || low.contains("unselect") {
        calls.push(AgentToolCall::ClearSelected);
    } else if !ctx.selected_ids.is_empty() && (low.contains("selected") || low.contains("this product") || low.contains("this item") || low.contains("these") || low.contains("tell me about") || low.contains("protein in") || low.contains("calories in")) {
        calls.push(AgentToolCall::DescribeSelected);
    }

    // 6. Cart operations
    if low.contains("clear cart") || low.contains("empty cart") || low.contains("empty my cart") {
        calls.push(AgentToolCall::ClearCart);
    } else if let Some(pos) = low.find("remove ") {
        let q = low[pos + 7..].replace("from cart", "").replace("from my cart", "").trim().to_owned();
        if !q.is_empty() && !mentions_card {
            calls.push(AgentToolCall::RemoveFromCart { query: q });
        }
    } else if (low.contains("what") || low.contains("show") || low.contains("check") || low.contains("view")) && low.contains("cart") && !wants_order_add(&low) {
        calls.push(AgentToolCall::GetCartSummary);
    }

    // 7. Sort / Filter strip tool (when user isn't purely configuring cards/theme/bundle)
    if (low.contains("sort by") || low.contains("filter") || low.contains("only show") || low.contains("reset filter") || low.contains("clear filter")) && !mentions_card {
        let mut fp = FilterPatch::default();
        if low.contains("reset filter") || low.contains("clear filter") {
            fp.reset_all = true;
        }
        if low.contains("sort by price") && (low.contains("high") || low.contains("desc")) {
            fp.sort = Some(CatalogSort::PriceHighLow);
        } else if low.contains("sort by price") || low.contains("cheapest") {
            fp.sort = Some(CatalogSort::PriceLowHigh);
        } else if low.contains("sort by protein") || low.contains("most protein") {
            fp.sort = Some(CatalogSort::ProteinHighLow);
        } else if low.contains("sort by calorie") || low.contains("lowest cal") {
            fp.sort = Some(CatalogSort::CaloriesLowHigh);
        } else if low.contains("sort by discount") {
            fp.sort = Some(CatalogSort::DiscountHighLow);
        } else if low.contains("sort by rating") || low.contains("top rated") {
            fp.sort = Some(CatalogSort::RatingHighLow);
        }
        if let Some(ty) = detect_item_type_mention(&low) {
            fp.item_type = Some(Some(ty));
        }
        if low.contains("non-veg") || low.contains("non veg") {
            fp.dietary = Some(DietaryFilter::NonVeg);
        } else if low.contains("veg only") || low.contains("vegetarian") {
            fp.dietary = Some(DietaryFilter::Veg);
        }
        if low.contains("high protein") { fp.high_protein_only = Some(true); }
        if low.contains("low cal") { fp.low_calorie_only = Some(true); }
        if low.contains("certified") || low.contains("organic") { fp.certified_only = Some(true); }
        calls.push(AgentToolCall::SetCatalogFilters(fp));
    }

    // 8. Navigation shortcuts
    if low.contains("open cart") || low.contains("go to cart") {
        calls.push(AgentToolCall::OpenScreen(AgentScreenTarget::Cart));
    } else if low.contains("open checkout") || low.contains("checkout now") {
        calls.push(AgentToolCall::OpenScreen(AgentScreenTarget::Checkout));
    } else if low.contains("open profile") || low.contains("go to profile") {
        calls.push(AgentToolCall::OpenScreen(AgentScreenTarget::Profile));
    } else if low.contains("open theme") || low.contains("theme settings") {
        calls.push(AgentToolCall::OpenScreen(AgentScreenTarget::Themes));
    } else if low.contains("open pro custom") || low.contains("pro settings") {
        calls.push(AgentToolCall::OpenScreen(AgentScreenTarget::ProCustomisations));
    } else if low.contains("open qwik") || low.contains("wallet") {
        calls.push(AgentToolCall::OpenScreen(AgentScreenTarget::Qwik));
    }

    // 9. App state / fallback catalog search
    if calls.is_empty() {
        if low.contains("status") || low.contains("settings") || low.contains("state") || low.contains("what can you do") || low.contains("help") {
            calls.push(AgentToolCall::GetAppState);
        } else {
            let item_type = detect_item_type_mention(&low);
            let veg_only = if low.contains("non-veg") || low.contains("non veg") {
                Some(false)
            } else if low.contains("veg") {
                Some(true)
            } else {
                None
            };
            let cleaned_kw = low
                .replace("show me", "")
                .replace("find me", "")
                .replace("search for", "")
                .replace("find ", "")
                .replace("show ", "")
                .replace("products", "")
                .replace("items", "")
                .trim()
                .to_owned();
            let kw_opt = if item_type.is_some() && cleaned_kw.split_whitespace().count() <= 2 {
                None
            } else if cleaned_kw.len() >= 2 {
                Some(cleaned_kw)
            } else {
                None
            };
            calls.push(AgentToolCall::SearchCatalog {
                keyword: kw_opt,
                item_type,
                veg_only,
                max_price: budget_opt,
                min_protein_pack: protein_opt,
                max_calories_pack: max_cal_opt,
                limit: 5,
            });
        }
    }

    calls
}

fn wants_order_add(low: &str) -> bool {
    low.contains("add ") || low.contains("order ")
}

/// Default launcher honoring configured provider (Koa Decisions by default).
pub fn spawn_llm_agent(cfg: AgentConfig, prompt: String, ctx: AgentAppContext) -> PendingAgentReply {
    spawn_llm_agent_with_mode(cfg, prompt, ctx, false)
}

/// Runs either the default provider (Koa Decisions -> optional auto-escalation to Mistral 5 Nano)
/// or forces OpenRouter latest Mistral Nano when `force_think_harder` is true.
pub fn spawn_llm_agent_with_mode(
    cfg: AgentConfig,
    prompt: String,
    ctx: AgentAppContext,
    force_think_harder: bool,
) -> PendingAgentReply {
    let (tx, rx) = mpsc::channel();
    let label = if force_think_harder {
        "Thinking harder (Mistral 5 Nano)..."
    } else {
        match cfg.provider {
            AgentProvider::KoaDecisions => "Deciding (Koa)...",
            AgentProvider::OpenRouter => "Thinking (Mistral 5 Nano)...",
            AgentProvider::Gemini => "Thinking (Gemini)...",
            AgentProvider::OpenAiCompat => "Thinking...",
            AgentProvider::LocalFast => "Working...",
        }
    };
    thread::spawn(move || {
        if force_think_harder {
            if !cfg.has_openrouter_key() {
                let _ = tx.send(AgentLlmOutcome::FallbackLocal {
                    reason: "OpenRouter key is not configured in this build".to_owned(),
                });
                return;
            }
            match call_openai_agent_loop_with(
                DEFAULT_OPENROUTER_BASE_URL,
                cfg.effective_openrouter_key(),
                cfg.effective_openrouter_model(),
                &prompt,
                &ctx,
            ) {
                Ok((reply_text, tool_calls)) => {
                    let short_m = cfg.effective_openrouter_model().rsplit('/').next().unwrap_or(DEFAULT_OPENROUTER_MODEL);
                    let _ = tx.send(AgentLlmOutcome::Done {
                        reply_text,
                        tool_calls,
                        engine_label: format!("Mistral 5 Nano • {short_m}"),
                        can_think_harder: false,
                    });
                }
                Err(reason) => {
                    let _ = tx.send(AgentLlmOutcome::FallbackLocal { reason });
                }
            }
            return;
        }

        if !cfg.is_live_llm() {
            let _ = tx.send(AgentLlmOutcome::FallbackLocal {
                reason: "AI keys are not configured in this build".to_owned(),
            });
            return;
        }

        if cfg.has_koa_key() {
            match call_koa_decisions_agent(&cfg, &prompt, &ctx) {
                Ok(outcome) => {
                    let _ = tx.send(outcome);
                }
                Err(koa_err) => {
                    if cfg.has_openrouter_key() {
                        match call_openai_agent_loop_with(
                            DEFAULT_OPENROUTER_BASE_URL,
                            cfg.effective_openrouter_key(),
                            cfg.effective_openrouter_model(),
                            &prompt,
                            &ctx,
                        ) {
                            Ok((reply_text, tool_calls)) => {
                                let _ = tx.send(AgentLlmOutcome::Done {
                                    reply_text,
                                    tool_calls,
                                    engine_label: "Mistral 5 Nano (Koa fallback)".to_owned(),
                                    can_think_harder: false,
                                });
                            }
                            Err(or_err) => {
                                let _ = tx.send(AgentLlmOutcome::FallbackLocal {
                                    reason: format!("{koa_err}; Mistral: {or_err}"),
                                });
                            }
                        }
                    } else {
                        let _ = tx.send(AgentLlmOutcome::FallbackLocal { reason: koa_err });
                    }
                }
            }
        } else {
            match call_openai_agent_loop_with(
                DEFAULT_OPENROUTER_BASE_URL,
                cfg.effective_openrouter_key(),
                cfg.effective_openrouter_model(),
                &prompt,
                &ctx,
            ) {
                Ok((reply_text, tool_calls)) => {
                    let _ = tx.send(AgentLlmOutcome::Done {
                        reply_text,
                        tool_calls,
                        engine_label: "Mistral 5 Nano".to_owned(),
                        can_think_harder: false,
                    });
                }
                Err(reason) => {
                    let _ = tx.send(AgentLlmOutcome::FallbackLocal { reason });
                }
            }
        }
    });
    PendingAgentReply { rx, started_label: label }
}

/// Runs Salesforce Koa Decisions API against a search bar query (with instant local fallback)
/// to translate natural language searches like "veg seafood under 2000 high protein" into typed filters.
pub fn spawn_smart_search(cfg: AgentConfig, query: String) -> PendingSmartSearch {
    let (tx, rx) = mpsc::channel();
    let q_clone = query.clone();
    thread::spawn(move || {
        let local = parse_local_smart_search(&q_clone);
        if !cfg.has_koa_key() {
            let _ = tx.send(local);
            return;
        }
        let questions = json!([
            {
                "type": "choice",
                "name": "item_type",
                "instructions": "Which product category best matches the search query?",
                "choices": [
                    { "value": "none", "description": "No specific category or general search" },
                    { "value": "Seafood" },
                    { "value": "Flowers" },
                    { "value": "Meat & Poultry" },
                    { "value": "Dairy & Cheese" },
                    { "value": "Fruits" },
                    { "value": "Berries" },
                    { "value": "Vegetables" },
                    { "value": "Spices & Herbs" },
                    { "value": "Tea & Coffee" },
                    { "value": "Chocolate" },
                    { "value": "Honey & Jams" },
                    { "value": "Oils & Sauces" },
                    { "value": "Nuts & Seeds" },
                    { "value": "Bakery & Pasta" },
                    { "value": "Grains & Pulses" },
                    { "value": "Beverages" },
                    { "value": "Truffles & Fungi" },
                    { "value": "Gourmet Pantry" }
                ]
            },
            {
                "type": "choice",
                "name": "dietary",
                "instructions": "What dietary preference does the search query specify?",
                "choices": [
                    { "value": "all" },
                    { "value": "veg" },
                    { "value": "non_veg" }
                ]
            },
            {
                "type": "choice",
                "name": "price_range",
                "instructions": "What price range in INR matches the query?",
                "choices": [
                    { "value": "all" },
                    { "value": "under_500" },
                    { "value": "500_2000" },
                    { "value": "2000_10000" },
                    { "value": "over_10000" }
                ]
            },
            {
                "type": "choice",
                "name": "sort",
                "instructions": "How should matching products be sorted?",
                "choices": [
                    { "value": "relevance" },
                    { "value": "price_asc" },
                    { "value": "price_desc" },
                    { "value": "protein_desc" },
                    { "value": "calories_asc" },
                    { "value": "discount_desc" },
                    { "value": "rating_desc" }
                ]
            },
            {
                "type": "predicate",
                "name": "high_protein",
                "instructions": "Is the shopper asking for high-protein items?"
            },
            {
                "type": "predicate",
                "name": "low_calorie",
                "instructions": "Is the shopper asking for low-calorie or light items?"
            },
            {
                "type": "predicate",
                "name": "top_rated",
                "instructions": "Is the shopper asking for best or top-rated items?"
            },
            {
                "type": "predicate",
                "name": "discounted",
                "instructions": "Is the shopper asking for deals, offers, or discounts?"
            }
        ]);
        match call_koa_decisions_api(&cfg, &q_clone, &questions) {
            Ok(val) => {
                let mut patch = local.patch.clone();
                let mut parts: Vec<String> = Vec::new();
                if let Some((choice, conf)) = decision_choice(&val, "item_type") {
                    if choice != "none" && conf >= 0.45 {
                        patch.item_type = Some(Some(choice.clone()));
                        parts.push(choice);
                    }
                }
                if let Some((diet, conf)) = decision_choice(&val, "dietary") {
                    if conf >= 0.55 {
                        match diet.as_str() {
                            "veg" => {
                                patch.dietary = Some(DietaryFilter::Veg);
                                parts.push("Veg".to_owned());
                            }
                            "non_veg" => {
                                patch.dietary = Some(DietaryFilter::NonVeg);
                                parts.push("Non-Veg".to_owned());
                            }
                            _ => {}
                        }
                    }
                }
                if let Some((pr, conf)) = decision_choice(&val, "price_range") {
                    if conf >= 0.50 {
                        let mapped = match pr.as_str() {
                            "under_500" => Some(PriceRangeFilter::Under500),
                            "500_2000" => Some(PriceRangeFilter::Range500To2k),
                            "2000_10000" => Some(PriceRangeFilter::Range2kTo10k),
                            "over_10000" => Some(PriceRangeFilter::Over10k),
                            _ => None,
                        };
                        if let Some(m) = mapped {
                            patch.price_range = Some(m);
                            parts.push(m.label().to_owned());
                        }
                    }
                }
                if let Some((srt, conf)) = decision_choice(&val, "sort") {
                    if conf >= 0.50 {
                        let mapped = match srt.as_str() {
                            "price_asc" => Some(CatalogSort::PriceLowHigh),
                            "price_desc" => Some(CatalogSort::PriceHighLow),
                            "protein_desc" => Some(CatalogSort::ProteinHighLow),
                            "calories_asc" => Some(CatalogSort::CaloriesLowHigh),
                            "discount_desc" => Some(CatalogSort::DiscountHighLow),
                            "rating_desc" => Some(CatalogSort::RatingHighLow),
                            _ => None,
                        };
                        if let Some(m) = mapped {
                            patch.sort = Some(m);
                            parts.push(m.label().to_owned());
                        }
                    }
                }
                if decision_predicate(&val, "high_protein").unwrap_or(0.0) >= 0.60 {
                    patch.high_protein_only = Some(true);
                    parts.push("High Protein".to_owned());
                }
                if decision_predicate(&val, "low_calorie").unwrap_or(0.0) >= 0.60 {
                    patch.low_calorie_only = Some(true);
                    parts.push("Low Cal".to_owned());
                }
                if decision_predicate(&val, "top_rated").unwrap_or(0.0) >= 0.60 {
                    patch.top_rated_only = Some(true);
                    parts.push("4.6+".to_owned());
                }
                if decision_predicate(&val, "discounted").unwrap_or(0.0) >= 0.60 {
                    patch.discount_20_only = Some(true);
                    parts.push("Deals".to_owned());
                }
                // Clear raw search text when structured Koa filters cover the query cleanly
                if !parts.is_empty() && q_clone.split_whitespace().count() >= 2 {
                    patch.search_query = Some(String::new());
                }
                let summary = if parts.is_empty() {
                    format!("Koa Search: {q_clone}")
                } else {
                    format!("Koa: {}", parts.join(" • "))
                };
                let _ = tx.send(SmartSearchOutcome {
                    patch,
                    summary,
                    used_koa: true,
                });
            }
            Err(_) => {
                let _ = tx.send(local);
            }
        }
    });
    PendingSmartSearch { rx, query }
}

/// Deterministic offline Smart Search fallback matching the exact FilterPatch output of Koa Decisions.
pub fn parse_local_smart_search(query: &str) -> SmartSearchOutcome {
    let low = query.trim().to_ascii_lowercase();
    let mut patch = FilterPatch::default();
    let mut parts: Vec<String> = Vec::new();

    if let Some(t) = detect_item_type_mention(&low) {
        patch.item_type = Some(Some(t.clone()));
        parts.push(t);
    }
    if low.contains("non-veg") || low.contains("non veg") || low.contains("nonveg") {
        patch.dietary = Some(DietaryFilter::NonVeg);
        parts.push("Non-Veg".to_owned());
    } else if low.contains("veg") || low.contains("vegetarian") || low.contains("plant") {
        patch.dietary = Some(DietaryFilter::Veg);
        parts.push("Veg".to_owned());
    }
    if let Some(budget) = extract_budget_inr(&low) {
        let range = if budget <= 500 {
            PriceRangeFilter::Under500
        } else if budget <= 2_000 {
            PriceRangeFilter::Range500To2k
        } else if budget <= 10_000 {
            PriceRangeFilter::Range2kTo10k
        } else {
            PriceRangeFilter::Over10k
        };
        patch.price_range = Some(range);
        parts.push(range.label().to_owned());
    }
    if low.contains("protein") {
        patch.high_protein_only = Some(true);
        patch.sort = Some(CatalogSort::ProteinHighLow);
        parts.push("High Protein".to_owned());
    }
    if low.contains("low cal") || low.contains("diet") || low.contains("light") {
        patch.low_calorie_only = Some(true);
        parts.push("Low Cal".to_owned());
    }
    if low.contains("cheap") || low.contains("budget") || low.contains("lowest price") {
        patch.sort = Some(CatalogSort::PriceLowHigh);
        parts.push("Price: Low".to_owned());
    } else if low.contains("expensive") || low.contains("luxury") || low.contains("highest price") {
        patch.sort = Some(CatalogSort::PriceHighLow);
        parts.push("Price: High".to_owned());
    } else if low.contains("best") || low.contains("top rated") || low.contains("rated") {
        patch.top_rated_only = Some(true);
        patch.sort = Some(CatalogSort::RatingHighLow);
        parts.push("4.6+".to_owned());
    }
    if low.contains("deal") || low.contains("discount") || low.contains("offer") || low.contains("sale") {
        patch.discount_20_only = Some(true);
        parts.push("Deals".to_owned());
    }
    if parts.is_empty() {
        patch.search_query = Some(query.trim().to_owned());
    } else if query.split_whitespace().count() >= 2 {
        patch.search_query = Some(String::new());
    }
    let summary = if parts.is_empty() {
        format!("Search: {}", query.trim())
    } else {
        format!("Smart Search: {}", parts.join(" • "))
    };
    SmartSearchOutcome {
        patch,
        summary,
        used_koa: false,
    }
}

fn call_koa_decisions_api(cfg: &AgentConfig, input_text: &str, questions: &Value) -> Result<Value, String> {
    let base = cfg.effective_koa_base_url().trim_end_matches('/');
    if !base.starts_with("https://") {
        return Err("Koa endpoint must start with https://".to_owned());
    }
    let url = if base.ends_with("/decisions") || base.ends_with("/systemone") {
        base.to_owned()
    } else {
        format!("{base}/decisions")
    };
    let clamped_input: String = input_text.chars().take(60_000).collect();
    let body = json!({
        "model": cfg.effective_koa_model(),
        "input": clamped_input,
        "questions": questions,
    });
    let payload = serde_json::to_string(&body).map_err(|e| e.to_string())?;
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(18)))
        .build()
        .new_agent();
    let mut resp = agent
        .post(&url)
        .header("Authorization", &format!("Bearer {}", cfg.effective_koa_key()))
        .header("Content-Type", "application/json")
        .send(payload.as_bytes())
        .map_err(|e| format!("Koa unreachable: {e}"))?;
    let status = resp.status().as_u16();
    let text = resp.body_mut().read_to_string().map_err(|e| e.to_string())?;
    if !(200..300).contains(&status) {
        return Err(format!("Koa HTTP {status}"));
    }
    serde_json::from_str::<Value>(&text).map_err(|e| e.to_string())
}

/// Reads a `choice` answer from either `/v1/decisions` (`answers: [...]`) or `/v1/systemone` (`answers: {...}`).
fn decision_choice(root: &Value, name: &str) -> Option<(String, f32)> {
    let ans = root.get("answers")?;
    let entry = if let Some(arr) = ans.as_array() {
        arr.iter().find(|x| x.get("name").and_then(Value::as_str) == Some(name))?
    } else {
        ans.get(name)?
    };
    let choice = entry
        .get("choice")
        .and_then(|v| v.as_str().map(str::to_owned).or_else(|| v.as_bool().map(|b| b.to_string())))?;
    let conf = entry.get("confidence").and_then(Value::as_f64).unwrap_or(0.85) as f32;
    Some((choice, conf))
}

/// Reads a `predicate` / `noul` probability from either `/v1/decisions` or `/v1/systemone`.
fn decision_predicate(root: &Value, name: &str) -> Option<f32> {
    let ans = root.get("answers")?;
    let entry = if let Some(arr) = ans.as_array() {
        arr.iter().find(|x| x.get("name").and_then(Value::as_str) == Some(name))?
    } else {
        ans.get(name)?
    };
    entry
        .get("probability")
        .or_else(|| entry.get("noul"))
        .and_then(Value::as_f64)
        .map(|p| p as f32)
}

/// Runs Salesforce Koa Decisions API for 95% of tasks in a single low-latency batch call,
/// escalating to OpenRouter Mistral 5 Nano only when Koa flags complexity/uncertainty.
fn call_koa_decisions_agent(
    cfg: &AgentConfig,
    prompt: &str,
    ctx: &AgentAppContext,
) -> Result<AgentLlmOutcome, String> {
    let state_text = format!(
        "User message: {prompt}\nApp state: theme={}, mode={}, layout={}, cart_items={}, cart_subtotal_inr={}, selected=[{}], card_veg_non_veg={}, card_volume={}",
        ctx.design_name,
        if ctx.is_dark { "dark" } else { "light" },
        ctx.layout_name,
        ctx.cart_items_count,
        ctx.cart_subtotal_inr,
        ctx.selected_summary,
        ctx.card_veg_non_veg,
        ctx.card_volume
    );
    let questions = json!([
        {
            "type": "choice",
            "name": "intent",
            "instructions": "Choose the single best action for this grocery store & app-control request.",
            "choices": [
                { "value": "build_nutrition_bundle", "description": "Order or recommend a food combo meeting budget/protein/calories" },
                { "value": "add_selected_to_cart", "description": "Add currently selected products to cart" },
                { "value": "clear_cart", "description": "Empty the cart" },
                { "value": "get_cart_summary", "description": "Check what is in the cart" },
                { "value": "compare_selected", "description": "Compare selected products" },
                { "value": "describe_selected", "description": "Explain details of selected products" },
                { "value": "update_card_config", "description": "Show/hide fields like veg/non-veg, price, volume, rating, calories, protein on product cards" },
                { "value": "update_theme_settings", "description": "Switch dark/light mode, design theme, animations, sticky bar, or AI pill" },
                { "value": "update_layout", "description": "Switch 1/2/3/4-column grid, compact row, or tree view" },
                { "value": "set_catalog_filters", "description": "Filter or sort the product catalog" },
                { "value": "search_catalog", "description": "Find specific products by query or attributes" },
                { "value": "open_screen", "description": "Open cart, checkout, profile, themes, card customisation, pro customisations, wallet, or Quake+" },
                { "value": "general_qa", "description": "Open-ended question, recipe advice, meal plan explanation, or multi-step reasoning" }
            ]
        },
        {
            "type": "predicate",
            "name": "needs_llm_escalation",
            "instructions": "Does this request require creative reasoning, detailed explanations, recipes, or complex multi-step planning beyond a single store/cart/settings command?"
        },
        {
            "type": "predicate",
            "name": "veg_only",
            "instructions": "Is the user asking specifically for vegetarian products?"
        },
        {
            "type": "choice",
            "name": "target_theme",
            "instructions": "Which visual design theme did the user request?",
            "choices": [
                { "value": "none" }, { "value": "farm" }, { "value": "space" },
                { "value": "cyberpunk" }, { "value": "forest" }, { "value": "painting" },
                { "value": "premium" }, { "value": "ocean" }, { "value": "desert" },
                { "value": "mountain" }, { "value": "ai" }
            ]
        },
        {
            "type": "choice",
            "name": "target_mode",
            "instructions": "Did the user request dark mode or light mode?",
            "choices": [
                { "value": "unchanged" }, { "value": "dark" }, { "value": "light" }
            ]
        },
        {
            "type": "choice",
            "name": "target_layout",
            "instructions": "Which product list layout did the user request?",
            "choices": [
                { "value": "unchanged" }, { "value": "single_list" }, { "value": "grid_2" },
                { "value": "grid_3" }, { "value": "grid_4" }, { "value": "compact_horizontal" },
                { "value": "tree_view" }
            ]
        },
        {
            "type": "choice",
            "name": "target_item_type",
            "instructions": "Which food category is mentioned if any?",
            "choices": [
                { "value": "none" }, { "value": "Seafood" }, { "value": "Flowers" },
                { "value": "Meat & Poultry" }, { "value": "Dairy & Cheese" }, { "value": "Fruits" },
                { "value": "Berries" }, { "value": "Vegetables" }, { "value": "Spices & Herbs" },
                { "value": "Tea & Coffee" }, { "value": "Chocolate" }, { "value": "Honey & Jams" },
                { "value": "Oils & Sauces" }, { "value": "Nuts & Seeds" }, { "value": "Bakery & Pasta" },
                { "value": "Grains & Pulses" }, { "value": "Beverages" }, { "value": "Truffles & Fungi" },
                { "value": "Gourmet Pantry" }
            ]
        },
        {
            "type": "choice",
            "name": "sort_by",
            "instructions": "If sorting is requested, which order?",
            "choices": [
                { "value": "none" }, { "value": "price_asc" }, { "value": "price_desc" },
                { "value": "protein_desc" }, { "value": "calories_asc" }, { "value": "discount_desc" },
                { "value": "rating_desc" }
            ]
        },
        {
            "type": "choice",
            "name": "card_action",
            "instructions": "If card customisation is requested, which option?",
            "choices": [
                { "value": "none" }, { "value": "veg_on" }, { "value": "veg_off" },
                { "value": "volume_on" }, { "value": "volume_off" }, { "value": "price_on" },
                { "value": "rating_on" }, { "value": "protein_on" }, { "value": "calories_on" },
                { "value": "unit_price_on" }, { "value": "all_on" }, { "value": "minimal" }
            ]
        }
    ]);

    let val = call_koa_decisions_api(cfg, &state_text, &questions)?;
    let (intent, intent_conf) = decision_choice(&val, "intent").unwrap_or(("search_catalog".to_owned(), 0.5));
    let escalate_prob = decision_predicate(&val, "needs_llm_escalation").unwrap_or(0.0);

    if (escalate_prob >= 0.58 || intent_conf < 0.52 || intent == "general_qa") && cfg.has_openrouter_key() {
        let (reply_text, tool_calls) = call_openai_agent_loop_with(
            DEFAULT_OPENROUTER_BASE_URL,
            cfg.effective_openrouter_key(),
            cfg.effective_openrouter_model(),
            prompt,
            ctx,
        )?;
        let short_m = cfg.effective_openrouter_model().rsplit('/').next().unwrap_or(DEFAULT_OPENROUTER_MODEL);
        return Ok(AgentLlmOutcome::Done {
            reply_text,
            tool_calls,
            engine_label: format!("Koa -> {short_m}"),
            can_think_harder: false,
        });
    }

    let low = prompt.to_ascii_lowercase();
    let veg_only = if decision_predicate(&val, "veg_only").unwrap_or(0.0) >= 0.65 {
        Some(true)
    } else if low.contains("non-veg") || low.contains("non veg") {
        Some(false)
    } else {
        None
    };
    let item_type = decision_choice(&val, "target_item_type").and_then(|(t, c)| {
        if t != "none" && c >= 0.45 { Some(t) } else { None }
    });
    let mut calls: Vec<AgentToolCall> = Vec::new();

    // Combine Koa's typed theme/mode/layout/card decisions (allows compound requests like "dark mode and paint theme"!)
    if let Some((m, c)) = decision_choice(&val, "target_mode") {
        if c >= 0.55 && (m == "dark" || m == "light") {
            calls.push(AgentToolCall::UpdateThemeSettings(ThemePatch {
                is_dark_theme: Some(m == "dark"),
                ..Default::default()
            }));
        }
    }
    if let Some((th, c)) = decision_choice(&val, "target_theme") {
        if c >= 0.55 && th != "none" {
            let design = match th.as_str() {
                "farm" => Some(DesignId::Farm),
                "space" => Some(DesignId::Space),
                "cyberpunk" => Some(DesignId::Cyberpunk),
                "forest" => Some(DesignId::Forest),
                "painting" => Some(DesignId::Painting),
                "premium" => Some(DesignId::Premium),
                "ocean" => Some(DesignId::Ocean),
                "desert" => Some(DesignId::Desert),
                "mountain" => Some(DesignId::Mountain),
                "ai" => Some(DesignId::Ai),
                _ => None,
            };
            if design.is_some() {
                calls.push(AgentToolCall::UpdateThemeSettings(ThemePatch {
                    selected_design: design,
                    ..Default::default()
                }));
            }
        }
    }
    if let Some((lay, c)) = decision_choice(&val, "target_layout") {
        if c >= 0.55 && lay != "unchanged" {
            let mode = match lay.as_str() {
                "single_list" => Some(ProductLayoutMode::SingleList),
                "grid_2" => Some(ProductLayoutMode::Grid2),
                "grid_3" => Some(ProductLayoutMode::Grid3),
                "grid_4" => Some(ProductLayoutMode::Grid4),
                "compact_horizontal" => Some(ProductLayoutMode::CompactHorizontal),
                "tree_view" => Some(ProductLayoutMode::TreeView),
                _ => None,
            };
            if let Some(m) = mode {
                calls.push(AgentToolCall::UpdateLayout(LayoutPatch {
                    ui_style: Some(if m == ProductLayoutMode::SingleList { UiStyle::Clean } else { UiStyle::Pro }),
                    layout_mode: Some(m),
                    ..Default::default()
                }));
            }
        }
    }
    if let Some((ca, c)) = decision_choice(&val, "card_action") {
        if c >= 0.55 && ca != "none" {
            let mut p = CardConfigPatch::default();
            match ca.as_str() {
                "veg_on" => p.show_veg_non_veg = Some(true),
                "veg_off" => p.show_veg_non_veg = Some(false),
                "volume_on" => p.show_volume = Some(true),
                "volume_off" => p.show_volume = Some(false),
                "price_on" => p.show_price = Some(true),
                "rating_on" => p.show_rating = Some(true),
                "protein_on" => p.show_protein = Some(true),
                "calories_on" => p.show_calories = Some(true),
                "unit_price_on" => p.show_unit_price = Some(true),
                "all_on" => p.preset_all_on = true,
                "minimal" => p.preset_minimal = true,
                _ => {}
            }
            calls.push(AgentToolCall::UpdateCardConfig(p));
        }
    }

    match intent.as_str() {
        "build_nutrition_bundle" => {
            calls.push(AgentToolCall::BuildNutritionBundle {
                max_budget_inr: extract_budget_inr(&low).unwrap_or(5_000),
                min_protein_g: extract_protein_g(&low).unwrap_or(0.0),
                max_calories: extract_max_calories(&low),
                veg_only,
                item_type,
                keyword: None,
                auto_add_to_cart: wants_order_add(&low) || low.contains("bundle"),
            });
        }
        "add_selected_to_cart" => calls.push(AgentToolCall::AddSelectedToCart),
        "clear_cart" => calls.push(AgentToolCall::ClearCart),
        "get_cart_summary" => calls.push(AgentToolCall::GetCartSummary),
        "compare_selected" => calls.push(AgentToolCall::CompareSelected),
        "describe_selected" => calls.push(AgentToolCall::DescribeSelected),
        "set_catalog_filters" => {
            let mut fp = FilterPatch::default();
            fp.item_type = item_type.map(Some);
            fp.dietary = veg_only.map(|v| if v { DietaryFilter::Veg } else { DietaryFilter::NonVeg });
            if let Some((srt, c)) = decision_choice(&val, "sort_by") {
                if c >= 0.50 {
                    fp.sort = match srt.as_str() {
                        "price_asc" => Some(CatalogSort::PriceLowHigh),
                        "price_desc" => Some(CatalogSort::PriceHighLow),
                        "protein_desc" => Some(CatalogSort::ProteinHighLow),
                        "calories_asc" => Some(CatalogSort::CaloriesLowHigh),
                        "discount_desc" => Some(CatalogSort::DiscountHighLow),
                        "rating_desc" => Some(CatalogSort::RatingHighLow),
                        _ => None,
                    };
                }
            }
            calls.push(AgentToolCall::SetCatalogFilters(fp));
        }
        "open_screen" => {
            calls.extend(plan_local_agent(prompt, ctx));
        }
        "search_catalog" if calls.is_empty() => {
            calls.push(AgentToolCall::SearchCatalog {
                keyword: if item_type.is_some() { None } else { Some(prompt.to_owned()) },
                item_type,
                veg_only,
                max_price: extract_budget_inr(&low),
                min_protein_pack: extract_protein_g(&low),
                max_calories_pack: extract_max_calories(&low),
                limit: 5,
            });
        }
        _ if calls.is_empty() => {
            calls.extend(plan_local_agent(prompt, ctx));
        }
        _ => {}
    }

    Ok(AgentLlmOutcome::Done {
        reply_text: String::new(),
        tool_calls: calls,
        engine_label: format!("Koa Decisions • {:.0}%", (intent_conf * 100.0).clamp(0.0, 100.0)),
        can_think_harder: true,
    })
}

fn normalize_schema_case(v: &Value, upper: bool) -> Value {
    match v {
        Value::Object(map) => {
            let mut out = serde_json::Map::new();
            for (k, val) in map {
                if k == "type" {
                    if let Value::String(s) = val {
                        out.insert(k.clone(), Value::String(if upper { s.to_ascii_uppercase() } else { s.to_ascii_lowercase() }));
                        continue;
                    }
                }
                out.insert(k.clone(), normalize_schema_case(val, upper));
            }
            Value::Object(out)
        }
        Value::Array(arr) => Value::Array(arr.iter().map(|x| normalize_schema_case(x, upper)).collect()),
        other => other.clone(),
    }
}

fn tool_declarations_json(uppercase_types: bool) -> Value {
    let base = json!([
        {
            "name": "search_catalog",
            "description": "Search the cached 3,000-product DB by keyword, item_type (Seafood, Flowers, Meat & Poultry, Dairy & Cheese, Fruits, Berries, Vegetables, Spices & Herbs, Tea & Coffee, Chocolate, Honey & Jams, Oils & Sauces, Nuts & Seeds, Bakery & Pasta, Grains & Pulses, Beverages, Truffles & Fungi, Gourmet Pantry), veg_only, max_price (INR), min_protein_pack (g), max_calories_pack.",
            "parameters": {
                "type": "object",
                "properties": {
                    "keyword": { "type": "string" },
                    "item_type": { "type": "string" },
                    "veg_only": { "type": "boolean" },
                    "max_price": { "type": "integer" },
                    "min_protein_pack": { "type": "number" },
                    "max_calories_pack": { "type": "integer" },
                    "limit": { "type": "integer" }
                }
            }
        },
        {
            "name": "build_nutrition_bundle",
            "description": "Optimize a diverse real product bundle from the 3,000-item cached DB meeting INR budget and minimum protein grams, and optionally add all bundle items to the user's cart.",
            "parameters": {
                "type": "object",
                "properties": {
                    "max_budget_inr": { "type": "integer" },
                    "min_protein_g": { "type": "number" },
                    "max_calories": { "type": "integer" },
                    "veg_only": { "type": "boolean" },
                    "item_type": { "type": "string" },
                    "keyword": { "type": "string" },
                    "auto_add_to_cart": { "type": "boolean" }
                },
                "required": ["max_budget_inr"]
            }
        },
        {
            "name": "add_to_cart",
            "description": "Add a specific product by its ID (from search_catalog or build_nutrition_bundle) to the cart.",
            "parameters": {
                "type": "object",
                "properties": {
                    "product_id": { "type": "string" },
                    "qty": { "type": "integer" }
                },
                "required": ["product_id"]
            }
        },
        {
            "name": "add_selected_to_cart",
            "description": "Add all products currently selected by the user to the cart.",
            "parameters": { "type": "object", "properties": {} }
        },
        {
            "name": "remove_from_cart",
            "description": "Remove matching items from the cart by name or product ID.",
            "parameters": {
                "type": "object",
                "properties": { "query": { "type": "string" } },
                "required": ["query"]
            }
        },
        {
            "name": "clear_cart",
            "description": "Clear all items from the shopping cart.",
            "parameters": { "type": "object", "properties": {} }
        },
        {
            "name": "get_cart_summary",
            "description": "Read the current cart item count and subtotal.",
            "parameters": { "type": "object", "properties": {} }
        },
        {
            "name": "compare_selected",
            "description": "Compare products the user selected on product cards.",
            "parameters": { "type": "object", "properties": {} }
        },
        {
            "name": "describe_selected",
            "description": "Show full macros, price, origin, and FSSAI details for selected product(s).",
            "parameters": { "type": "object", "properties": {} }
        },
        {
            "name": "update_card_config",
            "description": "Toggle fields shown on product cards (veg/non-veg FSSAI symbol, volume, price, MRP, discount, unit price, protein, calories, rating, origin, freshness, certification, category, item type, description, ribbon, stock dot, wishlist, add btn, select btn).",
            "parameters": {
                "type": "object",
                "properties": {
                    "show_veg_non_veg": { "type": "boolean" },
                    "show_volume": { "type": "boolean" },
                    "show_price": { "type": "boolean" },
                    "show_mrp_strike": { "type": "boolean" },
                    "show_discount_badge": { "type": "boolean" },
                    "show_unit_price": { "type": "boolean" },
                    "show_category_label": { "type": "boolean" },
                    "show_item_type": { "type": "boolean" },
                    "show_origin": { "type": "boolean" },
                    "show_rating": { "type": "boolean" },
                    "show_freshness": { "type": "boolean" },
                    "show_protein": { "type": "boolean" },
                    "show_calories": { "type": "boolean" },
                    "show_certification": { "type": "boolean" },
                    "show_description": { "type": "boolean" },
                    "show_wishlist_btn": { "type": "boolean" },
                    "show_add_btn": { "type": "boolean" },
                    "show_select_btn": { "type": "boolean" },
                    "show_ribbon": { "type": "boolean" },
                    "show_stock_dot": { "type": "boolean" },
                    "preset_all_on": { "type": "boolean" },
                    "preset_minimal": { "type": "boolean" }
                }
            }
        },
        {
            "name": "update_theme_settings",
            "description": "Switch dark/light mode, visual design theme (Farm, Space, Cyberpunk, Forest, Painting, Premium, Ocean, Desert, Mountain, Ai), animation style (Default, Aurora), sticky bar, scroll speed (0.5-4.0), collapse banner on scroll, or AI pill visibility.",
            "parameters": {
                "type": "object",
                "properties": {
                    "is_dark_theme": { "type": "boolean" },
                    "design": { "type": "string" },
                    "animation": { "type": "string" },
                    "sticky_product_bar": { "type": "boolean" },
                    "collapse_banner_on_scroll": { "type": "boolean" },
                    "show_ai_pill": { "type": "boolean" },
                    "scroll_speed": { "type": "number" }
                }
            }
        },
        {
            "name": "update_layout",
            "description": "Switch UI style (Clean or Pro), product layout (SingleList, Grid2, Grid3, Grid4, CompactHorizontal, TreeView), and Pro extra category strip selectors.",
            "parameters": {
                "type": "object",
                "properties": {
                    "ui_style": { "type": "string" },
                    "layout_mode": { "type": "string" },
                    "strip_enabled": { "type": "boolean" },
                    "extra_strip_selectors": { "type": "boolean" }
                }
            }
        },
        {
            "name": "set_catalog_filters",
            "description": "Filter or sort the live Home product feed.",
            "parameters": {
                "type": "object",
                "properties": {
                    "search_query": { "type": "string" },
                    "sort": { "type": "string" },
                    "item_type": { "type": "string" },
                    "dietary": { "type": "string" },
                    "high_protein_only": { "type": "boolean" },
                    "low_calorie_only": { "type": "boolean" },
                    "certified_only": { "type": "boolean" },
                    "reset_all": { "type": "boolean" }
                }
            }
        },
        {
            "name": "open_screen",
            "description": "Navigate directly to a screen: Home, Cart, Checkout, Profile, Themes, CardCustomisation, ProCustomisations, Qwik, QuakePlus.",
            "parameters": {
                "type": "object",
                "properties": { "screen": { "type": "string" } },
                "required": ["screen"]
            }
        },
        {
            "name": "get_app_state",
            "description": "Inspect the user's current theme, layout, card toggles, selected products, cart, and cached DB stats.",
            "parameters": { "type": "object", "properties": {} }
        }
    ]);
    normalize_schema_case(&base, uppercase_types)
}

fn parse_tool_call_json(name: &str, args: &Value) -> Option<AgentToolCall> {
    match name {
        "build_nutrition_bundle" => Some(AgentToolCall::BuildNutritionBundle {
            max_budget_inr: args.get("max_budget_inr").and_then(Value::as_u64).unwrap_or(70_000) as u32,
            min_protein_g: args.get("min_protein_g").and_then(Value::as_f64).unwrap_or(0.0) as f32,
            max_calories: args.get("max_calories").and_then(Value::as_u64).map(|v| v as u32),
            veg_only: args.get("veg_only").and_then(Value::as_bool),
            item_type: args.get("item_type").and_then(Value::as_str).map(str::to_owned),
            keyword: args.get("keyword").and_then(Value::as_str).map(str::to_owned),
            auto_add_to_cart: args.get("auto_add_to_cart").and_then(Value::as_bool).unwrap_or(true),
        }),
        "add_to_cart" => args.get("product_id").and_then(Value::as_str).map(|id| AgentToolCall::AddToCart {
            product_id: id.to_owned(),
            qty: args.get("qty").and_then(Value::as_u64).unwrap_or(1).max(1) as u32,
        }),
        "add_selected_to_cart" => Some(AgentToolCall::AddSelectedToCart),
        "remove_from_cart" => args.get("query").and_then(Value::as_str).map(|q| AgentToolCall::RemoveFromCart { query: q.to_owned() }),
        "get_cart_summary" => Some(AgentToolCall::GetCartSummary),
        "compare_selected" => Some(AgentToolCall::CompareSelected),
        "describe_selected" => Some(AgentToolCall::DescribeSelected),
        "update_card_config" => Some(AgentToolCall::UpdateCardConfig(CardConfigPatch {
            show_price: args.get("show_price").and_then(Value::as_bool),
            show_mrp_strike: args.get("show_mrp_strike").and_then(Value::as_bool),
            show_discount_badge: args.get("show_discount_badge").and_then(Value::as_bool),
            show_volume: args.get("show_volume").and_then(Value::as_bool),
            show_unit_price: args.get("show_unit_price").and_then(Value::as_bool),
            show_veg_non_veg: args.get("show_veg_non_veg").and_then(Value::as_bool),
            show_category_label: args.get("show_category_label").and_then(Value::as_bool),
            show_item_type: args.get("show_item_type").and_then(Value::as_bool),
            show_origin: args.get("show_origin").and_then(Value::as_bool),
            show_rating: args.get("show_rating").and_then(Value::as_bool),
            show_freshness: args.get("show_freshness").and_then(Value::as_bool),
            show_protein: args.get("show_protein").and_then(Value::as_bool),
            show_calories: args.get("show_calories").and_then(Value::as_bool),
            show_certification: args.get("show_certification").and_then(Value::as_bool),
            show_description: args.get("show_description").and_then(Value::as_bool),
            show_wishlist_btn: args.get("show_wishlist_btn").and_then(Value::as_bool),
            show_add_btn: args.get("show_add_btn").and_then(Value::as_bool),
            show_select_btn: args.get("show_select_btn").and_then(Value::as_bool),
            show_ribbon: args.get("show_ribbon").and_then(Value::as_bool),
            show_stock_dot: args.get("show_stock_dot").and_then(Value::as_bool),
            preset_all_on: args.get("preset_all_on").and_then(Value::as_bool).unwrap_or(false),
            preset_minimal: args.get("preset_minimal").and_then(Value::as_bool).unwrap_or(false),
            ..Default::default()
        })),
        "update_theme_settings" => Some(AgentToolCall::UpdateThemeSettings(ThemePatch {
            is_dark_theme: args.get("is_dark_theme").and_then(Value::as_bool),
            selected_design: args.get("design").and_then(Value::as_str).and_then(|s| detect_design(&s.to_ascii_lowercase())),
            selected_animation: args.get("animation").and_then(Value::as_str).map(|s| if s.eq_ignore_ascii_case("aurora") { AnimationStyle::Aurora } else { AnimationStyle::Default }),
            sticky_product_bar: args.get("sticky_product_bar").and_then(Value::as_bool),
            collapse_banner_on_scroll: args.get("collapse_banner_on_scroll").and_then(Value::as_bool),
            show_ai_pill: args.get("show_ai_pill").and_then(Value::as_bool),
            scroll_speed: args.get("scroll_speed").and_then(Value::as_f64).map(|v| (v as f32).clamp(0.5, 4.0)),
            ..Default::default()
        })),
        "update_layout" => Some(AgentToolCall::UpdateLayout(LayoutPatch {
            ui_style: args.get("ui_style").and_then(Value::as_str).map(|s| if s.eq_ignore_ascii_case("pro") { UiStyle::Pro } else { UiStyle::Clean }),
            layout_mode: args.get("layout_mode").and_then(Value::as_str).and_then(|s| match s.to_ascii_lowercase().as_str() {
                "grid2" | "grid_2" | "2" | "2-col" | "2_col" | "2_column" | "2_columns" | "two_columns" => Some(ProductLayoutMode::Grid2),
                "grid3" | "grid_3" | "3" | "3-col" | "3_col" | "3_column" | "3_columns" => Some(ProductLayoutMode::Grid3),
                "grid4" | "grid_4" | "4" | "4-col" | "4_col" | "4_column" | "4_columns" => Some(ProductLayoutMode::Grid4),
                "compacthorizontal" | "compact_horizontal" | "compact" | "compact_row" => Some(ProductLayoutMode::CompactHorizontal),
                "treeview" | "tree_view" | "tree" => Some(ProductLayoutMode::TreeView),
                "singlelist" | "single_list" | "list" | "1" | "1_column" | "1column" | "one_column" | "one_row" | "1_row" | "single_column" => Some(ProductLayoutMode::SingleList),
                _ => None,
            }),
            strip_enabled: args.get("strip_enabled").and_then(Value::as_bool),
            extra_strip_selectors: args.get("extra_strip_selectors").and_then(Value::as_bool),
        })),
        "set_catalog_filters" => Some(AgentToolCall::SetCatalogFilters(FilterPatch {
            search_query: args.get("search_query").and_then(Value::as_str).map(str::to_owned),
            sort: args.get("sort").and_then(Value::as_str).and_then(|s| match s.to_ascii_lowercase().as_str() {
                "price_low" | "price_asc" => Some(CatalogSort::PriceLowHigh),
                "price_high" | "price_desc" => Some(CatalogSort::PriceHighLow),
                "protein" => Some(CatalogSort::ProteinHighLow),
                "calories" => Some(CatalogSort::CaloriesLowHigh),
                "discount" => Some(CatalogSort::DiscountHighLow),
                "rating" => Some(CatalogSort::RatingHighLow),
                "name" => Some(CatalogSort::NameAZ),
                _ => None,
            }),
            item_type: args.get("item_type").and_then(Value::as_str).map(|s| if s.is_empty() { None } else { Some(s.to_owned()) }),
            dietary: args.get("dietary").and_then(Value::as_str).map(|s| match s.to_ascii_lowercase().as_str() {
                "veg" => DietaryFilter::Veg,
                "non-veg" | "nonveg" => DietaryFilter::NonVeg,
                _ => DietaryFilter::All,
            }),
            high_protein_only: args.get("high_protein_only").and_then(Value::as_bool),
            low_calorie_only: args.get("low_calorie_only").and_then(Value::as_bool),
            certified_only: args.get("certified_only").and_then(Value::as_bool),
            reset_all: args.get("reset_all").and_then(Value::as_bool).unwrap_or(false),
            ..Default::default()
        })),
        "open_screen" => args.get("screen").and_then(Value::as_str).map(|s| match s.to_ascii_lowercase().as_str() {
            "cart" => AgentToolCall::OpenScreen(AgentScreenTarget::Cart),
            "checkout" => AgentToolCall::OpenScreen(AgentScreenTarget::Checkout),
            "profile" => AgentToolCall::OpenScreen(AgentScreenTarget::Profile),
            "themes" => AgentToolCall::OpenScreen(AgentScreenTarget::Themes),
            "cardcustomisation" | "cards" => AgentToolCall::OpenScreen(AgentScreenTarget::CardCustomisation),
            "procustomisations" | "pro" => AgentToolCall::OpenScreen(AgentScreenTarget::ProCustomisations),
            "qwik" => AgentToolCall::OpenScreen(AgentScreenTarget::Qwik),
            "quakeplus" => AgentToolCall::OpenScreen(AgentScreenTarget::QuakePlus),
            _ => AgentToolCall::OpenScreen(AgentScreenTarget::Home),
        }),
        "search_catalog" => Some(AgentToolCall::SearchCatalog {
            keyword: args.get("keyword").and_then(Value::as_str).map(str::to_owned),
            item_type: args.get("item_type").and_then(Value::as_str).map(str::to_owned),
            veg_only: args.get("veg_only").and_then(Value::as_bool),
            max_price: args.get("max_price").and_then(Value::as_u64).map(|v| v as u32),
            min_protein_pack: args.get("min_protein_pack").and_then(Value::as_f64).map(|v| v as f32),
            max_calories_pack: args.get("max_calories_pack").and_then(Value::as_u64).map(|v| v as u32),
            limit: args.get("limit").and_then(Value::as_u64).unwrap_or(5).clamp(1, 10) as usize,
        }),
        "clear_cart" => Some(AgentToolCall::ClearCart),
        "get_app_state" => Some(AgentToolCall::GetAppState),
        _ => None,
    }
}

/// Evaluates read-only tools immediately inside the multi-turn LLM loop so Mistral Nano sees real DB data!
fn eval_readonly_tool_json(name: &str, args: &Value, ctx: &AgentAppContext) -> Option<String> {
    let db = global_db();
    match name {
        "search_catalog" => {
            let res = db.search(
                args.get("keyword").and_then(Value::as_str),
                args.get("item_type").and_then(Value::as_str),
                args.get("veg_only").and_then(Value::as_bool),
                None,
                args.get("max_price").and_then(Value::as_u64).map(|v| v as u32),
                args.get("min_protein_pack").and_then(Value::as_f64).map(|v| v as f32),
                args.get("max_calories_pack").and_then(Value::as_u64).map(|v| v as u32),
                args.get("limit").and_then(Value::as_u64).unwrap_or(6).clamp(1, 10) as usize,
            );
            let rows: Vec<Value> = res.iter().map(|r| json!({
                "id": r.id, "name": r.name, "type": r.item_type, "price_inr": r.price,
                "volume": r.volume, "veg": r.is_veg, "protein_g": r.protein_pack, "calories": r.calories_pack, "rating": r.rating
            })).collect();
            Some(json!({ "matches": rows }).to_string())
        }
        "get_app_state" => Some(json!({
            "theme": ctx.design_name, "dark": ctx.is_dark, "ui": ctx.ui_style_name, "layout": ctx.layout_name,
            "card_veg_non_veg": ctx.card_veg_non_veg, "card_volume": ctx.card_volume,
            "cart_items": ctx.cart_items_count, "cart_subtotal_inr": ctx.cart_subtotal_inr,
            "selected": ctx.selected_summary, "db_stats": db.compact_stats_summary()
        }).to_string()),
        "get_cart_summary" => Some(json!({
            "items": ctx.cart_items_count, "subtotal_inr": ctx.cart_subtotal_inr
        }).to_string()),
        "compare_selected" | "describe_selected" => Some(json!({ "selected": ctx.selected_summary }).to_string()),
        _ => None,
    }
}

fn system_prompt(ctx: &AgentAppContext) -> String {
    format!(
        "You are QuakeTEST's built-in agentic shopping and UI assistant. Keep replies brief, clean, and helpful (plain sentences, no markdown stars or emoji). Call the provided tools whenever the user wants nutrition bundles, cart changes, card toggles, theme/mode switches, filters, or layouts. Live state: theme={}, dark={}, ui={}, layout={}, card_veg_non_veg={}, card_volume={}, cart_items={} ({}), selected=[{}].",
        ctx.design_name,
        ctx.is_dark,
        ctx.ui_style_name,
        ctx.layout_name,
        ctx.card_veg_non_veg,
        ctx.card_volume,
        ctx.cart_items_count,
        format_inr(ctx.cart_subtotal_inr),
        if ctx.selected_summary.is_empty() { "none" } else { &ctx.selected_summary }
    )
}

/// Multi-turn agentic loop (up to 4 rounds) compatible with OpenRouter (Mistral 5 Nano).
fn call_openai_agent_loop_with(
    base_url: &str,
    api_key: &str,
    model: &str,
    prompt: &str,
    ctx: &AgentAppContext,
) -> Result<(String, Vec<AgentToolCall>), String> {
    let base = base_url.trim_end_matches('/');
    if !base.starts_with("https://") {
        return Err("Endpoint URL must start with https://".to_owned());
    }
    let url = format!("{base}/chat/completions");
    let decls = tool_declarations_json(false);
    let tools: Vec<Value> = decls
        .as_array()
        .map(|arr| arr.iter().map(|d| json!({ "type": "function", "function": d })).collect())
        .unwrap_or_default();

    let mut messages = vec![
        json!({ "role": "system", "content": system_prompt(ctx) }),
        json!({ "role": "user", "content": prompt }),
    ];
    let mut collected_calls: Vec<AgentToolCall> = Vec::new();
    let mut final_text = String::new();

    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(20)))
        .build()
        .new_agent();

    for _round in 0..4 {
        let body = json!({
            "model": model,
            "messages": messages,
            "tools": tools,
            "tool_choice": "auto",
        });
        let payload = serde_json::to_string(&body).map_err(|e| e.to_string())?;
        let mut req = agent
            .post(&url)
            .header("Authorization", &format!("Bearer {}", api_key.trim()))
            .header("Content-Type", "application/json");
        if base.contains("openrouter.ai") {
            req = req
                .header("HTTP-Referer", "https://github.com/Muserfuserm/quake-rust")
                .header("X-Title", "QuakeTEST");
        }
        let mut resp = req.send(payload.as_bytes()).map_err(|e| format!("LLM unreachable: {e}"))?;
        let status = resp.status().as_u16();
        let text = resp.body_mut().read_to_string().map_err(|e| e.to_string())?;
        if !(200..300).contains(&status) {
            return Err(format!("HTTP {status}"));
        }
        let val: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        let msg = val.pointer("/choices/0/message").cloned().unwrap_or(Value::Null);
        let content = msg.get("content").and_then(Value::as_str).unwrap_or("").trim().to_owned();
        let tcs = msg.get("tool_calls").and_then(Value::as_array).cloned().unwrap_or_default();

        if tcs.is_empty() {
            final_text = content;
            break;
        }

        messages.push(msg);
        let mut saw_readonly_reply = false;
        for tc in &tcs {
            let call_id = tc.get("id").and_then(Value::as_str).unwrap_or("call_1");
            let name = tc.pointer("/function/name").and_then(Value::as_str).unwrap_or("");
            let raw_args = tc.pointer("/function/arguments").and_then(Value::as_str).unwrap_or("{}");
            let args: Value = serde_json::from_str(raw_args).unwrap_or_else(|_| json!({}));

            if let Some(parsed) = parse_tool_call_json(name, &args) {
                collected_calls.push(parsed);
            }
            if let Some(ro_json) = eval_readonly_tool_json(name, &args, ctx) {
                saw_readonly_reply = true;
                messages.push(json!({
                    "role": "tool",
                    "tool_call_id": call_id,
                    "content": ro_json,
                }));
            } else {
                messages.push(json!({
                    "role": "tool",
                    "tool_call_id": call_id,
                    "content": "{\"queued\":true}",
                }));
            }
        }
        if !saw_readonly_reply {
            if !content.is_empty() {
                final_text = content;
            }
            break;
        }
    }

    Ok((final_text, collected_calls))
}

/// Pure helper used by tests & UI executor to apply a CardConfigPatch cleanly.
pub fn apply_card_patch(cfg: &mut CardCustomization, p: &CardConfigPatch) -> Vec<&'static str> {
    let mut changed = Vec::new();
    if p.preset_reset { *cfg = CardCustomization::default(); changed.push("reset to default"); }
    if p.preset_all_on {
        cfg.show_price = true; cfg.show_mrp_strike = true; cfg.show_discount_badge = true;
        cfg.show_volume = true; cfg.show_unit_price = true; cfg.show_veg_non_veg = true;
        cfg.show_category_label = true; cfg.show_item_type = true; cfg.show_origin = true;
        cfg.show_rating = true; cfg.show_freshness = true; cfg.show_protein = true;
        cfg.show_calories = true; cfg.show_certification = true; cfg.show_description = true;
        cfg.show_wishlist_btn = true; cfg.show_add_btn = true; cfg.show_select_btn = true;
        cfg.show_ribbon = true; cfg.show_stock_dot = true;
        changed.push("all fields ON");
    }
    if p.preset_minimal {
        *cfg = CardCustomization {
            show_price: true, show_volume: true, show_add_btn: true, show_select_btn: true,
            show_mrp_strike: false, show_discount_badge: false, show_wishlist_btn: false,
            ..Default::default()
        };
        changed.push("minimal preset");
    }
    macro_rules! set_opt {
        ($field:ident, $label:expr) => {
            if let Some(v) = p.$field {
                cfg.$field = v;
                changed.push(if v { concat!($label, "=ON") } else { concat!($label, "=OFF") });
            }
        };
    }
    set_opt!(show_price, "price");
    set_opt!(show_mrp_strike, "mrp");
    set_opt!(show_discount_badge, "discount");
    set_opt!(show_volume, "volume");
    set_opt!(show_unit_price, "unit_price");
    set_opt!(show_veg_non_veg, "veg_non_veg");
    set_opt!(show_category_label, "category");
    set_opt!(show_item_type, "type");
    set_opt!(show_origin, "origin");
    set_opt!(show_rating, "rating");
    set_opt!(show_freshness, "freshness");
    set_opt!(show_protein, "protein");
    set_opt!(show_calories, "calories");
    set_opt!(show_certification, "certification");
    set_opt!(show_description, "description");
    set_opt!(show_wishlist_btn, "wishlist");
    set_opt!(show_add_btn, "add_btn");
    set_opt!(show_select_btn, "select_btn");
    set_opt!(show_ribbon, "ribbon");
    set_opt!(show_stock_dot, "stock_dot");
    if let Some(cs) = p.corner_style { cfg.corner_style = cs; changed.push(cs.label()); }
    if let Some(d) = p.density { cfg.density = d; changed.push(d.label()); }
    changed
}

/// Helper to summarize a real nutrition bundle execution nicely.
pub fn format_bundle_reply(
    max_budget_inr: u32,
    min_protein_g: f32,
    auto_added: bool,
    bundle: &crate::ai_db::BundleSelection,
) -> (String, Vec<AgentProductChip>) {
    let mut lines = Vec::new();
    let mut chips = Vec::new();
    if bundle.items.is_empty() {
        return (
            format!("No product combo found under {} matching those filters.", format_inr(max_budget_inr)),
            chips,
        );
    }
    if auto_added {
        let total_n = bundle.items.iter().map(|(_, q)| *q).sum::<u32>();
        let cal_str = format_inr(bundle.total_calories).trim_start_matches('₹').to_owned();
        lines.push(format!(
            "Added {total_n} {} to your cart ({} total, {:.1}g protein, {} kcal){}:",
            if total_n == 1 { "item" } else { "items" },
            format_inr(bundle.total_cost_inr),
            bundle.total_protein_g,
            cal_str,
            if min_protein_g > 0.0 && bundle.met_protein_target { " (target met)" } else { "" }
        ));
    } else {
        let cal_str = format_inr(bundle.total_calories).trim_start_matches('₹').to_owned();
        lines.push(format!(
            "Best combo under {} ({:.1}g protein, {} kcal):",
            format_inr(max_budget_inr),
            bundle.total_protein_g,
            cal_str
        ));
    }
    for (rec, qty) in &bundle.items {
        let dietary = if rec.is_veg { "Veg" } else { "Non-Veg" };
        lines.push(format!(
            "• {}× {} ({}, {}) — {} • {:.1}g protein",
            qty, rec.name, rec.volume, dietary, format_inr(rec.price * qty), rec.protein_pack * (*qty as f32)
        ));
        chips.push(AgentProductChip {
            id: rec.id.clone(),
            name: rec.name.clone(),
            price: rec.price,
            subtitle: format!("{} • {:.0}g protein • {}", rec.volume, rec.protein_pack, dietary),
        });
    }
    if let Some(p) = bundle.items.first().and_then(|(r, _)| find_product(&r.id)) {
        let _ = p;
    }
    (lines.join("\n"), chips)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn collect_types(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::Object(map) => {
                for (k, val) in map {
                    if k == "type" {
                        if let Value::String(s) = val {
                            out.push(s.clone());
                        }
                    } else {
                        collect_types(val, out);
                    }
                }
            }
            Value::Array(arr) => {
                for x in arr {
                    collect_types(x, out);
                }
            }
            _ => {}
        }
    }

    #[test]
    fn openrouter_defaults_and_schema_casing() {
        let cfg = AgentConfig::default();
        assert_eq!(cfg.provider, AgentProvider::KoaDecisions);
        assert_eq!(cfg.koa_base_url, "https://labs.agentforce.com/v1");
        assert_eq!(cfg.koa_model, "koa-decisions");
        assert_eq!(cfg.openrouter_model, "mistralai/mistral-5-nano");
        if option_env!("QUAKE_KOA_API_KEY").is_none() && option_env!("QUAKE_OPENROUTER_API_KEY").is_none() {
            assert_eq!(cfg.badge_label(), "Koa Decisions • Offline fallback");
        }

        let mut both = cfg.clone();
        both.koa_api_key = "placeholder-koa".to_owned();
        both.openrouter_api_key = "placeholder-or".to_owned();
        assert!(both.is_live_llm());
        assert_eq!(both.badge_label(), "Koa Decisions + Mistral 5 Nano");

        let parsed_lay = parse_tool_call_json("update_layout", &json!({ "layout_mode": "1_column" }));
        assert!(matches!(
            parsed_lay,
            Some(AgentToolCall::UpdateLayout(LayoutPatch { layout_mode: Some(ProductLayoutMode::SingleList), .. }))
        ));
        let parsed_card = parse_tool_call_json("update_card_config", &json!({ "preset_all_on": true }));
        assert!(matches!(
            parsed_card,
            Some(AgentToolCall::UpdateCardConfig(CardConfigPatch { preset_all_on: true, .. }))
        ));

        let lower = tool_declarations_json(false);
        let tools = lower.as_array().expect("tools array");
        assert_eq!(tools.len(), 15, "all 15 agent tools must be exposed");
        let mut lower_types = Vec::new();
        collect_types(&lower, &mut lower_types);
        assert!(!lower_types.is_empty());
        assert!(lower_types.iter().all(|t| t == &t.to_ascii_lowercase()));

        let upper = tool_declarations_json(true);
        let mut upper_types = Vec::new();
        collect_types(&upper, &mut upper_types);
        assert!(upper_types.iter().all(|t| t == &t.to_ascii_uppercase()));
    }

    #[test]
    fn koa_response_parsing_and_smart_search() {
        let decisions_resp = json!({
            "answers": [
                { "type": "choice", "name": "intent", "choice": "update_theme_settings", "confidence": 0.94 },
                { "type": "predicate", "name": "needs_llm_escalation", "probability": 0.08 }
            ]
        });
        assert_eq!(
            decision_choice(&decisions_resp, "intent"),
            Some(("update_theme_settings".to_owned(), 0.94))
        );
        assert!((decision_predicate(&decisions_resp, "needs_llm_escalation").unwrap() - 0.08).abs() < 0.001);

        let sysone_resp = json!({
            "answers": {
                "intent": { "type": "choice", "choice": "search_catalog", "confidence": 0.87 },
                "veg_only": { "type": "noul", "noul": 0.91 }
            }
        });
        assert_eq!(decision_choice(&sysone_resp, "intent"), Some(("search_catalog".to_owned(), 0.87)));
        assert!((decision_predicate(&sysone_resp, "veg_only").unwrap() - 0.91).abs() < 0.001);

        let ss = parse_local_smart_search("veg seafood under 2000 high protein");
        assert_eq!(ss.patch.dietary, Some(DietaryFilter::Veg));
        assert_eq!(ss.patch.price_range, Some(PriceRangeFilter::Range500To2k));
        assert_eq!(ss.patch.high_protein_only, Some(true));
        assert!(ss.summary.contains("Veg"));
    }
}

