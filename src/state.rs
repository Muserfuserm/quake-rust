use std::collections::HashMap;
use std::time::Instant;

use crate::data::constants::{DELIVERY_FEE, FREQUENT_PRODUCT_IDS};
use crate::data::*;
use crate::formatters::{date_from_secs, fnv1a_64, now_millis, now_secs, time_from_secs, validate_card};
use crate::storage::{load_state, save_state};
use crate::theme::Palette;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TradeMode {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphTab {
    Overview,
    Analytics,
    Network,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphPeriod {
    H1,
    H24,
    D7,
    D30,
    Y1,
}

impl GraphPeriod {
    pub const ALL: [Self; 5] = [Self::H1, Self::H24, Self::D7, Self::D30, Self::Y1];
    pub const fn label(self) -> &'static str {
        match self {
            Self::H1 => "1H",
            Self::H24 => "24H",
            Self::D7 => "7D",
            Self::D30 => "30D",
            Self::Y1 => "1Y",
        }
    }
    pub const fn step_secs(self) -> u64 {
        match self {
            Self::H1 => 90,
            Self::H24 => 1800,
            Self::D7 => 10_800,
            Self::D30 => 64_800,
            Self::Y1 => 788_400,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileTab {
    Orders,
    Wishlist,
    Account,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginStep {
    Email,
    VerifyEmail,
    Setup,
}

#[derive(Debug, Clone)]
pub enum Overlay {
    None,
    ProductDetails(&'static str),
    Cart,
    Checkout,
    OrderDetails(usize),
    Profile(ProfileTab),
    ThemeOptions,
    ThemeGallery,
    AiTheme,
    TradeQwik(TradeMode),
    SendQwik,
    TransactionHistory,
    QwikGraph,
    VerificationTest,
    NetworkTest,
    Language,
    Notifications,
    Signup,
    EmailLogin,
    VisualSearch,
    EditProfile,
    LogoutConfirm,
    AuroraSettings,
    Security,
    CardCustomisation,
    ProCustomisations,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StripMenu {
    Sort,
    ItemType,
    Price,
    Dietary,
    Origin,
}

pub struct Toast {
    pub title: String,
    pub message: String,
    pub is_error: bool,
    pub created_at: Instant,
    pub details: Vec<(String, String)>,
    pub expanded: bool,
    pub drag_y: f32,
    pub expand_t: f32,
}

pub struct SuccessBanner {
    pub title: String,
    pub subtitle: String,
    pub started_at: Instant,
    pub auto_close_overlay: bool,
}

pub struct AppState {
    pub data: PersistedData,
    pub active_tab: AppTab,
    pub overlay: Overlay,
    pub overlay_stack: Vec<Overlay>,
    pub top_inset: f32,
    pub bottom_inset: f32,
    pub swipe_back_progress: Option<f32>,
    pub swipe_back_armed: bool,
    pub sheet_drag_y: f32,

    // Aurora 1,000 micro-animation engine & settings UI state
    pub aurora: crate::animations::AuroraEngine,
    pub aurora_search: String,
    pub aurora_expanded_group: Option<crate::animations::AuroraGroup>,
    pub screen_enter_key: u64,

    // Home / Search / Product AI chat
    pub search_query: String,
    pub show_search_icons: bool,
    pub visual_search_input: String,
    pub banner_index: usize,
    pub details_image_index: usize,
    pub details_prev_image_index: usize,
    pub details_variant_idx: usize,
    pub details_qty: u32,
    pub details_nutrition_basis: crate::nutrition::NutritionBasis,
    pub details_subscribe: bool,
    pub details_subscribe_freq: usize,
    pub details_scroll_y: f32,
    pub details_pending_scroll_y: Option<f32>,
    pub expanded_ai_product: Option<&'static str>,
    pub product_chats: HashMap<&'static str, Vec<ChatMessage>>,
    pub product_chat_input: String,
    pub edit_menu_open: bool,
    pub editing_name_inline: bool,

    // QuakeTEST AI-native persistent pill & agent state
    pub ai_selected_product_ids: Vec<&'static str>,
    pub ai_pill_expanded: bool,
    pub ai_pill_expand_t: f32,
    pub ai_pill_drag_y: f32,
    pub ai_chat: Vec<crate::ai_agent::AgentChatMessage>,
    pub ai_input: String,
    pub ai_config: crate::ai_agent::AgentConfig,
    pub ai_think_harder: bool,
    pub ai_pending: Option<crate::ai_agent::PendingAgentReply>,
    pub ai_last_prompt: String,
    pub smart_search_pending: Option<crate::ai_agent::PendingSmartSearch>,
    pub smart_search_badge: Option<String>,

    // Minimal category strip filters & sort
    pub catalog_sort: CatalogSort,
    pub filter_item_type: Option<String>,
    pub filter_price_range: PriceRangeFilter,
    pub filter_dietary: DietaryFilter,
    pub filter_high_protein: bool,
    pub filter_low_calorie: bool,
    pub filter_certified: bool,
    pub filter_discount_20: bool,
    pub filter_top_rated: bool,
    pub filter_selected_only: bool,
    pub filter_origin_region: Option<String>,
    pub active_strip_menu: Option<StripMenu>,

    // Tree View expand state
    pub tree_expanded_cats: std::collections::HashSet<Category>,
    pub tree_expanded_types: std::collections::HashSet<(Category, String)>,

    // Cached filter result so 3,000-item catalog never re-scans every frame
    cached_filter_key: (FilterCategory, String),
    cached_filtered: Vec<&'static Product>,
    filter_dirty: bool,

    // Scroll & bottom bar auto-hide + collapsible banner
    pub bottom_bar_visible: bool,
    pub last_home_scroll_y: f32,
    pub home_pending_scroll_y: Option<f32>,
    pub last_qwik_scroll_y: f32,
    pub banner_collapse_t: f32,

    // Checkout form
    pub checkout_delivery_day_offset: i64,
    pub card_number: String,
    pub card_name: String,
    pub card_expiry: String,
    pub card_cvv: String,

    // Trade (Buy/Sell) & Send forms
    pub trade_amount: String,
    pub trade_method: String,
    pub bank_account: String,
    pub bank_ifsc: String,
    pub bank_holder: String,
    pub send_address: String,
    pub send_amount: String,
    pub success: Option<SuccessBanner>,

    // Graph / analytics
    pub graph_tab: GraphTab,
    pub graph_period: GraphPeriod,
    pub graph_selected_idx: Option<usize>,
    pub qwik_value: f64,
    pub qwik_change_pct: f64,
    pub last_tick_at: Instant,

    // Verification & Network tests
    pub verif_history: Vec<VerificationRun>,
    pub verif_show_history: bool,
    pub verif_last_run: Option<VerificationRun>,
    pub net_test_running_since: Option<Instant>,
    pub net_test_result: Option<bool>,

    // Auth / Profile edit / AI theme
    pub login_step: LoginStep,
    pub login_email: String,
    pub login_password: String,
    pub login_password_confirm: String,
    pub auth_is_signup: bool,
    pub auth_show_config: bool,
    pub auth_api_key_draft: String,
    pub auth_base_url_draft: String,
    pub auth_config: crate::auth::AuthConfig,
    pub auth_session: Option<crate::auth::AuthSession>,
    pub auth_limiter: crate::auth::AuthRateLimiter,
    pub auth_pending: Option<crate::auth::PendingAuth>,
    pub auth_last_error: String,
    pub login_name: String,
    pub login_avatar_url: String,
    pub edit_name_buf: String,
    pub edit_avatar_buf: String,
    pub ai_theme_prompt: String,

    // Transient UI feedback
    pub toast: Option<Toast>,
    pub app_started_at: Instant,
    pub prefetched_categories: Vec<FilterCategory>,
    pub prefetched_themes: bool,
    pub pending_screenshot_setup: bool,
}

impl AppState {
    pub fn load() -> Self {
        let data = load_state();
        Self {
            edit_name_buf: data.account_name.clone(),
            edit_avatar_buf: data.avatar_url.clone().unwrap_or_default(),
            data,
            active_tab: AppTab::Home,
            overlay: Overlay::None,
            overlay_stack: Vec::new(),
            top_inset: 0.0,
            bottom_inset: 0.0,
            swipe_back_progress: None,
            swipe_back_armed: false,
            sheet_drag_y: 0.0,
            aurora: crate::animations::AuroraEngine::new(),
            aurora_search: String::new(),
            aurora_expanded_group: None,
            screen_enter_key: 1,
            search_query: String::new(),
            show_search_icons: false,
            visual_search_input: String::new(),
            banner_index: 0,
            details_image_index: 0,
            details_prev_image_index: 0,
            details_variant_idx: 1,
            details_qty: 1,
            details_nutrition_basis: crate::nutrition::NutritionBasis::Per100g,
            details_subscribe: false,
            details_subscribe_freq: 0,
            details_scroll_y: 0.0,
            details_pending_scroll_y: None,
            expanded_ai_product: None,
            product_chats: HashMap::new(),
            product_chat_input: String::new(),
            edit_menu_open: false,
            editing_name_inline: false,
            ai_selected_product_ids: Vec::new(),
            ai_pill_expanded: false,
            ai_pill_expand_t: 0.0,
            ai_pill_drag_y: 0.0,
            ai_chat: Vec::new(),
            ai_input: String::new(),
            ai_config: crate::ai_agent::load_agent_config(),
            ai_think_harder: false,
            ai_pending: None,
            ai_last_prompt: String::new(),
            smart_search_pending: None,
            smart_search_badge: None,
            catalog_sort: CatalogSort::Relevance,
            filter_item_type: None,
            filter_price_range: PriceRangeFilter::All,
            filter_dietary: DietaryFilter::All,
            filter_high_protein: false,
            filter_low_calorie: false,
            filter_certified: false,
            filter_discount_20: false,
            filter_top_rated: false,
            filter_selected_only: false,
            filter_origin_region: None,
            active_strip_menu: None,
            tree_expanded_cats: [Category::Premium].into_iter().collect(),
            tree_expanded_types: std::collections::HashSet::new(),
            cached_filter_key: (FilterCategory::All, "\x00__init".to_owned()),
            cached_filtered: Vec::new(),
            filter_dirty: true,
            bottom_bar_visible: true,
            last_home_scroll_y: 0.0,
            home_pending_scroll_y: None,
            last_qwik_scroll_y: 0.0,
            banner_collapse_t: 0.0,
            checkout_delivery_day_offset: 1,
            card_number: String::new(),
            card_name: String::new(),
            card_expiry: String::new(),
            card_cvv: String::new(),
            trade_amount: String::new(),
            trade_method: "UPI".to_owned(),
            bank_account: String::new(),
            bank_ifsc: String::new(),
            bank_holder: String::new(),
            send_address: String::new(),
            send_amount: String::new(),
            success: None,
            graph_tab: GraphTab::Overview,
            graph_period: GraphPeriod::H1,
            graph_selected_idx: None,
            qwik_value: 1.0,
            qwik_change_pct: 0.0,
            last_tick_at: Instant::now(),
            verif_history: Vec::new(),
            verif_show_history: false,
            verif_last_run: None,
            net_test_running_since: None,
            net_test_result: None,
            login_step: LoginStep::Email,
            login_email: String::new(),
            login_password: String::new(),
            login_password_confirm: String::new(),
            auth_is_signup: false,
            auth_show_config: false,
            auth_api_key_draft: crate::auth::load_config().api_key,
            auth_base_url_draft: crate::auth::load_config().custom_base_url,
            auth_config: crate::auth::load_config(),
            auth_session: crate::auth::load_session(),
            auth_limiter: crate::auth::load_limiter(),
            auth_pending: None,
            auth_last_error: String::new(),
            login_name: String::new(),
            login_avatar_url: String::new(),
            ai_theme_prompt: String::new(),
            toast: None,
            app_started_at: Instant::now(),
            prefetched_categories: Vec::new(),
            prefetched_themes: false,
            pending_screenshot_setup: false,
        }
    }

    pub fn palette(&self) -> Palette {
        Palette::build(self.data.selected_design, self.data.is_dark_theme, self.data.ai_theme.as_ref())
    }

    pub fn persist(&self) {
        save_state(&self.data);
    }

    pub fn show_toast(&mut self, title: impl Into<String>, message: impl Into<String>, is_error: bool) {
        self.toast = Some(Toast {
            title: title.into(),
            message: message.into(),
            is_error,
            created_at: Instant::now(),
            details: Vec::new(),
            expanded: false,
            drag_y: 0.0,
            expand_t: 0.0,
        });
    }

    pub fn show_toast_with_details(
        &mut self,
        title: impl Into<String>,
        message: impl Into<String>,
        is_error: bool,
        details: Vec<(String, String)>,
    ) {
        self.toast = Some(Toast {
            title: title.into(),
            message: message.into(),
            is_error,
            created_at: Instant::now(),
            details,
            expanded: false,
            drag_y: 0.0,
            expand_t: 0.0,
        });
    }

    pub fn haptic(&self, event: crate::platform::HapticEvent) {
        crate::platform::trigger_haptic(event, self.data.haptic_strength);
    }

    pub fn open_overlay(&mut self, next: Overlay) {
        if !matches!(self.overlay, Overlay::None) {
            self.overlay_stack.push(self.overlay.clone());
            if self.overlay_stack.len() > 16 {
                self.overlay_stack.remove(0);
            }
        }
        if matches!(next, Overlay::ProductDetails(_)) {
            self.details_image_index = 0;
            self.details_prev_image_index = 0;
            self.details_variant_idx = 1; // Matches the product's default pack size (index 1 in build_variants)
            self.details_qty = 1;
            self.details_nutrition_basis = crate::nutrition::NutritionBasis::Per100g;
            self.details_subscribe = false;
            self.details_subscribe_freq = 0;
            self.details_scroll_y = 0.0;
        }
        if matches!(next, Overlay::TradeQwik(_)) {
            self.trade_amount.clear();
            self.trade_method = "UPI".to_owned();
        }
        if matches!(next, Overlay::EditProfile) {
            self.edit_name_buf = self.data.account_name.clone();
            self.edit_avatar_buf = self.data.avatar_url.clone().unwrap_or_default();
        }
        self.sheet_drag_y = 0.0;
        self.screen_enter_key = self.screen_enter_key.wrapping_add(1);
        self.aurora.restart(0x5C8E_0000 | self.screen_enter_key);
        self.overlay = next;
    }

    pub fn set_details_image_index(&mut self, next: usize) {
        let clamped = next % 4;
        if clamped != self.details_image_index {
            self.details_prev_image_index = self.details_image_index;
            self.details_image_index = clamped;
            self.aurora.restart(0x6A11_E847);
        }
    }

    pub fn close_overlay(&mut self) {
        self.sheet_drag_y = 0.0;
        self.screen_enter_key = self.screen_enter_key.wrapping_add(1);
        self.aurora.restart(0x5C8E_0000 | self.screen_enter_key);
        if let Some(prev) = self.overlay_stack.pop() {
            self.overlay = prev;
        } else {
            self.overlay = Overlay::None;
        }
    }

    /// Unified back handler for Android Back button, system edge-swipe, and in-app swipe-back gesture.
    /// Returns `true` if the event was consumed inside the app.
    pub fn navigate_back(&mut self) -> bool {
        if self.edit_menu_open {
            self.edit_menu_open = false;
            return true;
        }
        if self.editing_name_inline {
            self.editing_name_inline = false;
            return true;
        }
        if !matches!(self.overlay, Overlay::None) {
            self.close_overlay();
            return true;
        }
        if self.expanded_ai_product.is_some() {
            self.expanded_ai_product = None;
            return true;
        }
        if self.show_search_icons {
            self.show_search_icons = false;
            return true;
        }
        if !self.search_query.is_empty() {
            self.search_query.clear();
            return true;
        }
        if self.active_tab != AppTab::Home {
            self.active_tab = AppTab::Home;
            return true;
        }
        false
    }

    pub fn cart_total_qty(&self) -> u32 {
        self.data.cart.iter().map(|i| i.quantity).sum()
    }

    pub fn cart_subtotal(&self) -> u32 {
        self.data.cart.iter().map(CartItem::line_total).sum()
    }

    pub fn is_in_cart(&self, id: &str) -> bool {
        self.data.cart.iter().any(|i| i.product_id == id)
    }

    pub fn toggle_cart_product(&mut self, p: &Product) {
        if let Some(idx) = self.data.cart.iter().position(|i| i.product_id == p.id) {
            let removed = self.data.cart.remove(idx);
            self.show_toast_with_details(
                "Removed from Cart",
                "",
                false,
                vec![
                    ("Item".to_owned(), p.name.to_owned()),
                    ("Pack".to_owned(), removed.volume),
                    ("Qty".to_owned(), removed.quantity.to_string()),
                ],
            );
        } else {
            self.data.cart.push(CartItem::from_product(p, 1));
            let price = p.discounted_price();
            self.show_toast_with_details(
                "Added to Cart",
                "",
                false,
                vec![
                    ("Item".to_owned(), p.name.to_owned()),
                    ("Pack".to_owned(), p.volume.to_owned()),
                    ("Qty".to_owned(), "1".to_owned()),
                    ("Price".to_owned(), crate::formatters::format_inr(price)),
                ],
            );
        }
        self.persist();
    }

    pub fn add_or_increment_cart(&mut self, p: &Product) {
        let new_qty = if let Some(item) = self.data.cart.iter_mut().find(|i| i.product_id == p.id) {
            item.quantity += 1;
            item.quantity
        } else {
            self.data.cart.push(CartItem::from_product(p, 1));
            1
        };
        let unit = p.discounted_price();
        self.show_toast_with_details(
            "Added to Cart",
            "",
            false,
            vec![
                ("Item".to_owned(), p.name.to_owned()),
                ("Pack".to_owned(), p.volume.to_owned()),
                ("Qty Added".to_owned(), "1".to_owned()),
                ("In Cart".to_owned(), new_qty.to_string()),
                ("Unit Price".to_owned(), crate::formatters::format_inr(unit)),
                ("Cart Line Total".to_owned(), crate::formatters::format_inr(unit.saturating_mul(new_qty))),
            ],
        );
        self.persist();
    }

    pub fn add_variant_to_cart(&mut self, p: &Product, variant_label: &str, unit_price: u32, qty: u32, sub_label: Option<&str>) {
        let vol = match sub_label {
            Some(freq) => format!("{variant_label} • Sub {freq}"),
            None => variant_label.to_owned(),
        };
        let qty = qty.max(1);
        let total_in_cart = if let Some(item) = self.data.cart.iter_mut().find(|i| i.product_id == p.id && i.volume == vol) {
            item.quantity += qty;
            item.quantity
        } else {
            let mut item = CartItem::from_product(p, qty);
            item.volume = vol;
            item.unit_price = unit_price;
            self.data.cart.push(item);
            qty
        };
        let added_total = unit_price.saturating_mul(qty);
        let mut details = vec![
            ("Item".to_owned(), p.name.to_owned()),
            ("Pack".to_owned(), variant_label.to_owned()),
            ("Qty Added".to_owned(), qty.to_string()),
            ("Unit Price".to_owned(), crate::formatters::format_inr(unit_price)),
            ("Total Added".to_owned(), crate::formatters::format_inr(added_total)),
        ];
        if total_in_cart != qty {
            details.push(("In Cart".to_owned(), total_in_cart.to_string()));
        }
        if let Some(freq) = sub_label {
            details.push(("Schedule".to_owned(), freq.to_owned()));
        }
        self.show_toast_with_details(
            if sub_label.is_some() { "Subscription Added" } else { "Added to Cart" },
            "",
            false,
            details,
        );
        self.persist();
    }

    pub fn update_cart_qty(&mut self, idx: usize, delta: i32) {
        if let Some(item) = self.data.cart.get_mut(idx) {
            let next = (item.quantity as i32 + delta).max(1) as u32;
            item.quantity = next;
            self.persist();
        }
    }

    pub fn remove_cart_index(&mut self, idx: usize) {
        if idx < self.data.cart.len() {
            self.data.cart.remove(idx);
            self.persist();
        }
    }

    pub fn is_wishlisted(&self, id: &str) -> bool {
        self.data.wishlist_ids.iter().any(|x| x == id)
    }

    pub fn toggle_wishlist(&mut self, p: &Product) {
        if let Some(pos) = self.data.wishlist_ids.iter().position(|x| x == p.id) {
            self.data.wishlist_ids.remove(pos);
            self.show_toast_with_details(
                "Removed from Wishlist",
                "",
                false,
                vec![("Item".to_owned(), p.name.to_owned())],
            );
        } else {
            self.data.wishlist_ids.push(p.id.to_owned());
            self.show_toast_with_details(
                "Saved to Wishlist",
                "",
                false,
                vec![
                    ("Item".to_owned(), p.name.to_owned()),
                    ("Price".to_owned(), crate::formatters::format_inr(p.discounted_price())),
                ],
            );
        }
        self.persist();
    }

    pub fn filtered_products(&self) -> Vec<&'static Product> {
        let q = self.search_query.trim().to_ascii_lowercase();
        if !q.is_empty() {
            return PRODUCTS
                .iter()
                .filter(|p| {
                    let lang = self.data.selected_language;
                    p.name.to_ascii_lowercase().contains(&q)
                        || p.origin.to_ascii_lowercase().contains(&q)
                        || crate::lang_packs::prod_name(lang, p).to_lowercase().contains(&q)
                        || crate::lang_packs::prod_origin(lang, p).to_lowercase().contains(&q)
                })
                .collect();
        }
        match self.data.selected_category {
            FilterCategory::FrequentlyPurchased => FREQUENT_PRODUCT_IDS
                .iter()
                .filter_map(|id| find_product(id))
                .collect(),
            FilterCategory::All => PRODUCTS.iter().collect(),
            FilterCategory::Premium => PRODUCTS.iter().filter(|p| p.category == Category::Premium).collect(),
            FilterCategory::NewCollection => PRODUCTS.iter().filter(|p| p.category == Category::NewCollection).collect(),
            FilterCategory::Casual => PRODUCTS.iter().filter(|p| p.category == Category::Casual).collect(),
            FilterCategory::Daily => PRODUCTS.iter().filter(|p| p.category == Category::Daily).collect(),
        }
    }

    pub fn mark_filters_dirty(&mut self) {
        self.filter_dirty = true;
    }

    pub fn active_filter_count(&self) -> usize {
        let mut n = 0usize;
        if self.catalog_sort != CatalogSort::Relevance { n += 1; }
        if self.filter_item_type.is_some() { n += 1; }
        if self.filter_price_range != PriceRangeFilter::All { n += 1; }
        if self.filter_dietary != DietaryFilter::All { n += 1; }
        if self.filter_high_protein { n += 1; }
        if self.filter_low_calorie { n += 1; }
        if self.filter_certified { n += 1; }
        if self.filter_discount_20 { n += 1; }
        if self.filter_top_rated { n += 1; }
        if self.filter_selected_only { n += 1; }
        if self.filter_origin_region.is_some() { n += 1; }
        n
    }

    pub fn clear_catalog_filters(&mut self) {
        self.catalog_sort = CatalogSort::Relevance;
        self.filter_item_type = None;
        self.filter_price_range = PriceRangeFilter::All;
        self.filter_dietary = DietaryFilter::All;
        self.filter_high_protein = false;
        self.filter_low_calorie = false;
        self.filter_certified = false;
        self.filter_discount_20 = false;
        self.filter_top_rated = false;
        self.filter_selected_only = false;
        self.filter_origin_region = None;
        self.active_strip_menu = None;
        self.filter_dirty = true;
    }

    pub fn is_ai_selected(&self, id: &str) -> bool {
        self.ai_selected_product_ids.contains(&id)
    }

    pub fn toggle_ai_select(&mut self, id: &'static str) {
        if let Some(pos) = self.ai_selected_product_ids.iter().position(|x| *x == id) {
            self.ai_selected_product_ids.remove(pos);
        } else {
            self.ai_selected_product_ids.push(id);
        }
        if self.filter_selected_only {
            self.filter_dirty = true;
        }
    }

    /// Cached filter + sort result used by the virtualized 3,000-item home feed (0 scans on steady frames).
    pub fn filtered_products_cached(&mut self) -> Vec<&'static Product> {
        let norm_q = self.search_query.trim().to_ascii_lowercase();
        if self.filter_dirty || self.cached_filter_key.0 != self.data.selected_category || self.cached_filter_key.1 != norm_q {
            let mut list = self.filtered_products();
            let has_extra = self.active_filter_count() > 0;
            if has_extra {
                let db = crate::ai_db::global_db();
                list.retain(|p| {
                    let Some(rec) = db.get(p.id) else {
                        return true;
                    };
                    if let Some(ref ty) = self.filter_item_type {
                        if rec.item_type != *ty { return false; }
                    }
                    if !self.filter_price_range.matches(rec.price) { return false; }
                    match self.filter_dietary {
                        DietaryFilter::All => {}
                        DietaryFilter::Veg => if !rec.is_veg { return false; }
                        DietaryFilter::NonVeg => if rec.is_veg { return false; }
                    }
                    if self.filter_high_protein && rec.protein_100g < 15.0 && rec.protein_pack < 20.0 { return false; }
                    if self.filter_low_calorie && rec.calories_100g > 220 { return false; }
                    if self.filter_certified && rec.certification.is_empty() { return false; }
                    if self.filter_discount_20 && rec.discount_pct < 15 { return false; }
                    if self.filter_top_rated && rec.rating < 4.6 { return false; }
                    if self.filter_selected_only && !self.ai_selected_product_ids.contains(&p.id) { return false; }
                    if let Some(ref reg) = self.filter_origin_region {
                        if rec.origin_region != *reg { return false; }
                    }
                    true
                });

                match self.catalog_sort {
                    CatalogSort::Relevance => {}
                    CatalogSort::PriceLowHigh => list.sort_by_key(|p| p.discounted_price()),
                    CatalogSort::PriceHighLow => list.sort_by_key(|p| std::cmp::Reverse(p.discounted_price())),
                    CatalogSort::ProteinHighLow => list.sort_by(|a, b| {
                        let pa = db.get(a.id).map(|r| r.protein_pack).unwrap_or(0.0);
                        let pb = db.get(b.id).map(|r| r.protein_pack).unwrap_or(0.0);
                        pb.total_cmp(&pa)
                    }),
                    CatalogSort::CaloriesLowHigh => list.sort_by_key(|p| db.get(p.id).map(|r| r.calories_pack).unwrap_or(u32::MAX)),
                    CatalogSort::DiscountHighLow => list.sort_by_key(|p| std::cmp::Reverse(p.discount_percent())),
                    CatalogSort::RatingHighLow => list.sort_by(|a, b| {
                        let ra = db.get(a.id).map(|r| r.rating).unwrap_or(0.0);
                        let rb = db.get(b.id).map(|r| r.rating).unwrap_or(0.0);
                        rb.total_cmp(&ra)
                    }),
                    CatalogSort::NameAZ => list.sort_by(|a, b| a.name.cmp(b.name)),
                }
            }
            self.cached_filtered = list;
            self.cached_filter_key = (self.data.selected_category, norm_q);
            self.filter_dirty = false;
        }
        self.cached_filtered.clone()
    }

    pub fn place_order(&mut self) -> Result<String, &'static str> {
        if self.data.cart.is_empty() {
            return Err("Your cart is empty");
        }
        if self.data.delivery_location.trim().is_empty() {
            return Err("Please enter a delivery address");
        }
        if self.data.selected_payment == PaymentMethod::Card {
            validate_card(&self.card_number, &self.card_name, &self.card_expiry, &self.card_cvv)?;
        }
        let total = self.cart_subtotal() + DELIVERY_FEE;
        if self.data.selected_payment == PaymentMethod::Qwik && (total as i64) > self.data.qwik_balance {
            return Err("Insufficient Qwik Coin balance. Top up or pick another method.");
        }

        let now = now_secs();
        let order_id = format!("ORDER-{}", now_millis());
        let order = Order {
            id: order_id.clone(),
            timestamp_secs: now,
            date_label: date_from_secs(now),
            delivery_date_label: date_from_secs(now + (self.checkout_delivery_day_offset as u64) * 86_400),
            total,
            items: self.data.cart.clone(),
            payment_method: self.data.selected_payment,
            crypto_type: (self.data.selected_payment == PaymentMethod::Crypto)
                .then(|| self.data.selected_crypto.clone()),
            delivery_location: self.data.delivery_location.trim().to_owned(),
        };

        if self.data.selected_payment == PaymentMethod::Qwik {
            self.data.qwik_balance -= total as i64;
            let count = order.items.len();
            self.data.qwik_transactions.insert(
                0,
                QwikTransaction {
                    timestamp_secs: now,
                    date_label: order.date_label.clone(),
                    amount_delta: -(total as i64),
                    description: format!("Purchase: {count} {}", if count == 1 { "item" } else { "items" }),
                    wallet_address: order.delivery_location.clone(),
                },
            );
        }

        self.data.orders.insert(0, order);
        self.data.cart.clear();
        self.persist();
        Ok(order_id)
    }

    pub fn record_qwik_trade(&mut self, mode: TradeMode) -> Result<i64, &'static str> {
        let amt: i64 = self.trade_amount.trim().parse::<f64>().ok().filter(|v| *v > 0.0).map(|v| v.round() as i64).ok_or("Enter a valid positive amount")?;
        if mode == TradeMode::Buy && self.trade_method == "CARD" {
            validate_card(&self.card_number, &self.card_name, &self.card_expiry, &self.card_cvv)?;
        }
        if mode == TradeMode::Sell && amt > self.data.qwik_balance {
            return Err("Insufficient Qwik Coin balance");
        }
        if mode == TradeMode::Sell && self.trade_method == "BANK" && (self.bank_account.trim().is_empty() || self.bank_ifsc.trim().is_empty()) {
            return Err("Enter your bank account number and IFSC code");
        }
        let delta = if mode == TradeMode::Buy { amt } else { -amt };
        let now = now_secs();
        self.data.qwik_balance += delta;
        self.data.qwik_transactions.insert(
            0,
            QwikTransaction {
                timestamp_secs: now,
                date_label: date_from_secs(now),
                amount_delta: delta,
                description: if mode == TradeMode::Buy { "Qwik Received".to_owned() } else { "Qwik Sold".to_owned() },
                wallet_address: if mode == TradeMode::Buy { "Qwik Purchase".to_owned() } else { "Qwik Sale".to_owned() },
            },
        );
        self.persist();
        Ok(amt)
    }

    pub fn send_qwik(&mut self) -> Result<i64, &'static str> {
        if self.send_address.trim().len() < 3 {
            return Err("Enter a valid recipient wallet address");
        }
        let amt: i64 = self.send_amount.trim().parse::<f64>().ok().filter(|v| *v > 0.0).map(|v| v.round() as i64).ok_or("Enter a valid positive amount")?;
        if amt > self.data.qwik_balance {
            return Err("Insufficient balance");
        }
        let now = now_secs();
        self.data.qwik_balance -= amt;
        self.data.qwik_transactions.insert(
            0,
            QwikTransaction {
                timestamp_secs: now,
                date_label: date_from_secs(now),
                amount_delta: -amt,
                description: "Qwik Sent".to_owned(),
                wallet_address: self.send_address.trim().to_owned(),
            },
        );
        self.persist();
        Ok(amt)
    }

    pub fn run_verification_test(&mut self) {
        let seed = now_millis();
        let r1 = ((fnv1a_64(&format!("b{seed}")) % 1200) as f64) / 100.0 + 4.5; // 4.5..16.5ms
        let r2 = ((fnv1a_64(&format!("n{seed}")) % 200) as f64) / 100.0 + 0.4;  // 0.4..2.4ms
        let r3 = ((fnv1a_64(&format!("p{seed}")) % 250) as f64) / 100.0 + 0.5;  // 0.5..3.0ms
        let total = r1 + r2 + r3;
        let run = VerificationRun {
            total_ms: total,
            base_ms: r1,
            network_ms: r2,
            processing_ms: r3,
            success: total <= 20.0,
            time_label: time_from_secs(now_secs()),
        };
        self.verif_last_run = Some(run.clone());
        self.verif_history.insert(0, run);
        self.verif_history.truncate(100);
    }

    /// Deterministic seeded chart series (fixes JS bug where random data flickered on every render).
    pub fn graph_series(&self) -> Vec<(f64, u64)> {
        let count = match self.graph_period {
            GraphPeriod::H1 => 40,
            GraphPeriod::H24 => 48,
            GraphPeriod::D7 => 56,
            GraphPeriod::D30 | GraphPeriod::Y1 => 60,
        };
        let step = self.graph_period.step_secs();
        let now = now_secs();
        let phase = match self.graph_period {
            GraphPeriod::H1 => 0.0,
            GraphPeriod::H24 => 1.1,
            GraphPeriod::D7 => 2.4,
            GraphPeriod::D30 => 3.7,
            GraphPeriod::Y1 => 5.0,
        };
        (0..count)
            .map(|i| {
                let t = i as f64;
                let wave = (t * 0.34 + phase).sin() * 0.00007 + (t * 0.16 - phase).cos() * 0.00004;
                let val = if i == count - 1 {
                    self.qwik_value
                } else {
                    (1.0 + wave).clamp(0.99985, 1.00015)
                };
                (val, now.saturating_sub((count - i) as u64 * step))
            })
            .collect()
    }

    pub fn logout(&mut self) {
        crate::auth::clear_session();
        self.auth_session = None;
        self.auth_pending = None;
        self.login_password.clear();
        self.login_password_confirm.clear();
        self.auth_last_error.clear();
        self.data.account_email.clear();
        self.data.account_name = "sign in".to_owned();
        self.data.avatar_url = None;
        self.data.cart.clear();
        self.data.orders.clear();
        self.data.qwik_transactions.clear();
        self.data.selected_category = FilterCategory::FrequentlyPurchased;
        self.data.show_categories = true;
        self.persist();
        self.show_toast("Logged Out", "Session revoked and account details cleared.", false);
    }

    pub fn poll_auth(&mut self) {
        let Some(ref pending) = self.auth_pending else {
            return;
        };
        let Ok(outcome) = pending.rx.try_recv() else {
            return;
        };
        self.auth_pending = None;
        match outcome {
            crate::auth::AuthOutcome::SignedIn(sess) => {
                self.auth_limiter.record_success();
                crate::auth::save_limiter(&self.auth_limiter);
                crate::auth::save_session(&sess);
                self.auth_last_error.clear();
                self.data.account_email = sess.email.clone();
                if !sess.display_name.is_empty() {
                    self.data.account_name = sess.display_name.clone();
                } else if self.data.account_name == "sign in" || self.data.account_name == "Guest" {
                    self.data.account_name = sess.email.split('@').next().unwrap_or("Member").to_owned();
                }
                let verified = sess.email_verified;
                let email = sess.email.clone();
                self.auth_session = Some(sess);
                self.persist();
                if verified {
                    self.haptic(crate::platform::HapticEvent::Success);
                    self.show_toast_with_details(
                        "Signed In",
                        "",
                        false,
                        vec![
                            ("Email".to_owned(), email),
                            ("Status".to_owned(), "Verified".to_owned()),
                        ],
                    );
                    self.overlay = Overlay::None;
                    self.overlay_stack.clear();
                } else {
                    self.login_step = LoginStep::VerifyEmail;
                    self.show_toast("Verify Email", "Check your inbox to verify your email address.", false);
                }
            }
            crate::auth::AuthOutcome::SignedUp { session, verification_sent } => {
                self.auth_limiter.record_success();
                crate::auth::save_limiter(&self.auth_limiter);
                crate::auth::save_session(&session);
                self.auth_last_error.clear();
                self.data.account_email = session.email.clone();
                if !session.display_name.is_empty() {
                    self.data.account_name = session.display_name.clone();
                }
                let email = session.email.clone();
                self.auth_session = Some(session);
                self.persist();
                self.login_step = LoginStep::VerifyEmail;
                self.haptic(crate::platform::HapticEvent::Success);
                let msg = if verification_sent {
                    format!("Verification link sent to {email}.")
                } else {
                    "Account created. Tap Resend to send verification email.".to_owned()
                };
                self.show_toast("Account Created", msg, false);
            }
            crate::auth::AuthOutcome::VerificationSent(email) => {
                self.auth_last_error.clear();
                self.haptic(crate::platform::HapticEvent::Success);
                self.show_toast("Verification Sent", format!("Check inbox at {email}."), false);
            }
            crate::auth::AuthOutcome::PasswordResetSent(email) => {
                self.auth_last_error.clear();
                self.haptic(crate::platform::HapticEvent::Success);
                self.show_toast("Reset Link Sent", format!("Password reset sent to {email}."), false);
            }
            crate::auth::AuthOutcome::AccountRefreshed(sess) => {
                let verified = sess.email_verified;
                let email = sess.email.clone();
                crate::auth::save_session(&sess);
                self.auth_session = Some(sess);
                if verified {
                    self.auth_last_error.clear();
                    self.haptic(crate::platform::HapticEvent::Success);
                    self.show_toast_with_details(
                        "Email Verified",
                        "",
                        false,
                        vec![("Account".to_owned(), email)],
                    );
                    if matches!(self.overlay, Overlay::EmailLogin) {
                        self.login_step = LoginStep::Setup;
                    }
                } else {
                    self.show_toast("Not Verified Yet", "Open the link in your email inbox, then check again.", true);
                }
            }
            crate::auth::AuthOutcome::ProfileSynced => {
                self.auth_last_error.clear();
                self.haptic(crate::platform::HapticEvent::Success);
                self.show_toast("Cloud Synced", "Verified profile & preferences saved to Firestore.", false);
            }
            crate::auth::AuthOutcome::Error { message, counts_as_failure } => {
                if counts_as_failure {
                    self.auth_limiter.record_failure(now_secs());
                    crate::auth::save_limiter(&self.auth_limiter);
                }
                self.auth_last_error = message.clone();
                self.haptic(crate::platform::HapticEvent::Error);
                self.show_toast("Auth Error", message, true);
            }
        }
    }

    pub fn sync_cloud_profile(&mut self) {
        let Some(sess) = self.auth_session.clone() else {
            return;
        };
        if !sess.email_verified {
            self.show_toast("Verify Email", "Verify your email before cloud syncing.", true);
            return;
        }
        let design = format!("{:?}", self.data.selected_design);
        let lang = format!("{:?}", self.data.selected_language);
        let anim = format!("{:?}", self.data.selected_animation);
        let haptic = format!("{:?}", self.data.haptic_strength);
        let design_s: &'static str = match design.as_str() {
            "Ai" => "Ai", "Space" => "Space", "Cyberpunk" => "Cyberpunk", "Forest" => "Forest",
            "Painting" => "Painting", "Premium" => "Premium", "Ocean" => "Ocean",
            "Desert" => "Desert", "Mountain" => "Mountain", _ => "Farm",
        };
        let lang_s: &'static str = match lang.as_str() {
            "Bonjio" => "Bonjio", "Vangla" => "Vangla", "Hindi" => "Hindi", "Tamil" => "Tamil",
            "Bangla" => "Bangla", "French" => "French", "German" => "German", "Russian" => "Russian",
            _ => "English",
        };
        let anim_s: &'static str = match anim.as_str() {
            "Aurora" => "Aurora", _ => "Default",
        };
        let haptic_s: &'static str = match haptic.as_str() {
            "Off" => "Off", "Light" => "Light", "Strong" => "Strong", _ => "Medium",
        };
        let prefs = crate::auth::VerifiedPrefsPayload {
            is_dark_theme: self.data.is_dark_theme,
            selected_design: design_s,
            selected_language: lang_s,
            selected_animation: anim_s,
            haptic_strength: haptic_s,
            sticky_product_bar: self.data.sticky_product_bar,
            scroll_speed: self.data.scroll_speed,
        };
        self.auth_pending = Some(crate::auth::spawn_sync_verified_profile(
            self.auth_config.clone(),
            sess,
            self.data.account_name.clone(),
            self.data.avatar_url.clone(),
            self.data.delivery_location.clone(),
            prefs,
        ));
    }

    pub fn build_agent_context(&self) -> crate::ai_agent::AgentAppContext {
        let db = crate::ai_db::global_db();
        let selected_summary = self
            .ai_selected_product_ids
            .iter()
            .filter_map(|id| db.get(id))
            .map(|r| format!("{} ({}, {}, {}, {:.1}g protein)", r.name, r.volume, if r.is_veg { "Veg" } else { "Non-Veg" }, crate::formatters::format_inr(r.price), r.protein_pack))
            .collect::<Vec<_>>()
            .join("; ");
        crate::ai_agent::AgentAppContext {
            selected_ids: self.ai_selected_product_ids.iter().map(|s| (*s).to_owned()).collect(),
            cart_items_count: self.cart_total_qty(),
            cart_subtotal_inr: self.cart_subtotal(),
            is_dark: self.data.is_dark_theme,
            design_name: format!("{:?}", self.data.selected_design),
            ui_style_name: format!("{:?}", self.data.selected_ui),
            layout_name: self.data.layout_mode.label().to_owned(),
            card_veg_non_veg: self.data.card_config.show_veg_non_veg,
            card_volume: self.data.card_config.show_volume,
            selected_summary,
        }
    }

    pub fn submit_agent_prompt(&mut self, raw: String) {
        let prompt = raw.trim().to_owned();
        if prompt.is_empty() {
            return;
        }
        let think_harder = self.ai_think_harder;
        self.ai_think_harder = false;
        self.ai_chat.push(crate::ai_agent::AgentChatMessage {
            is_user: true,
            text: prompt.clone(),
            traces: Vec::new(),
            product_chips: Vec::new(),
            undo: None,
            undone: false,
            engine_label: None,
            can_think_harder: false,
        });
        self.ai_last_prompt = prompt.clone();
        self.ai_input.clear();
        let ctx = self.build_agent_context();

        if think_harder || self.ai_config.is_live_llm() {
            self.ai_pending = Some(crate::ai_agent::spawn_llm_agent_with_mode(
                self.ai_config.clone(),
                prompt,
                ctx,
                think_harder,
            ));
        } else {
            let calls = crate::ai_agent::plan_local_agent(&prompt, &ctx);
            self.execute_agent_calls_meta(calls, String::new(), Some("On-device".to_owned()), true);
        }
    }

    pub fn retry_prompt_think_harder(&mut self, prompt: String) {
        let p = prompt.trim().to_owned();
        if p.is_empty() {
            return;
        }
        if !self.ai_config.has_openrouter_key() {
            self.haptic(crate::platform::HapticEvent::Light);
            self.show_toast("Mistral 5 Nano Unavailable", "This build uses offline fallback; rebuild with QUAKE_OPENROUTER_API_KEY.", true);
            return;
        }
        self.ai_last_prompt = p.clone();
        let ctx = self.build_agent_context();
        self.ai_pending = Some(crate::ai_agent::spawn_llm_agent_with_mode(
            self.ai_config.clone(),
            p,
            ctx,
            true,
        ));
    }

    pub fn submit_smart_search(&mut self, raw: String) {
        let q = raw.trim().to_owned();
        if q.is_empty() {
            return;
        }
        self.smart_search_badge = None;
        if self.ai_config.has_koa_key() {
            self.smart_search_pending = Some(crate::ai_agent::spawn_smart_search(self.ai_config.clone(), q));
        } else {
            let out = crate::ai_agent::parse_local_smart_search(&q);
            self.apply_smart_search_outcome(out);
        }
    }

    fn apply_smart_search_outcome(&mut self, out: crate::ai_agent::SmartSearchOutcome) {
        let fp = out.patch;
        if fp.reset_all {
            self.clear_catalog_filters();
        }
        if let Some(q) = fp.search_query {
            self.search_query = q;
        }
        if let Some(s) = fp.sort {
            self.catalog_sort = s;
        }
        if let Some(t) = fp.item_type {
            self.filter_item_type = t;
        }
        if let Some(p) = fp.price_range {
            self.filter_price_range = p;
        }
        if let Some(d) = fp.dietary {
            self.filter_dietary = d;
        }
        if let Some(v) = fp.high_protein_only {
            self.filter_high_protein = v;
        }
        if let Some(v) = fp.low_calorie_only {
            self.filter_low_calorie = v;
        }
        if let Some(v) = fp.certified_only {
            self.filter_certified = v;
        }
        if let Some(v) = fp.discount_20_only {
            self.filter_discount_20 = v;
        }
        if let Some(v) = fp.top_rated_only {
            self.filter_top_rated = v;
        }
        if let Some(v) = fp.selected_only {
            self.filter_selected_only = v;
        }
        if let Some(o) = fp.origin_region {
            self.filter_origin_region = o;
        }
        self.mark_filters_dirty();
        self.smart_search_badge = Some(out.summary.clone());
        let count = self.filtered_products_cached().len();
        self.show_toast(out.summary, format!("{count} matching products"), false);
        self.haptic(crate::platform::HapticEvent::Success);
    }

    pub fn undo_agent_message(&mut self, idx: usize) {
        if let Some(msg) = self.ai_chat.get_mut(idx) {
            if !msg.undone {
                if let Some(snap) = msg.undo.clone() {
                    crate::ai_agent::restore_undo(&mut self.data, &snap);
                    msg.undone = true;
                    self.mark_filters_dirty();
                    self.persist();
                    self.haptic(crate::platform::HapticEvent::Light);
                }
            }
        }
    }

    pub fn execute_agent_calls(&mut self, calls: Vec<crate::ai_agent::AgentToolCall>, llm_prefix: String) {
        self.execute_agent_calls_meta(calls, llm_prefix, None, true);
    }

    pub fn execute_agent_calls_meta(
        &mut self,
        calls: Vec<crate::ai_agent::AgentToolCall>,
        llm_prefix: String,
        engine_label: Option<String>,
        can_think_harder: bool,
    ) {
        use crate::ai_agent::{
            AgentChatMessage, AgentProductChip, AgentScreenTarget, AgentToolCall, AgentToolTrace,
            apply_card_patch, format_bundle_reply, snapshot_undo,
        };
        let undo_snap = snapshot_undo(&self.data);
        let mut mutated = false;
        let mut traces: Vec<AgentToolTrace> = Vec::new();
        let mut chips: Vec<AgentProductChip> = Vec::new();
        let mut replies: Vec<String> = Vec::new();
        if !llm_prefix.trim().is_empty() {
            replies.push(llm_prefix.trim().to_owned());
        }

        let db = crate::ai_db::global_db();
        for call in calls {
            match call {
                AgentToolCall::SearchCatalog { keyword, item_type, veg_only, max_price, min_protein_pack, max_calories_pack, limit } => {
                    let results = db.search(
                        keyword.as_deref(),
                        item_type.as_deref(),
                        veg_only,
                        None,
                        max_price,
                        min_protein_pack,
                        max_calories_pack,
                        limit,
                    );
                    let args_s = format!(
                        "{}{}{}{}",
                        keyword.as_deref().unwrap_or("all"),
                        item_type.as_deref().map(|t| format!(", type={t}")).unwrap_or_default(),
                        max_price.map(|p| format!(", <={}", crate::formatters::format_inr(p))).unwrap_or_default(),
                        veg_only.map(|v| if v { ", veg" } else { ", non-veg" }).unwrap_or_default(),
                    );
                    traces.push(AgentToolTrace {
                        tool: "search_catalog".to_owned(),
                        args_summary: args_s,
                        result_summary: format!("{} matches", results.len()),
                        ok: !results.is_empty(),
                    });
                    if results.is_empty() {
                        replies.push("No matching products found in the cached 3,000-item catalog.".to_owned());
                    } else {
                        let mut lines = vec![format!("Top {} matches from cached catalog:", results.len())];
                        for r in results {
                            let d = if r.is_veg { "Veg" } else { "Non-Veg" };
                            lines.push(format!("• {} ({}, {}) — {} • {:.0}g protein", r.name, r.volume, d, crate::formatters::format_inr(r.price), r.protein_pack));
                            chips.push(AgentProductChip {
                                id: r.id.clone(),
                                name: r.name.clone(),
                                price: r.price,
                                subtitle: format!("{} • {:.0}g protein • {}", r.volume, r.protein_pack, d),
                            });
                        }
                        replies.push(lines.join("\n"));
                    }
                }
                AgentToolCall::BuildNutritionBundle { max_budget_inr, min_protein_g, max_calories, veg_only, item_type, keyword, auto_add_to_cart } => {
                    let bundle = db.build_nutrition_bundle(&crate::ai_db::BundleConstraint {
                        max_budget_inr,
                        min_protein_g,
                        max_calories,
                        veg_only,
                        item_type: item_type.clone(),
                        keyword,
                        max_distinct_items: 8,
                        allow_duplicates: true,
                    });
                    traces.push(AgentToolTrace {
                        tool: "build_nutrition_bundle".to_owned(),
                        args_summary: format!("budget={}, protein>={:.0}g{}", crate::formatters::format_inr(max_budget_inr), min_protein_g, veg_only.map(|v| if v { ", veg" } else { ", non-veg" }).unwrap_or("")),
                        result_summary: format!("{} items • {} • {:.1}g protein", bundle.items.iter().map(|(_, q)| *q).sum::<u32>(), crate::formatters::format_inr(bundle.total_cost_inr), bundle.total_protein_g),
                        ok: !bundle.items.is_empty(),
                    });
                    if auto_add_to_cart && !bundle.items.is_empty() {
                        let mut added_n = 0u32;
                        for (rec, qty) in &bundle.items {
                            if let Some(p) = find_product(&rec.id) {
                                if let Some(existing) = self.data.cart.iter_mut().find(|ci| ci.product_id == p.id) {
                                    existing.quantity += *qty;
                                } else {
                                    self.data.cart.push(CartItem::from_product(p, *qty));
                                }
                                added_n += *qty;
                            }
                        }
                        mutated = true;
                        traces.push(AgentToolTrace {
                            tool: "add_to_cart".to_owned(),
                            args_summary: format!("batch={} units", added_n),
                            result_summary: format!("Cart now {} ({})", self.cart_total_qty(), crate::formatters::format_inr(self.cart_subtotal())),
                            ok: true,
                        });
                    }
                    let (msg_text, b_chips) = format_bundle_reply(max_budget_inr, min_protein_g, auto_add_to_cart, &bundle);
                    chips.extend(b_chips);
                    replies.push(msg_text);
                }
                AgentToolCall::AddToCart { product_id, qty } => {
                    if let Some(p) = find_product(&product_id) {
                        let q = qty.max(1);
                        if let Some(ex) = self.data.cart.iter_mut().find(|ci| ci.product_id == p.id) {
                            ex.quantity += q;
                        } else {
                            self.data.cart.push(CartItem::from_product(p, q));
                        }
                        mutated = true;
                        traces.push(AgentToolTrace {
                            tool: "add_to_cart".to_owned(),
                            args_summary: format!("{} × {}", q, p.name),
                            result_summary: format!("Added ({})", crate::formatters::format_inr(p.discounted_price() * q)),
                            ok: true,
                        });
                        replies.push(format!("Added {}× {} to your cart.", q, p.name));
                    } else {
                        traces.push(AgentToolTrace { tool: "add_to_cart".to_owned(), args_summary: product_id, result_summary: "Product not found".to_owned(), ok: false });
                    }
                }
                AgentToolCall::AddSelectedToCart => {
                    let ids = self.ai_selected_product_ids.clone();
                    if ids.is_empty() {
                        replies.push("Tap Select on any product card first, then ask me to add it!".to_owned());
                    } else {
                        let mut added = 0u32;
                        for id in ids {
                            if let Some(p) = find_product(id) {
                                if let Some(ex) = self.data.cart.iter_mut().find(|ci| ci.product_id == p.id) {
                                    ex.quantity += 1;
                                } else {
                                    self.data.cart.push(CartItem::from_product(p, 1));
                                }
                                added += 1;
                            }
                        }
                        mutated = true;
                        traces.push(AgentToolTrace {
                            tool: "add_to_cart".to_owned(),
                            args_summary: format!("{added} selected"),
                            result_summary: format!("Cart subtotal {}", crate::formatters::format_inr(self.cart_subtotal())),
                            ok: true,
                        });
                        replies.push(format!("Added {} selected item(s) to your cart.", added));
                    }
                }
                AgentToolCall::RemoveFromCart { query } => {
                    let q = query.to_ascii_lowercase();
                    let before = self.data.cart.len();
                    self.data.cart.retain(|ci| !ci.name.to_ascii_lowercase().contains(&q) && ci.product_id.to_ascii_lowercase() != q);
                    let removed = before.saturating_sub(self.data.cart.len());
                    if removed > 0 { mutated = true; }
                    traces.push(AgentToolTrace {
                        tool: "remove_from_cart".to_owned(),
                        args_summary: query.clone(),
                        result_summary: format!("Removed {removed}"),
                        ok: removed > 0,
                    });
                    replies.push(if removed > 0 { format!("Removed {removed} matching item(s) from your cart.") } else { format!("Couldn't find \"{query}\" in your cart.") });
                }
                AgentToolCall::ClearCart => {
                    let n = self.cart_total_qty();
                    self.data.cart.clear();
                    mutated = true;
                    traces.push(AgentToolTrace { tool: "clear_cart".to_owned(), args_summary: format!("{n} items"), result_summary: "Cart cleared".to_owned(), ok: true });
                    replies.push(format!("Cleared {n} item(s) from your cart."));
                }
                AgentToolCall::GetCartSummary => {
                    let total_q = self.cart_total_qty();
                    let sub = self.cart_subtotal();
                    let total_p: f32 = self.data.cart.iter().filter_map(|ci| db.get(&ci.product_id).map(|r| r.protein_pack * ci.quantity as f32)).sum();
                    traces.push(AgentToolTrace {
                        tool: "get_cart_summary".to_owned(),
                        args_summary: "live".to_owned(),
                        result_summary: format!("{total_q} items • {}", crate::formatters::format_inr(sub)),
                        ok: true,
                    });
                    if self.data.cart.is_empty() {
                        replies.push("Your cart is currently empty.".to_owned());
                    } else {
                        let mut lines = vec![format!("Your cart ({total_q} items, {}, {:.1}g total protein):", crate::formatters::format_inr(sub), total_p)];
                        for ci in &self.data.cart {
                            lines.push(format!("• {}× {} ({}) — {}", ci.quantity, ci.name, ci.volume, crate::formatters::format_inr(ci.line_total())));
                        }
                        replies.push(lines.join("\n"));
                    }
                }
                AgentToolCall::ClearSelected => {
                    let n = self.ai_selected_product_ids.len();
                    self.ai_selected_product_ids.clear();
                    if self.filter_selected_only { self.filter_selected_only = false; self.mark_filters_dirty(); }
                    traces.push(AgentToolTrace { tool: "clear_selected".to_owned(), args_summary: format!("{n}"), result_summary: "Selection cleared".to_owned(), ok: true });
                    replies.push(format!("Cleared {n} selected product(s)."));
                }
                AgentToolCall::CompareSelected => {
                    let recs: Vec<_> = self.ai_selected_product_ids.iter().filter_map(|id| db.get(id)).collect();
                    traces.push(AgentToolTrace { tool: "compare_selected".to_owned(), args_summary: format!("{} items", recs.len()), result_summary: "Compared".to_owned(), ok: !recs.is_empty() });
                    if recs.is_empty() {
                        replies.push("Tap Select on 2+ product cards first so I can compare them side by side.".to_owned());
                    } else {
                        let mut lines = vec![format!("Comparing {} selected product(s):", recs.len())];
                        for r in recs {
                            lines.push(format!("• {} — {} ({}), {:.1}g protein, {} kcal, {}, {:.1}/5", r.name, crate::formatters::format_inr(r.price), r.volume, r.protein_pack, r.calories_pack, if r.is_veg { "Veg" } else { "Non-Veg" }, r.rating));
                            chips.push(AgentProductChip { id: r.id.clone(), name: r.name.clone(), price: r.price, subtitle: format!("{} • {:.1}g protein", r.volume, r.protein_pack) });
                        }
                        replies.push(lines.join("\n"));
                    }
                }
                AgentToolCall::DescribeSelected => {
                    let recs: Vec<_> = self.ai_selected_product_ids.iter().filter_map(|id| db.get(id)).collect();
                    if recs.is_empty() {
                        replies.push("No product selected yet — tap Select on any card!".to_owned());
                    } else {
                        let mut lines = Vec::new();
                        for r in recs {
                            lines.push(format!(
                                "{} ({}, {})\n  Price: {} (MRP {}) • {}\n  Nutrition/pack: {:.1}g protein, {} kcal, {:.1}g carbs, {:.1}g fat\n  Origin: {} • Cert: {} • Shelf: {}d",
                                r.name, r.item_type, if r.is_veg { "Veg" } else { "Non-Veg" },
                                crate::formatters::format_inr(r.price), crate::formatters::format_inr(r.mrp), r.volume,
                                r.protein_pack, r.calories_pack, r.carbs_pack, r.fat_pack,
                                r.origin, r.certification, r.freshness_days
                            ));
                            chips.push(AgentProductChip { id: r.id.clone(), name: r.name.clone(), price: r.price, subtitle: format!("{} • {}", r.volume, if r.is_veg { "Veg" } else { "Non-Veg" }) });
                        }
                        traces.push(AgentToolTrace { tool: "describe_selected".to_owned(), args_summary: "cached DB".to_owned(), result_summary: "Loaded full macros & specs".to_owned(), ok: true });
                        replies.push(lines.join("\n\n"));
                    }
                }
                AgentToolCall::UpdateCardConfig(patch) => {
                    let changes = apply_card_patch(&mut self.data.card_config, &patch);
                    mutated = true;
                    let summary = if changes.is_empty() { "No change".to_owned() } else { changes.join(", ") };
                    traces.push(AgentToolTrace { tool: "update_card_config".to_owned(), args_summary: summary.clone(), result_summary: format!("{} fields active", self.data.card_config.enabled_count()), ok: true });
                    replies.push(format!("Updated product cards: {summary}."));
                }
                AgentToolCall::UpdateThemeSettings(tp) => {
                    let mut parts = Vec::new();
                    if let Some(d) = tp.is_dark_theme {
                        self.data.is_dark_theme = d;
                        parts.push(if d { "Dark Mode" } else { "Light Mode" }.to_owned());
                    }
                    if let Some(des) = tp.selected_design {
                        self.data.selected_design = des;
                        parts.push(format!("{:?} theme", des));
                    }
                    if let Some(anim) = tp.selected_animation {
                        self.data.selected_animation = anim;
                        parts.push(format!("{:?} animations", anim));
                    }
                    if let Some(sb) = tp.sticky_product_bar {
                        self.data.sticky_product_bar = sb;
                        parts.push(format!("Sticky bar {}", if sb { "ON" } else { "OFF" }));
                    }
                    if let Some(cb) = tp.collapse_banner_on_scroll {
                        self.data.collapse_banner_on_scroll = cb;
                        parts.push(format!("Banner collapse {}", if cb { "ON" } else { "OFF" }));
                    }
                    if let Some(ap) = tp.show_ai_pill {
                        self.data.show_ai_pill = ap;
                        parts.push(format!("AI pill {}", if ap { "ON" } else { "OFF" }));
                    }
                    if let Some(sp) = tp.scroll_speed {
                        self.data.scroll_speed = sp.clamp(0.5, 4.0);
                        parts.push(format!("Scroll {:.1}×", self.data.scroll_speed));
                    }
                    if let Some(lang) = tp.language {
                        self.data.selected_language = lang;
                        self.mark_filters_dirty();
                        parts.push(format!("Language {}", lang.label()));
                    }
                    mutated = true;
                    let s = parts.join(", ");
                    traces.push(AgentToolTrace { tool: "update_theme_settings".to_owned(), args_summary: s.clone(), result_summary: "Applied".to_owned(), ok: true });
                    replies.push(format!("Switched: {s}."));
                }
                AgentToolCall::UpdateLayout(lp) => {
                    let mut parts = Vec::new();
                    if let Some(u) = lp.ui_style {
                        self.data.selected_ui = u;
                        if u == UiStyle::Pro && self.data.layout_mode == ProductLayoutMode::SingleList && lp.layout_mode.is_none() {
                            self.data.layout_mode = ProductLayoutMode::Grid2;
                        }
                        parts.push(format!("{:?} UI", u));
                    }
                    if let Some(m) = lp.layout_mode {
                        self.data.layout_mode = m;
                        parts.push(m.label().to_owned());
                    }
                    if let Some(en) = lp.strip_enabled {
                        self.data.strip_config.enabled = en;
                        parts.push(format!("Category strip {}", if en { "ON" } else { "OFF" }));
                    }
                    if let Some(ex) = lp.extra_strip_selectors {
                        self.data.strip_config.show_high_protein = ex;
                        self.data.strip_config.show_low_calorie = ex;
                        self.data.strip_config.show_certified = ex;
                        self.data.strip_config.show_discount_filter = ex;
                        self.data.strip_config.show_top_rated = ex;
                        self.data.strip_config.show_origin_filter = ex;
                        parts.push(if ex { "All Pro strip selectors ON".to_owned() } else { "Extra strip selectors OFF".to_owned() });
                    }
                    mutated = true;
                    let s = parts.join(", ");
                    traces.push(AgentToolTrace { tool: "update_layout".to_owned(), args_summary: s.clone(), result_summary: "Applied".to_owned(), ok: true });
                    replies.push(format!("Layout updated: {s}."));
                }
                AgentToolCall::SetCatalogFilters(fp) => {
                    if fp.reset_all { self.clear_catalog_filters(); }
                    if let Some(q) = fp.search_query { self.search_query = q; }
                    if let Some(s) = fp.sort { self.catalog_sort = s; }
                    if let Some(t) = fp.item_type { self.filter_item_type = t; }
                    if let Some(p) = fp.price_range { self.filter_price_range = p; }
                    if let Some(d) = fp.dietary { self.filter_dietary = d; }
                    if let Some(v) = fp.high_protein_only { self.filter_high_protein = v; }
                    if let Some(v) = fp.low_calorie_only { self.filter_low_calorie = v; }
                    if let Some(v) = fp.certified_only { self.filter_certified = v; }
                    if let Some(v) = fp.discount_20_only { self.filter_discount_20 = v; }
                    if let Some(v) = fp.top_rated_only { self.filter_top_rated = v; }
                    if let Some(v) = fp.selected_only { self.filter_selected_only = v; }
                    if let Some(o) = fp.origin_region { self.filter_origin_region = o; }
                    self.mark_filters_dirty();
                    let count = self.filtered_products_cached().len();
                    traces.push(AgentToolTrace { tool: "set_catalog_filters".to_owned(), args_summary: format!("{} active", self.active_filter_count()), result_summary: format!("{count} products shown"), ok: true });
                    replies.push(format!("Updated catalog filters — showing {count} matching products."));
                }
                AgentToolCall::OpenScreen(target) => {
                    let lbl = match target {
                        AgentScreenTarget::Home => { self.overlay = Overlay::None; self.active_tab = AppTab::Home; "Home" }
                        AgentScreenTarget::Cart => { self.open_overlay(Overlay::Cart); "Cart" }
                        AgentScreenTarget::Checkout => { self.open_overlay(Overlay::Checkout); "Checkout" }
                        AgentScreenTarget::Profile => { self.open_overlay(Overlay::Profile(ProfileTab::Account)); "Profile" }
                        AgentScreenTarget::Themes => { self.open_overlay(Overlay::ThemeOptions); "Themes" }
                        AgentScreenTarget::CardCustomisation => { self.open_overlay(Overlay::CardCustomisation); "Card Customisation" }
                        AgentScreenTarget::ProCustomisations => { self.open_overlay(Overlay::ProCustomisations); "Pro Customisations" }
                        AgentScreenTarget::ProductDetails(id) => {
                            if let Some(p) = find_product(&id) { self.open_overlay(Overlay::ProductDetails(p.id)); }
                            "Product Details"
                        }
                        AgentScreenTarget::Qwik => { self.overlay = Overlay::None; self.active_tab = AppTab::Qwik; "Qwik Wallet" }
                        AgentScreenTarget::QuakePlus => { self.overlay = Overlay::None; self.active_tab = AppTab::QuakePlus; "Quake+" }
                    };
                    self.ai_pill_expanded = false;
                    traces.push(AgentToolTrace { tool: "open_screen".to_owned(), args_summary: lbl.to_owned(), result_summary: "Navigated".to_owned(), ok: true });
                    replies.push(format!("Opened {lbl}."));
                }
                AgentToolCall::GetAppState => {
                    traces.push(AgentToolTrace { tool: "get_app_state".to_owned(), args_summary: "live".to_owned(), result_summary: "OK".to_owned(), ok: true });
                    replies.push(format!(
                        "QuakeTEST AI Agent ready!\n• Cached DB: {}\n• Theme: {:?} ({}) • UI: {:?} ({})\n• Cards: {} fields on (Volume: {}, Veg/Non-Veg: {})\n• Cart: {} items ({}) • Selected: {}\nTry:\n• \"Food under 70,000 with more than 300gm protein\"\n• \"Show veg or non veg on cards\"\n• \"Switch me to dark mode and paint theme\"",
                        db.compact_stats_summary(),
                        self.data.selected_design,
                        if self.data.is_dark_theme { "Dark" } else { "Light" },
                        self.data.selected_ui,
                        self.data.layout_mode.label(),
                        self.data.card_config.enabled_count(),
                        if self.data.card_config.show_volume { "ON" } else { "OFF" },
                        if self.data.card_config.show_veg_non_veg { "ON" } else { "OFF" },
                        self.cart_total_qty(),
                        crate::formatters::format_inr(self.cart_subtotal()),
                        self.ai_selected_product_ids.len(),
                    ));
                }
            }
        }

        if mutated {
            self.persist();
            self.haptic(crate::platform::HapticEvent::Success);
        }
        let text = if replies.is_empty() {
            "Done — applied your request.".to_owned()
        } else {
            replies.join("\n\n")
        };
        self.ai_chat.push(AgentChatMessage {
            is_user: false,
            text,
            traces,
            product_chips: chips,
            undo: mutated.then_some(undo_snap),
            undone: false,
            engine_label,
            can_think_harder,
        });
    }

    pub fn poll_ai_agent(&mut self) {
        let Some(ref pending) = self.ai_pending else {
            return;
        };
        match pending.rx.try_recv() {
            Ok(outcome) => {
                self.ai_pending = None;
                match outcome {
                    crate::ai_agent::AgentLlmOutcome::Done { reply_text, tool_calls, engine_label, can_think_harder } => {
                        if tool_calls.is_empty() {
                            if reply_text.trim().is_empty() {
                                let ctx = self.build_agent_context();
                                let calls = crate::ai_agent::plan_local_agent(&self.ai_last_prompt, &ctx);
                                self.execute_agent_calls_meta(calls, String::new(), Some(engine_label), can_think_harder);
                            } else {
                                self.ai_chat.push(crate::ai_agent::AgentChatMessage {
                                    is_user: false,
                                    text: reply_text,
                                    traces: Vec::new(),
                                    product_chips: Vec::new(),
                                    undo: None,
                                    undone: false,
                                    engine_label: Some(engine_label),
                                    can_think_harder,
                                });
                            }
                        } else {
                            self.execute_agent_calls_meta(tool_calls, reply_text, Some(engine_label), can_think_harder);
                        }
                    }
                    crate::ai_agent::AgentLlmOutcome::FallbackLocal { reason } => {
                        let ctx = self.build_agent_context();
                        let calls = crate::ai_agent::plan_local_agent(&self.ai_last_prompt, &ctx);
                        self.execute_agent_calls_meta(calls, format!("(Offline fallback — {reason})"), Some("On-device".to_owned()), true);
                    }
                }
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.ai_pending = None;
                let ctx = self.build_agent_context();
                let calls = crate::ai_agent::plan_local_agent(&self.ai_last_prompt, &ctx);
                self.execute_agent_calls_meta(calls, String::new(), Some("On-device".to_owned()), true);
            }
        }
    }

    pub fn poll_smart_search(&mut self) {
        let Some(ref pending) = self.smart_search_pending else {
            return;
        };
        match pending.rx.try_recv() {
            Ok(out) => {
                self.smart_search_pending = None;
                self.apply_smart_search_outcome(out);
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                let q = pending.query.clone();
                self.smart_search_pending = None;
                let out = crate::ai_agent::parse_local_smart_search(&q);
                self.apply_smart_search_outcome(out);
            }
        }
    }

    pub fn tick_timers(&mut self) {
        self.poll_auth();
        self.poll_ai_agent();
        self.poll_smart_search();
        if self.last_tick_at.elapsed().as_secs() >= 60 {
            self.last_tick_at = Instant::now();
            let roll = now_millis() % 10;
            if roll < 6 {
                self.qwik_change_pct = 0.0;
                self.qwik_value = 1.0;
            } else if roll < 8 {
                self.qwik_change_pct = 0.1;
                self.qwik_value = 1.001;
            } else {
                self.qwik_change_pct = -0.1;
                self.qwik_value = 0.999;
            }
        }
        if let Some(started) = self.net_test_running_since {
            if started.elapsed().as_secs_f32() >= 1.8 {
                self.net_test_running_since = None;
                self.net_test_result = Some((now_millis() % 10) != 0);
            }
        }
        if let Some(ref banner) = self.success {
            if banner.started_at.elapsed().as_secs_f32() >= 1.8 {
                let close = banner.auto_close_overlay;
                self.success = None;
                if close {
                    self.close_overlay();
                }
            }
        }
        if let Some(ref toast) = self.toast {
            if !toast.expanded && toast.created_at.elapsed().as_secs_f32() >= 3.0 {
                self.toast = None;
            }
        }
    }
}
