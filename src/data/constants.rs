pub const APP_NAME: &str = "QuakeTEST";
pub const APP_VERSION: &str = "3.4.0-test";
pub const APP_BUILD: &str = "2026.12.26-test";
pub const DELIVERY_FEE: u32 = 50;
pub const INITIAL_QWIK_BALANCE: i64 = 1250;
pub const IMAGE_BASE_URL: &str = "https://images.pexels.com/photos/";

pub const FREQUENT_PRODUCT_IDS: &[&str] = &["1p", "3d", "5c", "2n", "1c", "4d", "7c", "9c"];
pub const CRYPTO_OPTIONS: &[&str] = &["USDC", "ERupee", "USDT", "BTC", "ETH"];
pub const BUY_METHODS: &[(&str, &str)] = &[
    ("UPI", "UPI"),
    ("CARD", "Card"),
    ("NETBANKING", "Net Banking"),
    ("CRYPTO", "Crypto"),
];
pub const SELL_METHODS: &[(&str, &str)] = &[
    ("UPI", "UPI"),
    ("BANK", "Bank Account"),
    ("WALLET", "E-Wallet"),
    ("CRYPTO", "Crypto"),
];

pub const QWIK_CONTACTS: &[(&str, &str)] = &[
    ("@moisty", "https://images.pexels.com/photos/3228892/pexels-photo-3228892.jpeg?auto=compress&cs=tinysrgb&w=240"),
    ("@hashmelons2", "https://images.pexels.com/photos/30836937/pexels-photo-30836937.jpeg?auto=compress&cs=tinysrgb&w=240"),
    ("@HexanHQ", "https://images.pexels.com/photos/41513518/pexels-photo-41513518.jpeg?auto=compress&cs=tinysrgb&w=240"),
    ("@QuakeHQ", "https://images.pexels.com/photos/28122495/pexels-photo-28122495.jpeg?auto=compress&cs=tinysrgb&w=240"),
    ("@CryptoKing", "https://images.pexels.com/photos/18866549/pexels-photo-18866549.jpeg?auto=compress&cs=tinysrgb&w=240"),
    ("@DigitalNomad", "https://images.pexels.com/photos/36623225/pexels-photo-36623225.jpeg?auto=compress&cs=tinysrgb&w=240"),
];

/// Reconciled single source of truth for Qwik market & network stats
/// (fixes contradictions between JS QwikWalletScreen and QwikGraphScreen).
pub const MARKET_STATS: &[(&str, &str)] = &[
    ("Market Cap", "₹125M"),
    ("24h Volume", "₹1.2M"),
    ("Circulating Supply", "125M QC"),
    ("Total Supply", "200M QC"),
    ("All-Time High", "₹1.00"),
    ("Holders", "52,345"),
    ("Trading Pairs", "18"),
    ("Liquidity", "₹15.8M"),
    ("Market Rank", "#125"),
    ("Price Change (24h)", "+0.01%"),
    ("Avg Transaction", "₹1,250"),
    ("Market Dominance", "0.5%"),
];

pub const BLOCKCHAIN_INSIGHTS: &[(&str, &str)] = &[
    ("Circulating Supply", "125M QC"),
    ("Smart Contract", "Verified"),
    ("Block Height", "2,145,678"),
    ("Network Hash Rate", "128.5 TH/s"),
    ("Active Nodes", "1,245"),
    ("Consensus", "Proof of Stake (PoS)"),
    ("Security Score", "98/100"),
    ("Protocol Version", "v2.1.4"),
];

pub const TOKEN_DISTRIBUTION: &[(&str, u32)] = &[
    ("Community", 35),
    ("Liquidity", 25),
    ("Team", 15),
    ("Reserve", 15),
    ("Partners", 10),
];

pub const GEO_NODE_DISTRIBUTION: &[(&str, u32)] = &[
    ("North America", 35),
    ("Europe", 28),
    ("Asia", 22),
    ("South America", 8),
    ("Africa", 5),
    ("Oceania", 2),
];

pub const TOKEN_UTILITIES: &[(&str, &str)] = &[
    ("System Updates", "Constant updates improving speed and security"),
    ("Instant Transfer", "Instant transfer of funds with no limits"),
    ("Ultra Security", "64-bit encryption for strong security"),
    ("Value Stability", "Backed 1:1 by an INR reserve (1 QC = ₹1)"),
];

pub const QWIK_BENEFITS: &[(&str, &str)] = &[
    ("Instant Payments", "Verification in under 20ms"),
    ("Cashback Rewards", "Earn 2-5% on every purchase"),
    ("Stable Value", "Always pegged 1:1 with ₹"),
    ("Secure Transactions", "Ledger-backed integrity"),
];

pub const QUAKE_PLUS_FEATURES: &[(&str, &str, [u8; 3], bool)] = &[
    ("2% Cashback", "On each purchase", [76, 175, 80], false),
    ("Customisation", "More options", [33, 150, 243], false),
    ("AI Features", "Smart assistance", [156, 39, 176], false),
    ("Free Delivery", "On all items*", [255, 152, 0], false),
    ("Coming Soon", "Stay tuned", [96, 125, 139], true),
    ("Coming Soon", "Stay tuned", [96, 125, 139], true),
    ("Coming Soon", "Stay tuned", [96, 125, 139], true),
    ("Coming Soon", "Stay tuned", [96, 125, 139], true),
];

pub const MONTHS: &[&str] = &[
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
