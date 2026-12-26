use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Category {
    Premium,
    NewCollection,
    Casual,
    Daily,
}

impl Category {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Premium => "Premium",
            Self::NewCollection => "New Collection",
            Self::Casual => "Casual",
            Self::Daily => "Daily",
        }
    }

    pub const fn discount_rate(self) -> f32 {
        match self {
            Self::Casual => 0.15,
            Self::Daily => 0.08,
            Self::Premium | Self::NewCollection => 0.0,
        }
    }

    pub const fn expiry_days(self) -> i64 {
        match self {
            Self::Premium => 30,
            Self::NewCollection => 25,
            Self::Casual | Self::Daily => 20,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum FilterCategory {
    #[default]
    FrequentlyPurchased,
    NewCollection,
    Premium,
    Casual,
    Daily,
    All,
}

impl FilterCategory {
    pub const ALL: [Self; 6] = [
        Self::FrequentlyPurchased,
        Self::NewCollection,
        Self::Premium,
        Self::Casual,
        Self::Daily,
        Self::All,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::FrequentlyPurchased => "Frequently Purchased",
            Self::NewCollection => "New Collection",
            Self::Premium => "Premium",
            Self::Casual => "Casual",
            Self::Daily => "Daily",
            Self::All => "All",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Product {
    pub id: &'static str,
    pub name: &'static str,
    pub volume: &'static str,
    pub price: u32,
    pub category: Category,
    pub image_query: &'static str,
    pub description: &'static str,
    pub origin: &'static str,
    pub storage: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct GalleryShot {
    pub label: &'static str,
    pub zoom: f32,
    pub fx: f32,
    pub fy: f32,
    pub brightness: f32,
    pub warm_tint: i8,
}

impl Product {
    /// Single source of truth for discounted pricing across cards, details, cart & checkout.
    /// Fixes the JS bug where ProductDetailsScreen charged full price on Casual/Daily items.
    pub fn discounted_price(&self) -> u32 {
        let rate = self.category.discount_rate();
        if rate > 0.0 {
            ((self.price as f32) * (1.0 - rate)).round() as u32
        } else {
            self.price
        }
    }

    pub fn discount_percent(&self) -> u32 {
        (self.category.discount_rate() * 100.0).round() as u32
    }

    /// 4 deterministic, continuous studio camera shots derived from the same verified photo so
    /// the product never switches to a different-looking item across gallery slides.
    pub fn gallery_shots(&self) -> [GalleryShot; 4] {
        let mut h: u32 = 2_166_136_261;
        for b in self.id.bytes() {
            h ^= b as u32;
            h = h.wrapping_mul(16_777_619);
        }
        let jx = ((h & 0xFF) as f32 / 255.0 - 0.5) * 0.10;
        let jy = (((h >> 8) & 0xFF) as f32 / 255.0 - 0.5) * 0.10;
        [
            GalleryShot {
                label: "Hero",
                zoom: 1.00,
                fx: 0.50,
                fy: 0.50,
                brightness: 1.00,
                warm_tint: 0,
            },
            GalleryShot {
                label: "Macro",
                zoom: 1.88,
                fx: (0.50 + jx).clamp(0.40, 0.60),
                fy: (0.48 + jy).clamp(0.38, 0.58),
                brightness: 1.04,
                warm_tint: 6,
            },
            GalleryShot {
                label: "Detail L",
                zoom: 1.46,
                fx: (0.29 + jx * 0.5).clamp(0.22, 0.36),
                fy: (0.48 - jy * 0.6).clamp(0.36, 0.60),
                brightness: 0.98,
                warm_tint: -5,
            },
            GalleryShot {
                label: "Detail R",
                zoom: 1.52,
                fx: (0.71 - jx * 0.5).clamp(0.64, 0.78),
                fy: (0.52 + jy * 0.6).clamp(0.38, 0.64),
                brightness: 1.02,
                warm_tint: 8,
            },
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CartItem {
    pub product_id: String,
    pub name: String,
    pub volume: String,
    pub unit_price: u32,
    pub original_price: u32,
    pub category: Category,
    pub image_query: String,
    pub origin: String,
    pub quantity: u32,
}

impl CartItem {
    pub fn from_product(p: &Product, quantity: u32) -> Self {
        Self {
            product_id: p.id.to_owned(),
            name: p.name.to_owned(),
            volume: p.volume.to_owned(),
            unit_price: p.discounted_price(),
            original_price: p.price,
            category: p.category,
            image_query: p.image_query.to_owned(),
            origin: p.origin.to_owned(),
            quantity: quantity.max(1),
        }
    }

    pub fn line_total(&self) -> u32 {
        self.unit_price.saturating_mul(self.quantity)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PaymentMethod {
    #[default]
    Card,
    Qwik,
    Upi,
    Crypto,
    Cod,
}

impl PaymentMethod {
    pub const ALL: [Self; 5] = [Self::Card, Self::Qwik, Self::Upi, Self::Crypto, Self::Cod];

    pub const fn code(self) -> &'static str {
        match self {
            Self::Card => "CARD",
            Self::Qwik => "QWIK",
            Self::Upi => "UPI",
            Self::Crypto => "CRYPTO",
            Self::Cod => "COD",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Card => "Credit / Debit Card",
            Self::Qwik => "Qwik Coin",
            Self::Upi => "UPI / Net Banking",
            Self::Crypto => "Cryptocurrency",
            Self::Cod => "Cash on Delivery",
        }
    }

    pub const fn subtitle(self) -> &'static str {
        match self {
            Self::Card => "Fast & Secure",
            Self::Qwik => "Instant Settlement",
            Self::Upi => "Fast & Secure",
            Self::Crypto => "Multiple Currencies",
            Self::Cod => "Pay on Delivery",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    pub id: String,
    pub timestamp_secs: u64,
    pub date_label: String,
    pub delivery_date_label: String,
    pub total: u32,
    pub items: Vec<CartItem>,
    pub payment_method: PaymentMethod,
    pub crypto_type: Option<String>,
    pub delivery_location: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QwikTransaction {
    pub timestamp_secs: u64,
    pub date_label: String,
    pub amount_delta: i64,
    pub description: String,
    pub wallet_address: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AppTab {
    #[default]
    Home,
    QuakePlus,
    Qwik,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum DesignId {
    Ai,
    #[default]
    Farm,
    Space,
    Cyberpunk,
    Forest,
    Painting,
    Premium,
    Ocean,
    Desert,
    Mountain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum UiStyle {
    #[default]
    Clean,
    Pro,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AnimationStyle {
    #[default]
    Default,
    Aurora,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Language {
    #[default]
    English,
    Bonjio,
    Vangla,
    Hindi,
    Tamil,
    Bangla,
    French,
    German,
    Russian,
}

impl Language {
    /// Full-system tier (top box): changes everything including headings, buttons, tabs, settings, and catalog text.
    pub const SYSTEM_TIER: [Self; 3] = [Self::English, Self::Bonjio, Self::Vangla];

    /// Standard translation tier (bottom box): translates core content & shopping copy while keeping system chrome in English.
    pub const STANDARD_TIER: [Self; 6] = [
        Self::Hindi,
        Self::Tamil,
        Self::Bangla,
        Self::French,
        Self::German,
        Self::Russian,
    ];

    pub const ALL: [Self; 9] = [
        Self::English,
        Self::Bonjio,
        Self::Vangla,
        Self::Hindi,
        Self::Tamil,
        Self::Bangla,
        Self::French,
        Self::German,
        Self::Russian,
    ];

    pub const fn is_system_tier(self) -> bool {
        matches!(self, Self::English | Self::Bonjio | Self::Vangla)
    }

    pub const fn has_translation_pack(self) -> bool {
        let _ = self;
        true
    }

    pub const fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Bonjio => "bnj",
            Self::Vangla => "vng",
            Self::Hindi => "hi",
            Self::Tamil => "ta",
            Self::Bangla => "bn",
            Self::French => "fr",
            Self::German => "de",
            Self::Russian => "ru",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Bonjio => "বঞ্জিও",
            Self::Vangla => "Vangla",
            Self::Hindi => "हिंदी",
            Self::Tamil => "தமிழ்",
            Self::Bangla => "বাংলা",
            Self::French => "Français",
            Self::German => "Deutsch",
            Self::Russian => "Русский",
        }
    }

    pub const fn region(self) -> &'static str {
        match self {
            Self::English => "English (US) • Full System",
            Self::Bonjio => "বঞ্জিও • Full System",
            Self::Vangla => "Vangla • Full System",
            Self::Hindi => "हिंदी (भारत)",
            Self::Tamil => "தமிழ் (இந்தியா)",
            Self::Bangla => "বাংলা (বাংলাদেশ / ভারত)",
            Self::French => "Français (France)",
            Self::German => "Deutsch (Deutschland)",
            Self::Russian => "Русский (Россия)",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiThemeConfig {
    pub prompt: String,
    pub image_url: String,
    pub color_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationSettings {
    pub orders: bool,
    pub qwik_balance: bool,
    pub promotions: bool,
    pub new_products: bool,
    pub price_alerts: bool,
    pub stock_alerts: bool,
    pub delivery_updates: bool,
    /// Always locked true per app policy (fixes bug where JS let users disable it).
    pub security_alerts: bool,
    pub weekly_digest: bool,
    pub special_offers: bool,
}

impl Default for NotificationSettings {
    fn default() -> Self {
        Self {
            orders: true,
            qwik_balance: true,
            promotions: false,
            new_products: false,
            price_alerts: false,
            stock_alerts: false,
            delivery_updates: false,
            security_alerts: true,
            weekly_digest: false,
            special_offers: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ProductLayoutMode {
    #[default]
    SingleList,
    Grid2,
    Grid3,
    Grid4,
    CompactHorizontal,
    TreeView,
}

impl ProductLayoutMode {
    pub const ALL: [Self; 6] = [
        Self::SingleList,
        Self::Grid2,
        Self::Grid3,
        Self::Grid4,
        Self::CompactHorizontal,
        Self::TreeView,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::SingleList => "1-Col Cards",
            Self::Grid2 => "2-Col Grid",
            Self::Grid3 => "3-Col Grid",
            Self::Grid4 => "4-Col Grid",
            Self::CompactHorizontal => "Compact Row",
            Self::TreeView => "Tree View",
        }
    }

    pub const fn subtitle(self) -> &'static str {
        match self {
            Self::SingleList => "Large hero photo per item",
            Self::Grid2 => "4 per screen • 14px gap",
            Self::Grid3 => "Dense 3-column shelf",
            Self::Grid4 => "Ultra-fast 4-column scan",
            Self::CompactHorizontal => "Left photo + readable row",
            Self::TreeView => "Category / Type / Product",
        }
    }

    pub const fn cols(self) -> usize {
        match self {
            Self::SingleList | Self::CompactHorizontal | Self::TreeView => 1,
            Self::Grid2 => 2,
            Self::Grid3 => 3,
            Self::Grid4 => 4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CardCornerStyle {
    #[default]
    Rounded,
    Soft,
    Sharp,
}

impl CardCornerStyle {
    pub const ALL: [Self; 3] = [Self::Rounded, Self::Soft, Self::Sharp];
    pub const fn label(self) -> &'static str {
        match self {
            Self::Rounded => "Rounded",
            Self::Soft => "Soft Pill",
            Self::Sharp => "Crisp",
        }
    }
    pub const fn radius(self) -> f32 {
        match self {
            Self::Rounded => 20.0,
            Self::Soft => 26.0,
            Self::Sharp => 8.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CardDensity {
    #[default]
    Comfortable,
    Balanced,
    Compact,
}

impl CardDensity {
    pub const ALL: [Self; 3] = [Self::Comfortable, Self::Balanced, Self::Compact];
    pub const fn label(self) -> &'static str {
        match self {
            Self::Comfortable => "Spacious",
            Self::Balanced => "Balanced",
            Self::Compact => "Compact",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CardCustomization {
    pub show_price: bool,
    pub show_mrp_strike: bool,
    pub show_discount_badge: bool,
    /// ON by default per QuakeTEST spec.
    pub show_volume: bool,
    pub show_unit_price: bool,
    /// OFF by default so toggling via Themes or AI Agent is immediately visible.
    pub show_veg_non_veg: bool,
    pub show_category_label: bool,
    pub show_item_type: bool,
    pub show_origin: bool,
    pub show_rating: bool,
    pub show_freshness: bool,
    pub show_protein: bool,
    pub show_calories: bool,
    pub show_certification: bool,
    pub show_description: bool,
    pub show_wishlist_btn: bool,
    pub show_add_btn: bool,
    pub show_select_btn: bool,
    pub show_ribbon: bool,
    pub show_stock_dot: bool,
    pub corner_style: CardCornerStyle,
    pub density: CardDensity,
}

impl Default for CardCustomization {
    fn default() -> Self {
        Self {
            show_price: true,
            show_mrp_strike: true,
            show_discount_badge: true,
            show_volume: true,
            show_unit_price: false,
            show_veg_non_veg: false,
            show_category_label: false,
            show_item_type: false,
            show_origin: false,
            show_rating: false,
            show_freshness: false,
            show_protein: false,
            show_calories: false,
            show_certification: false,
            show_description: false,
            show_wishlist_btn: true,
            show_add_btn: true,
            show_select_btn: true,
            show_ribbon: false,
            show_stock_dot: false,
            corner_style: CardCornerStyle::Rounded,
            density: CardDensity::Comfortable,
        }
    }
}

impl CardCustomization {
    pub fn enabled_count(&self) -> usize {
        [
            self.show_price,
            self.show_mrp_strike,
            self.show_discount_badge,
            self.show_volume,
            self.show_unit_price,
            self.show_veg_non_veg,
            self.show_category_label,
            self.show_item_type,
            self.show_origin,
            self.show_rating,
            self.show_freshness,
            self.show_protein,
            self.show_calories,
            self.show_certification,
            self.show_description,
            self.show_wishlist_btn,
            self.show_add_btn,
            self.show_select_btn,
            self.show_ribbon,
            self.show_stock_dot,
        ]
        .into_iter()
        .filter(|b| *b)
        .count()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CategoryStripConfig {
    pub enabled: bool,
    pub show_sort: bool,
    pub show_item_types: bool,
    pub show_price_ranges: bool,
    pub show_dietary: bool,
    // Extra Pro selectors & buttons
    pub show_high_protein: bool,
    pub show_low_calorie: bool,
    pub show_certified: bool,
    pub show_discount_filter: bool,
    pub show_top_rated: bool,
    pub show_selected_only: bool,
    pub show_origin_filter: bool,
    pub show_count_badge: bool,
    pub show_clear_btn: bool,
}

impl Default for CategoryStripConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            show_sort: true,
            show_item_types: true,
            show_price_ranges: true,
            show_dietary: true,
            show_high_protein: false,
            show_low_calorie: false,
            show_certified: false,
            show_discount_filter: false,
            show_top_rated: false,
            show_selected_only: true,
            show_origin_filter: false,
            show_count_badge: true,
            show_clear_btn: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CatalogSort {
    #[default]
    Relevance,
    PriceLowHigh,
    PriceHighLow,
    ProteinHighLow,
    CaloriesLowHigh,
    DiscountHighLow,
    RatingHighLow,
    NameAZ,
}

impl CatalogSort {
    pub const ALL: [Self; 8] = [
        Self::Relevance,
        Self::PriceLowHigh,
        Self::PriceHighLow,
        Self::ProteinHighLow,
        Self::CaloriesLowHigh,
        Self::DiscountHighLow,
        Self::RatingHighLow,
        Self::NameAZ,
    ];
    pub const fn label(self) -> &'static str {
        match self {
            Self::Relevance => "Featured",
            Self::PriceLowHigh => "Price: Low",
            Self::PriceHighLow => "Price: High",
            Self::ProteinHighLow => "Most Protein",
            Self::CaloriesLowHigh => "Lowest Cal",
            Self::DiscountHighLow => "Top Savings",
            Self::RatingHighLow => "Top Rated",
            Self::NameAZ => "Name A-Z",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PriceRangeFilter {
    #[default]
    All,
    Under500,
    Range500To2k,
    Range2kTo10k,
    Over10k,
}

impl PriceRangeFilter {
    pub const ALL: [Self; 5] = [
        Self::All,
        Self::Under500,
        Self::Range500To2k,
        Self::Range2kTo10k,
        Self::Over10k,
    ];
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "Any Price",
            Self::Under500 => "< ₹500",
            Self::Range500To2k => "₹500–2k",
            Self::Range2kTo10k => "₹2k–10k",
            Self::Over10k => "> ₹10k",
        }
    }
    pub fn matches(self, price: u32) -> bool {
        match self {
            Self::All => true,
            Self::Under500 => price < 500,
            Self::Range500To2k => (500..=2_000).contains(&price),
            Self::Range2kTo10k => (2_001..=10_000).contains(&price),
            Self::Over10k => price > 10_000,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum DietaryFilter {
    #[default]
    All,
    Veg,
    NonVeg,
}

impl DietaryFilter {
    pub const ALL: [Self; 3] = [Self::All, Self::Veg, Self::NonVeg];
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All Diet",
            Self::Veg => "Veg",
            Self::NonVeg => "Non-Veg",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedData {
    pub selected_design: DesignId,
    pub is_dark_theme: bool,
    pub ai_theme: Option<AiThemeConfig>,
    pub selected_language: Language,
    pub selected_ui: UiStyle,
    pub selected_animation: AnimationStyle,
    pub selected_category: FilterCategory,
    pub show_categories: bool,
    pub cart: Vec<CartItem>,
    pub wishlist_ids: Vec<String>,
    pub orders: Vec<Order>,
    pub qwik_transactions: Vec<QwikTransaction>,
    pub qwik_balance: i64,
    pub account_name: String,
    pub account_email: String,
    pub avatar_url: Option<String>,
    pub delivery_location: String,
    pub selected_payment: PaymentMethod,
    pub selected_crypto: String,
    pub notifications: NotificationSettings,
    pub device_id: String,
    #[serde(default)]
    pub haptic_strength: crate::platform::HapticStrength,
    #[serde(default)]
    pub aurora_config: crate::animations::AuroraConfig,
    #[serde(default = "default_true")]
    pub sticky_product_bar: bool,
    #[serde(default = "default_scroll_speed")]
    pub scroll_speed: f32,
    #[serde(default)]
    pub card_config: CardCustomization,
    #[serde(default)]
    pub layout_mode: ProductLayoutMode,
    #[serde(default)]
    pub strip_config: CategoryStripConfig,
    #[serde(default = "default_true")]
    pub collapse_banner_on_scroll: bool,
    #[serde(default = "default_true")]
    pub show_ai_pill: bool,
}

fn default_true() -> bool {
    true
}

fn default_scroll_speed() -> f32 {
    1.8
}

impl Default for PersistedData {
    fn default() -> Self {
        Self {
            selected_design: DesignId::Farm,
            is_dark_theme: true,
            ai_theme: None,
            selected_language: Language::English,
            selected_ui: UiStyle::Clean,
            selected_animation: AnimationStyle::Default,
            selected_category: FilterCategory::FrequentlyPurchased,
            show_categories: false,
            cart: Vec::new(),
            wishlist_ids: Vec::new(),
            orders: Vec::new(),
            qwik_transactions: Vec::new(),
            qwik_balance: 1250,
            account_name: "sign in".to_owned(),
            account_email: String::new(),
            avatar_url: None,
            delivery_location: String::new(),
            selected_payment: PaymentMethod::Card,
            selected_crypto: "USDC".to_owned(),
            notifications: NotificationSettings::default(),
            device_id: String::new(),
            haptic_strength: crate::platform::HapticStrength::Medium,
            aurora_config: crate::animations::AuroraConfig::default(),
            sticky_product_bar: true,
            scroll_speed: default_scroll_speed(),
            card_config: CardCustomization::default(),
            layout_mode: ProductLayoutMode::SingleList,
            strip_config: CategoryStripConfig::default(),
            collapse_banner_on_scroll: true,
            show_ai_pill: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ChatMessage {
    pub is_user: bool,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct VerificationRun {
    pub total_ms: f64,
    pub base_ms: f64,
    pub network_ms: f64,
    pub processing_ms: f64,
    pub success: bool,
    pub time_label: String,
}
