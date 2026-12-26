use crate::data::Product;
use crate::formatters::{fnv1a_64, iso_date_plus_days};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NutritionBasis {
    #[default]
    Per100g,
    PerServing,
    PerPack,
}

impl NutritionBasis {
    pub const ALL: [Self; 3] = [Self::Per100g, Self::PerServing, Self::PerPack];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Per100g => "Per 100g",
            Self::PerServing => "Per Serving",
            Self::PerPack => "Per Pack",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct NutritionTable {
    pub calories: u32,
    pub protein: f32,
    pub carbs: f32,
    pub fat: f32,
    pub fiber: f32,
}

impl NutritionTable {
    pub fn scaled(self, factor: f32) -> Self {
        Self {
            calories: ((self.calories as f32) * factor).round().max(0.0) as u32,
            protein: ((self.protein * factor) * 10.0).round() / 10.0,
            carbs: ((self.carbs * factor) * 10.0).round() / 10.0,
            fat: ((self.fat * factor) * 10.0).round() / 10.0,
            fiber: ((self.fiber * factor) * 10.0).round() / 10.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct QualityMetric {
    pub label: &'static str,
    pub value: String,
    pub pct: f32,
    pub desc: &'static str,
}

#[derive(Debug, Clone)]
pub struct PackVariant {
    pub label: String,
    pub price_multiplier: f32,
    pub qty: f32,
    pub unit: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct ServingGuide {
    pub temp: &'static str,
    pub tip: &'static str,
    pub pairings: [&'static str; 3],
}

#[derive(Debug, Clone, Copy)]
pub struct RecipeIdea {
    pub title: &'static str,
    pub time: &'static str,
    pub level: &'static str,
    pub summary: &'static str,
}

#[derive(Debug, Clone)]
pub struct ProductDetailsData {
    pub serial: String,
    pub is_veg: bool,
    pub fssai_license: String,
    pub expiry_days: i64,
    pub expiry_date: String,
    pub best_consumed: String,
    pub freshness_summary: String,
    pub quality_metrics: [QualityMetric; 3],
    pub seasonal_months: [bool; 12],
    pub season_note: &'static str,
    pub ingredients: String,
    pub allergens: &'static str,
    pub has_allergen: bool,
    pub manufacturer: String,
    pub importer: Option<String>,
    pub care_email: &'static str,
    pub care_phone: &'static str,
    pub farming_details: String,
    pub chemicals_not_used: &'static str,
    pub return_policy: &'static str,
    pub nutrition: NutritionTable,
    pub serving_size_g: f32,
    pub serving_label: &'static str,
    pub pack_base_qty: f32,
    pub pack_unit: &'static str,
    pub variants: Vec<PackVariant>,
    pub chemicals: [(&'static str, &'static str, &'static str); 3],
    pub certifications: [(String, &'static str, &'static str); 3],
    pub serving_guide: ServingGuide,
    pub recipes: [RecipeIdea; 3],
}

#[derive(Clone, Copy)]
struct FamilySpec {
    id_tag: &'static str,
    is_veg: bool,
    base_expiry: i64,
    expiry_span: i64,
    unseal_note: &'static str,
    freshness_tpl: &'static str,
    base: NutritionTable,
    serving_g: f32,
    serving_lbl: &'static str,
    default_qty: f32,
    default_unit: &'static str,
    months: [bool; 12],
    season_note: &'static str,
    allergens: &'static str,
    has_allergen: bool,
    farming: &'static str,
    chem_free: &'static str,
    return_policy: &'static str,
    metric_defs: [(&'static str, f32, &'static str, &'static str, f32); 3], // (label, base_val, unit_fmt, desc, max_for_pct)
    chemicals: [(&'static str, &'static str, &'static str); 3],
    certs: [(&'static str, &'static str, &'static str, &'static str); 3], // (prefix, title, issuer, valid_until)
    serving_guide: ServingGuide,
    recipes: [RecipeIdea; 3],
}

fn any_in(s: &str, keys: &[&str]) -> bool {
    keys.iter().any(|k| s.contains(k))
}

fn is_indian_origin(origin: &str) -> bool {
    let o = origin.to_ascii_lowercase();
    any_in(
        &o,
        &[
            "india", "kashmir", "kerala", "assam", "darjeeling", "coorg", "ratnagiri", "alfonso",
            "alphonso", "maharashtra", "gujarat", "rajasthan", "himachal", "sikkim", "nilgiri",
            "karnataka", "tamil", "goa", "punjab", "uttar", "bengal", "deccan", "munnar", "wayanad",
            "aligarh", "nagpur", "malabar", "himalaya", "ladakh", "uttarakhand", "andhra", "telangana",
            "nashik", "konkan", "gir", "chikmagalur", "idukki", "meghalaya", "arunachal",
        ],
    )
}

fn family_spec(lower: &str) -> FamilySpec {
    const ALL_YR: [bool; 12] = [true; 12];

    if any_in(lower, &["caviar", "roe", "beluga", "osetra", "oscetra", "sevruga"]) {
        FamilySpec {
            id_tag: "CAV",
            is_veg: false,
            base_expiry: 28,
            expiry_span: 15,
            unseal_note: "Enjoy within 24–36 hours after breaking vacuum seal (-2°C to 2°C)",
            freshness_tpl: "Cold-cured Malossol tin packed on ice; unopened shelf life is {} days at -2°C to 2°C.",
            base: NutritionTable { calories: 264, protein: 24.6, carbs: 4.0, fat: 17.9, fiber: 0.0 },
            serving_g: 15.0,
            serving_lbl: "15 g (1 mother-of-pearl spoonful)",
            default_qty: 50.0,
            default_unit: "g",
            months: [true, true, true, true, false, false, false, false, false, true, true, true],
            season_note: "Prime cold-water harvest runs October through April for peak pearl firmness",
            allergens: "Contains: Fish / Sturgeon Roe (Seafood).",
            has_allergen: true,
            farming: "Aquacultured in snowmelt-fed flow-through basins with zero growth hormones and sustainable harvest cycles.",
            chem_free: "No borax, sodium benzoate, artificial dyes, or pasteurization heat treatments used.",
            return_policy: "Non-returnable perishable; instant refund or priority replacement if vacuum seal is broken or temperature exceeds 4°C on delivery.",
            metric_defs: [
                ("Pearl Size", 3.1, "mm", "Firm glossy egg diameter", 3.8),
                ("Salinity", 2.8, "%", "Traditional low-salt Malossol cure", 4.0),
                ("Burst Integrity", 96.0, "%", "Whole intact pearls at inspection", 100.0),
            ],
            chemicals: [
                ("Omega-3 EPA/DHA", "6.7 g/100g", "Concentrated marine lipids"),
                ("Vitamin B12", "20 mcg/100g", "High bioavailable cobalamin"),
                ("Selenium", "65 mcg/100g", "Trace marine antioxidant"),
            ],
            certs: [
                ("CITES", "CITES Hatchery Traceable", "CITES Aquaculture Registry", "2027-08-31"),
                ("HACCP", "Sub-Zero Cold-Chain", "Nordic Cold Assurance", "2027-02-28"),
                ("ISO", "ISO 22000 Grade Royal", "International Food Safety Board", "2027-06-30"),
            ],
            serving_guide: ServingGuide {
                temp: "Serve chilled at -2°C to 0°C nestled over crushed ice",
                tip: "Always scoop with mother-of-pearl, horn, or bone spoons — metal oxidizes the delicate brine notes.",
                pairings: ["Warm buckwheat blinis", "Crème fraîche & chives", "Brut Champagne or chilled vodka"],
            },
            recipes: [
                RecipeIdea { title: "Classic Blini & Crème Fraîche", time: "10 min", level: "Easy", summary: "Spoon chilled pearls over warm buttered blinis with a dot of cultured cream." },
                RecipeIdea { title: "Soft-Scrambled Egg Brioche", time: "12 min", level: "Easy", summary: "Finish custardy French eggs on toasted brioche off-heat with caviar and dill." },
                RecipeIdea { title: "Butter-Poached Fingerling Potatoes", time: "25 min", level: "Chef", summary: "Crown split warm baby potatoes with smoked butter, sour cream, and roe." },
            ],
        }
    } else if !lower.contains("tomato") && !lower.contains("beefsteak") && !lower.contains("avocado") && !lower.contains("lettuce") && !lower.contains("eggplant") && !lower.contains("duckweed") && !lower.contains("pigweed") && !lower.contains("hog plum") && !lower.contains("chicken of the woods") && any_in(lower, &["wagyu", "kobe", "beef", "steak", "ribeye", "brisket", "veal", "pork", "lamb", "foie", "duck", "chicken", "poultry", "jamon", "prosciutto"]) {
        FamilySpec {
            id_tag: "MEA",
            is_veg: false,
            base_expiry: 4,
            expiry_span: 3,
            unseal_note: "Cook within 24 hours of opening (store at 0°C to 2°C) or freeze up to 90 days",
            freshness_tpl: "Vacuum skin-packed & dry-aged to order; chilled shelf life is {} days unopened.",
            base: NutritionTable { calories: 278, protein: 22.8, carbs: 0.0, fat: 20.6, fiber: 0.0 },
            serving_g: 100.0,
            serving_lbl: "100 g raw portion",
            default_qty: 250.0,
            default_unit: "g",
            months: ALL_YR,
            season_note: "Available year-round; autumn/winter pasture lots offer peak intramuscular marbling",
            allergens: "No major declared allergens. Handled in a dedicated meat facility.",
            has_allergen: false,
            farming: "Pasture-raised single-herd livestock finished on clean grain & forage without sub-therapeutic antibiotics or growth promoters.",
            chem_free: "No ractopamine, synthetic hormones, sodium nitrite, or tenderizing phosphate injections.",
            return_policy: "Non-returnable cold-chain meat; instant full refund if vacuum seal is compromised or pack arrives above 5°C.",
            metric_defs: [
                ("Marble Score", 9.0, "/12", "Fine intramuscular fat webbing", 12.0),
                ("Oleic Ratio", 53.0, "%", "Silky low-melt heart-friendlier fat", 60.0),
                ("Dry-Age", 28.0, "d", "Controlled humidity maturation", 35.0),
            ],
            chemicals: [
                ("Heme Iron", "2.8 mg/100g", "Readily absorbed mineral"),
                ("Creatine", "410 mg/100g", "Natural muscle energy"),
                ("Carnosine", "340 mg/100g", "Cellular antioxidant dipeptide"),
            ],
            certs: [
                ("JMGA", "Verified Herd Pedigree", "Estate Livestock Registry", "2027-07-31"),
                ("HACCP", "Chilled Butcher HACCP", "International Food Safety Board", "2027-03-31"),
                ("WEL", "Humane Pasture Certified", "Global Animal Welfare Guild", "2027-09-30"),
            ],
            serving_guide: ServingGuide {
                temp: "Temper 25 min before searing; rest 6 min at 54°C medium-rare",
                tip: "Sear hard in a screaming-hot cast-iron pan 60–90 seconds per side with only flaky sea salt.",
                pairings: ["Flaky Maldon sea salt", "Freshly grated wasabi", "Cabernet Sauvignon or black garlic jus"],
            },
            recipes: [
                RecipeIdea { title: "Cast-Iron Reverse-Sear Steak", time: "25 min", level: "Medium", summary: "Baste briefly with brown butter, crushed garlic, and thyme sprigs." },
                RecipeIdea { title: "Japanese Tataki Slices", time: "10 min", level: "Chef", summary: "Flash-sear exterior, slice paper-thin, dress with yuzu ponzu and scallions." },
                RecipeIdea { title: "Crispy Herb Steak Bowl", time: "20 min", level: "Easy", summary: "Layer over warm sushi rice with soft egg yolk, pickled ginger, and sesame." },
            ],
        }
    } else if any_in(lower, &["salmon", "trout", "tuna", "mackerel", "sardine", "sea cucumber", "cod", "halibut", "bass", "fish"]) {
        FamilySpec {
            id_tag: "FSH",
            is_veg: false,
            base_expiry: 3,
            expiry_span: 2,
            unseal_note: "Cook or enjoy sashimi-fresh within 24 hours at 0°C to 2°C",
            freshness_tpl: "Line-caught & flash-chilled aboard vessel; peak chilled freshness lasts {} days.",
            base: NutritionTable { calories: 192, protein: 21.4, carbs: 0.0, fat: 11.4, fiber: 0.0 },
            serving_g: 100.0,
            serving_lbl: "100 g fillet",
            default_qty: 250.0,
            default_unit: "g",
            months: [true, true, true, false, false, false, false, true, true, true, true, true],
            season_note: "Cold-water harvest runs peak from August through March for firm, fatty fillets",
            allergens: "Contains: Fish (Seafood).",
            has_allergen: true,
            farming: "Wild line-caught or low-density fjord-raised with full vessel GPS traceability and cold slurry chilling.",
            chem_free: "No carbon monoxide gas treatment, sodium tripolyphosphate, synthetic astaxanthin, or chlorine wash.",
            return_policy: "Non-returnable fresh seafood; instant refund with photo if odor, ice pack, or seal integrity is compromised.",
            metric_defs: [
                ("Omega-3 EPA", 2.2, "g", "Per 100g heart-healthy lipid", 3.0),
                ("Core Temp", 1.2, "°C", "Continuous cold-chain dispatch", 4.0),
                ("Firmness", 95.0, "%", "Springback fillet freshness test", 100.0),
            ],
            chemicals: [
                ("Omega-3 DHA/EPA", "2.3 g/100g", "Essential marine fatty acids"),
                ("Astaxanthin", "3.2 mg/100g", "Natural pink carotenoid"),
                ("Vitamin D3", "11 mcg/100g", "Immune & bone nutrient"),
            ],
            certs: [
                ("MSC", "MSC Sustainable Catch", "Marine Stewardship Council", "2027-05-31"),
                ("SASH", "Parasite-Screened Fresh", "Nordic Fishery Authority", "2027-01-31"),
                ("HACCP", "Cold-Chain HACCP", "International Food Safety Board", "2027-04-30"),
            ],
            serving_guide: ServingGuide {
                temp: "Store on ice tray at 0–2°C; pat bone-dry before searing",
                tip: "Start skin-side down in a warm pan and press gently for 20 seconds for glass-crisp skin.",
                pairings: ["Lemon beurre blanc", "Fennel & dill slaw", "Crisp Pinot Gris or Chablis"],
            },
            recipes: [
                RecipeIdea { title: "Crispy-Skin Pan Sear", time: "15 min", level: "Easy", summary: "Sear skin-down with olive oil, finish with lemon caper butter." },
                RecipeIdea { title: "Miso-Glazed Broiled Fillet", time: "18 min", level: "Easy", summary: "Brush white miso, mirin, and ginger; broil until caramelized." },
                RecipeIdea { title: "Citrus Crudo Carpaccio", time: "12 min", level: "Chef", summary: "Dress chilled slices with blood orange, extra-virgin oil, and pink pepper." },
            ],
        }
    } else if any_in(lower, &["lobster", "shrimp", "prawn", "crab", "scallop", "oyster", "clam", "mussel", "squid", "octopus"]) {
        FamilySpec {
            id_tag: "SHF",
            is_veg: false,
            base_expiry: 2,
            expiry_span: 2,
            unseal_note: "Prepare immediately on day of delivery; keep chilled on crushed ice",
            freshness_tpl: "Day-boat coastal harvest packed on gel ice; enjoy within {} days.",
            base: NutritionTable { calories: 92, protein: 19.4, carbs: 0.8, fat: 1.2, fiber: 0.0 },
            serving_g: 100.0,
            serving_lbl: "100 g edible portion",
            default_qty: 250.0,
            default_unit: "g",
            months: [true, true, true, true, false, false, false, false, true, true, true, true],
            season_note: "Best sweet brininess during cooler coastal months (September–April)",
            allergens: "Contains: Crustaceans / Molluscan Shellfish.",
            has_allergen: true,
            farming: "Sustainably trapped or rope-cultured in clean tidal currents with zero bottom-trawling.",
            chem_free: "Zero sulfites, STPP water-retention dips, or bleaching agents.",
            return_policy: "Non-returnable live/fresh shellfish; immediate refund if shell integrity or cold chain is compromised.",
            metric_defs: [
                ("Brine Index", 94.0, "%", "Clean ocean sweetness score", 100.0),
                ("Shell Grade", 98.0, "%", "Zero cracked/compromised units", 100.0),
                ("Catch-to-Pack", 14.0, "hr", "Coastal dock dispatch window", 24.0),
            ],
            chemicals: [
                ("Marine Zinc", "3.1 mg/100g", "Essential immune trace mineral"),
                ("Vitamin B12", "1.8 mcg/100g", "Cellular metabolism cofactor"),
                ("Taurine", "190 mg/100g", "Heart-supportive amino compound"),
            ],
            certs: [
                ("ASC", "ASC Responsible Harvest", "Aquaculture Stewardship Council", "2027-06-30"),
                ("DEP", "Depuration Cleared", "Coastal Safety Lab", "2027-02-28"),
                ("ISO", "ISO 22000 Marine", "International Food Safety Board", "2027-04-30"),
            ],
            serving_guide: ServingGuide {
                temp: "Store damp at 1–3°C; cook gently until just opaque",
                tip: "Do not overcook — pull from heat the second the flesh turns pearly to lock in sweetness.",
                pairings: ["Drawn garlic butter", "Charred sourdough & lemon", "Dry Muscadet or sparkling wine"],
            },
            recipes: [
                RecipeIdea { title: "Garlic Herb Butter Sear", time: "12 min", level: "Easy", summary: "Toss briefly in foaming butter, lemon zest, parsley, and chili flake." },
                RecipeIdea { title: "Coastal Saffron Bisque", time: "35 min", level: "Chef", summary: "Simmer shells with fennel, tomato, and dry white wine for silky broth." },
                RecipeIdea { title: "Linguine Aglio e Olio", time: "18 min", level: "Easy", summary: "Fold lightly seared shellfish into garlicky bronze-die pasta." },
            ],
        }
    } else if any_in(lower, &["bird's nest", "edible nest"]) {
        FamilySpec {
            id_tag: "NST",
            is_veg: false,
            base_expiry: 365,
            expiry_span: 180,
            unseal_note: "Keep bone-dry in airtight jar; consume soaked strands within 24 hours chilled",
            freshness_tpl: "Hand-cleaned dried reserve cup; sealed pantry shelf life is {} days.",
            base: NutritionTable { calories: 332, protein: 58.2, carbs: 24.4, fat: 0.4, fiber: 0.0 },
            serving_g: 10.0,
            serving_lbl: "10 g dry nest (1 bowl soaked)",
            default_qty: 50.0,
            default_unit: "g",
            months: ALL_YR,
            season_note: "Dry-season cave & sanctuary harvests (March–August) yield thick golden strands",
            allergens: "Contains: Natural avian salivary glycoproteins (avoid if severely protein-allergic).",
            has_allergen: true,
            farming: "Ethically gathered only after chicks fledge from certified eco-sanctuary nesting houses.",
            chem_free: "Unbleached, zero hydrogen peroxide, zero agar filler, zero nitrite brightening.",
            return_policy: "Unopened sealed box eligible for return within 7 days; instant refund if tampered.",
            metric_defs: [
                ("Sialic Acid", 9.6, "%", "Lab-verified bioactive purity", 12.0),
                ("Strand Length", 92.0, "%", "Whole unbroken cup geometry", 100.0),
                ("Moisture", 11.4, "%", "Crisp low-moisture dry storage", 16.0),
            ],
            chemicals: [
                ("Sialic Acid", "9.6 g/100g", "Signature cellular glycoprotein"),
                ("Glycine & Proline", "14 g/100g", "Collagen-precursor amino acids"),
                ("Trace Calcium", "420 mg/100g", "Natural mineral fraction"),
            ],
            certs: [
                ("SAN", "Ethical Post-Fledge", "Tropical Sanctuary Council", "2027-09-30"),
                ("LAB", "Zero-Bleach Lab Assay", "International Food Safety Board", "2027-04-30"),
                ("ORI", "Origin Hologram Sealed", "Heritage Reserve Registry", "2027-12-31"),
            ],
            serving_guide: ServingGuide {
                temp: "Double-boil gently 30 min at 85°C; serve warm or lightly chilled",
                tip: "Soak 4 hours in filtered cold water before gentle steaming so strands stay silky and bouncy.",
                pairings: ["Rock sugar & pandan leaf", "Red jujube dates", "Fresh ginger infusion"],
            },
            recipes: [
                RecipeIdea { title: "Traditional Rock-Sugar Elixir", time: "35 min", level: "Easy", summary: "Double-boil soaked strands with crushed rock sugar and pandan knot." },
                RecipeIdea { title: "Coconut & Almond Dessert Soup", time: "40 min", level: "Medium", summary: "Fold steamed strands into silky warmed sweet almond milk." },
                RecipeIdea { title: "Lotus Seed & Goji Tonic", time: "45 min", level: "Medium", summary: "Slow-simmer lotus seeds and goji berries, topping with delicate nest." },
            ],
        }
    } else if any_in(lower, &["truffle", "matsutake", "morel", "porcini", "chanterelle", "shiitake", "mushroom", "fungi", "enoki"]) {
        let is_truffle = any_in(lower, &["truffle", "matsutake"]);
        FamilySpec {
            id_tag: if is_truffle { "TRF" } else { "MSH" },
            is_veg: true,
            base_expiry: if is_truffle { 7 } else { 5 },
            expiry_span: if is_truffle { 5 } else { 3 },
            unseal_note: if is_truffle { "Wrap in dry paper towel inside glass jar at 2–4°C; shave fresh within 5 days" } else { "Keep dry in breathable paper bag at 2–4°C; cook within 4 days" },
            freshness_tpl: if is_truffle { "Wild-foraged whole specimen shipped on ice; peak volatile aroma lasts {} days." } else { "Log-grown & dawn-harvested crisp caps; fresh shelf life is {} days." },
            base: NutritionTable { calories: 52, protein: 4.9, carbs: 6.4, fat: 0.5, fiber: 3.6 },
            serving_g: if is_truffle { 10.0 } else { 80.0 },
            serving_lbl: if is_truffle { "10 g shaved garnish" } else { "80 g fresh portion" },
            default_qty: if is_truffle { 30.0 } else { 200.0 },
            default_unit: "g",
            months: if lower.contains("white truffle") {
                [false, false, false, false, false, false, false, false, false, true, true, true]
            } else if is_truffle {
                [true, true, true, false, false, false, false, false, false, false, true, true]
            } else {
                [true, true, true, false, false, false, false, true, true, true, true, true]
            },
            season_note: if lower.contains("white truffle") {
                "Ultra-rare autumn window: peak Alba aroma strictly October through December"
            } else if is_truffle {
                "Winter foraging peak runs November through March under oak & hazelnut groves"
            } else {
                "Cool humid months (August–March) deliver the deepest earthy umami"
            },
            allergens: "No major declared allergens (wild/cultivated edible fungi).",
            has_allergen: false,
            farming: if is_truffle { "Wild-foraged using trained Lagotto dogs beneath untouched oak groves; never sprayed or forced." } else { "Cultivated on sterilized hardwood logs using spring water and zero chemical substrates." },
            chem_free: "No synthetic truffle oil esters (2,4-dithiapentane), fungicides, sulfur bleaches, or preservatives.",
            return_policy: if is_truffle { "Non-returnable aromatic fresh fungi; instant refund if bruised, soft, or warm on arrival." } else { "100% freshness replacement or refund if reported within 12 hours of delivery." },
            metric_defs: [
                ("Aroma Score", if is_truffle { 9.5 } else { 8.6 }, "/10", "Volatile earthy-musky bouquet", 10.0),
                ("Firmness", 94.0, "%", "Dense crisp marble interior", 100.0),
                ("Dispatch Age", 18.0, "hr", "Forage-to-cold-pack time", 36.0),
            ],
            chemicals: [
                ("Ergothioneine", "14 mg/100g", "Rare fungal longevity antioxidant"),
                ("Beta-Glucan", "2.6 g/100g", "Immune-modulating soluble fiber"),
                ("Guanylate", "98 mg/100g", "Deep natural umami nucleotide"),
            ],
            certs: [
                ("MYC", "Species-Verified Fungi", "Mycology Quality Guild", "2027-06-30"),
                ("ORG", "Wild Forest Origin", "Global Organic Alliance", "2027-04-30"),
                ("ISO", "Cold-Air Shipped", "International Food Safety Board", "2027-01-31"),
            ],
            serving_guide: ServingGuide {
                temp: if is_truffle { "Shave paper-thin at table over warm (never boiling) dishes" } else { "Sear hot with dry pan first so caps caramelize cleanly" },
                tip: if is_truffle { "Store buried with raw eggs overnight so the shells naturally absorb truffle perfume." } else { "Brush soil off gently rather than soaking in water to preserve firm meaty bite." },
                pairings: ["Warm cultured butter pasta", "Soft-poached farm egg", "Aged Parmigiano & Pinot Noir"],
            },
            recipes: [
                RecipeIdea { title: "Silky Butter Tagliolini", time: "18 min", level: "Easy", summary: "Emulsify pasta water with cultured butter, Parmigiano, and generous shavings." },
                RecipeIdea { title: "Wild Mushroom Risotto", time: "32 min", level: "Medium", summary: "Fold sautéed fungi into slow-stirred Carnaroli rice finished with thyme." },
                RecipeIdea { title: "Creamy Soft-Egg Tartine", time: "12 min", level: "Easy", summary: "Spoon seared mushrooms onto grilled sourdough with a runny yolk and herbs." },
            ],
        }
    } else if any_in(lower, &["saffron"]) {
        FamilySpec {
            id_tag: "SAF",
            is_veg: true,
            base_expiry: 730,
            expiry_span: 180,
            unseal_note: "Store airtight in dark glass away from light & moisture; keeps aroma 24+ months",
            freshness_tpl: "Single-harvest autumn crimson threads; sealed tin potency holds {} days.",
            base: NutritionTable { calories: 310, protein: 11.4, carbs: 65.4, fat: 5.9, fiber: 3.9 },
            serving_g: 1.0,
            serving_lbl: "1 g (generous culinary pinch)",
            default_qty: 5.0,
            default_unit: "g",
            months: [false, false, false, false, false, false, false, false, false, true, true, true],
            season_note: "Hand-picked once yearly during October–December crocus dawn bloom",
            allergens: "No declared allergens. Pure single-ingredient dried flower stigmas.",
            has_allergen: false,
            farming: "Hand-harvested at sunrise in high-altitude terraced loam fields and gently shade-dried within 6 hours.",
            chem_free: "Zero synthetic dyes, starch weight adulterants, moisture spraying, or irradiation.",
            return_policy: "Unopened sealed glass tin eligible for return/exchange within 14 days.",
            metric_defs: [
                ("Crocin Color", 268.0, "E", "ISO 3632 staining strength (>200 Cat-I)", 300.0),
                ("Safranal Aroma", 38.0, "E", "Floral-honey fragrance index", 50.0),
                ("Moisture", 8.8, "%", "Crisp snap-dry purity (<12%)", 12.0),
            ],
            chemicals: [
                ("Crocin", "14.2% w/w", "Golden-red carotenoid pigment"),
                ("Safranal", "0.7% w/w", "Signature intoxicating aroma"),
                ("Picrocrocin", "4.1% w/w", "Distinct bittersweet spice note"),
            ],
            certs: [
                ("GI", "ISO 3632 Category I", "Spice Quality Authority", "2028-03-31"),
                ("ORG", "Organic Terraced Estate", "Global Organic Alliance", "2027-09-30"),
                ("LAB", "Adulterant-Free Assay", "International Food Safety Board", "2027-11-30"),
            ],
            serving_guide: ServingGuide {
                temp: "Bloom 15 minutes in 40°C warm milk or stock before cooking",
                tip: "Crush threads lightly with a pinch of sugar in a mortar to double color and aroma release.",
                pairings: ["Aged Basmati biryani", "Warm saffron almond milk", "Bouillabaisse & paella"],
            },
            recipes: [
                RecipeIdea { title: "Kashmiri Kahwa Tea", time: "10 min", level: "Easy", summary: "Steep bloomed strands with crushed green cardamom, cinnamon bark, and almonds." },
                RecipeIdea { title: "Golden Saffron Risotto", time: "28 min", level: "Medium", summary: "Stir infused stock into Carnaroli rice finished with cold butter and Parmigiano." },
                RecipeIdea { title: "Royal Kesar Phirni", time: "30 min", level: "Easy", summary: "Simmer ground rice pudding with bloomed saffron, rose water, and pistachio." },
            ],
        }
    } else if any_in(lower, &["honey", "manuka", "nectar", "syrup"]) {
        FamilySpec {
            id_tag: "HON",
            is_veg: true,
            base_expiry: 730,
            expiry_span: 365,
            unseal_note: "Store tightly capped at room temp (do not refrigerate); crystallizes naturally",
            freshness_tpl: "Raw unheated apiary extraction; natural antimicrobial stability lasts {} days.",
            base: NutritionTable { calories: 304, protein: 0.4, carbs: 82.0, fat: 0.0, fiber: 0.2 },
            serving_g: 15.0,
            serving_lbl: "15 g (1 tbsp)",
            default_qty: 250.0,
            default_unit: "g",
            months: [false, false, true, true, true, true, true, false, false, false, false, false],
            season_note: "Wild floral nectar flows peak between March and July each harvest season",
            allergens: "No major allergens (not suitable for infants under 12 months).",
            has_allergen: false,
            farming: "Cold-extracted from chemical-free forest apiaries; hives are never fed refined sugar syrup during bloom.",
            chem_free: "Zero rice/corn syrup adulteration, antibiotics, pasteurization, or ultra-filtration.",
            return_policy: "Returnable within 14 days if glass seal is intact; instant refund on transit breakage.",
            metric_defs: [
                ("MGO Potency", 260.0, "mg/kg", "Lab-tested methylglyoxal activity", 550.0),
                ("Moisture", 17.2, "%", "Low-water ripe capped comb", 20.0),
                ("Enzyme DN", 15.0, "DN", "Live unheated diastase score", 22.0),
            ],
            chemicals: [
                ("Methylglyoxal", "260 mg/kg", "Natural bioactive nectar compound"),
                ("Invertase", "88 units/g", "Active raw floral enzymes"),
                ("Polyphenols", "46 mg/100g", "Wild blossom antioxidants"),
            ],
            certs: [
                ("UMF", "NMR Purity Tested", "Global Apiary Alliance", "2027-10-31"),
                ("RAW", "Cold-Extracted Unheated", "Pure Hive Standards", "2027-06-30"),
                ("ISO", "Antibiotic-Free Lot", "International Food Safety Board", "2027-08-31"),
            ],
            serving_guide: ServingGuide {
                temp: "Enjoy at room temperature (20–24°C) — never add to boiling water",
                tip: "Stir into tea once slightly cooled below 45°C so live pollen enzymes stay intact.",
                pairings: ["Warm sourdough & ricotta", "Aged blue cheese boards", "Greek yogurt & toasted walnuts"],
            },
            recipes: [
                RecipeIdea { title: "Whipped Honey Ricotta Toast", time: "5 min", level: "Easy", summary: "Swirl raw honey over lemon-zested ricotta and cracked black pepper on toast." },
                RecipeIdea { title: "Warm Ginger Turmeric Tonic", time: "6 min", level: "Easy", summary: "Steep fresh ginger and turmeric, cool briefly, then whisk in a spoonful." },
                RecipeIdea { title: "Honey-Glazed Roasted Carrots", time: "25 min", level: "Easy", summary: "Toss caramelized baby carrots with cumin, thyme, and raw honey glaze." },
            ],
        }
    } else if any_in(lower, &["cheese", "brie", "cheddar", "parmesan", "parmigiano", "gouda", "gruyere", "feta", "mozzarella", "burrata", "camembert", "roquefort", "manchego", "pecorino"]) {
        FamilySpec {
            id_tag: "CHS",
            is_veg: true,
            base_expiry: 38,
            expiry_span: 62,
            unseal_note: "Wrap loosely in waxed cheese paper at 4–6°C; finish within 7–10 days of opening",
            freshness_tpl: "Cut fresh from cave-aged wheel to order; chilled maturation shelf life is {} days.",
            base: NutritionTable { calories: 348, protein: 23.4, carbs: 1.8, fat: 27.6, fiber: 0.0 },
            serving_g: 30.0,
            serving_lbl: "30 g tasting wedge",
            default_qty: 200.0,
            default_unit: "g",
            months: ALL_YR,
            season_note: "Available year-round; spring/summer alpine grazing wheels peak after autumn aging",
            allergens: "Contains: Milk / Dairy (Lactose).",
            has_allergen: true,
            farming: "Small-batch copper-vat cheesemaking from single-pasture grass-fed herds using microbial/vegetarian rennet.",
            chem_free: "No natamycin rind spray, artificial coloring (annatto dye), emulsifying salts, or starch anti-cakers.",
            return_policy: "Chilled artisan dairy; non-returnable unless seal broken or spoiled on arrival (instant refund).",
            metric_defs: [
                ("Cellar Age", 18.0, "mo", "Natural humidity-cave maturation", 36.0),
                ("Milk Fat", 32.0, "%", "Rich pasture-raised cream ratio", 40.0),
                ("Tyrosine Score", 91.0, "%", "Savory umami crystal texture", 100.0),
            ],
            chemicals: [
                ("Bioavailable Calcium", "740 mg/100g", "Essential bone-matrix mineral"),
                ("CLA Fatty Acids", "0.95 g/100g", "Grass-fed lipid profile"),
                ("Casein Peptides", "16.5 g/100g", "Slow-digesting protein"),
            ],
            certs: [
                ("PDO", "PDO Heritage Wheel", "European Artisan Guild", "2027-09-30"),
                ("GRS", "100% Grass-Fed Milk", "Global Dairy Alliance", "2027-05-31"),
                ("HACCP", "Aged-Cellar HACCP", "International Food Safety Board", "2027-03-31"),
            ],
            serving_guide: ServingGuide {
                temp: "Remove from fridge 40 minutes early — serve at 18–20°C",
                tip: "Room temperature unlocks the buttery aroma and flaky protein crystals.",
                pairings: ["Ripe orchard pears & figs", "Walnut sourdough crackers", "Raw wildflower honey or Pinot"],
            },
            recipes: [
                RecipeIdea { title: "Artisan Grazing Board", time: "10 min", level: "Easy", summary: "Plate wedges alongside sliced pear, toasted pecans, olives, and honeycomb." },
                RecipeIdea { title: "Silky Cacio e Pepe", time: "15 min", level: "Medium", summary: "Grate finely off-heat with cracked Tellicherry pepper and starchy pasta water." },
                RecipeIdea { title: "Warm Honey-Thyme Baked Wedge", time: "18 min", level: "Easy", summary: "Bake until molten with fresh thyme, garlic sliver, and crusty baguette." },
            ],
        }
    } else if any_in(lower, &["milk", "yogurt", "kefir", "butter", "cream", "curd", "lassi", "paneer", "ricotta", "skyr", "whey"]) {
        FamilySpec {
            id_tag: "DRY",
            is_veg: true,
            base_expiry: 6,
            expiry_span: 6,
            unseal_note: "Keep refrigerated at 2–4°C; finish within 48 hours of breaking seal",
            freshness_tpl: "Small-batch dawn-chilled dairy dispatched cold; fresh shelf life is {} days.",
            base: NutritionTable { calories: 142, protein: 8.6, carbs: 5.8, fat: 9.2, fiber: 0.0 },
            serving_g: 100.0,
            serving_lbl: "100 g / 100 ml serving",
            default_qty: 500.0,
            default_unit: "ml",
            months: ALL_YR,
            season_note: "Fresh morning farm dispatch year-round",
            allergens: "Contains: Milk / Dairy.",
            has_allergen: true,
            farming: "Pasture-grazed native cows milked gently once daily; batch-tested for antibiotic residues before chilling.",
            chem_free: "No rBST hormones, melamine, palm oil solids, carrageenan thickeners, or milk powder.",
            return_policy: "Non-returnable fresh dairy; instant full refund if bloated, curdled, or delivered warm.",
            metric_defs: [
                ("SNF Solids", 8.9, "%", "Rich natural non-fat milk solids", 11.0),
                ("Butterfat", 4.6, "%", "Un-skimmed cream density", 8.0),
                ("Cold Chain", 3.1, "°C", "Continuous chilled transport", 6.0),
            ],
            chemicals: [
                ("Calcium", "290 mg/100g", "Essential mineral"),
                ("Live Cultures", "10^8 CFU/g", "Gentle probiotic balance"),
                ("Riboflavin B2", "0.31 mg/100g", "Cellular energy vitamin"),
            ],
            certs: [
                ("A2", "A2 Pasture Herd Verified", "Global Dairy Alliance", "2027-07-31"),
                ("LAB", "Antibiotic-Free Tested", "Pure Farm Council", "2027-02-28"),
                ("FSS", "Cold-Line Verified", "International Food Safety Board", "2027-05-31"),
            ],
            serving_guide: ServingGuide {
                temp: "Serve chilled at 4–6°C (butter slightly softened at 16°C)",
                tip: "Shake gently or swirl before pouring so natural top cream disperses smoothly.",
                pairings: ["Warm toasted granola", "Seasonal ripe berries", "Freshly ground cardamom & saffron"],
            },
            recipes: [
                RecipeIdea { title: "Saffron Cardamom Lassi", time: "5 min", level: "Easy", summary: "Whip chilled dairy with soaked saffron strands, cardamom, and crushed pistachio." },
                RecipeIdea { title: "Roasted Garlic Compound Butter", time: "10 min", level: "Easy", summary: "Fold soft butter with roasted garlic, sea salt, and chopped chives." },
                RecipeIdea { title: "Savory Herb Breakfast Bowl", time: "8 min", level: "Easy", summary: "Top with cucumber, dill, toasted sesame, and extra-virgin olive oil." },
            ],
        }
    } else if any_in(lower, &["olive oil", "extra virgin", "oil", "ghee", "tallow", "vinegar", "balsamic"]) {
        let is_vinegar = any_in(lower, &["vinegar", "balsamic"]);
        FamilySpec {
            id_tag: if is_vinegar { "VIN" } else { "OIL" },
            is_veg: true,
            base_expiry: if is_vinegar { 1095 } else { 420 },
            expiry_span: 180,
            unseal_note: "Keep tightly capped in dark bottle away from stove heat; best within 6 months of opening",
            freshness_tpl: if is_vinegar { "Barrel-aged estate reserve; sealed dark-glass cellar stability is {} days." } else { "Single-harvest cold extraction pressed under 24°C; peak freshness is {} days." },
            base: if is_vinegar {
                NutritionTable { calories: 88, protein: 0.5, carbs: 17.0, fat: 0.0, fiber: 0.0 }
            } else {
                NutritionTable { calories: 824, protein: 0.0, carbs: 0.0, fat: 92.8, fiber: 0.0 }
            },
            serving_g: 15.0,
            serving_lbl: "15 ml (1 tbsp)",
            default_qty: 250.0,
            default_unit: "ml",
            months: if is_vinegar { ALL_YR } else { [true, true, false, false, false, false, false, false, false, false, true, true] },
            season_note: if is_vinegar { "Aged continuously across oak, chestnut, and juniper barrels" } else { "Fresh autumn pressing (November–February) yields maximum peppery polyphenols" },
            allergens: if is_vinegar { "Contains trace naturally occurring sulfites from grape must." } else { "No declared allergens. 100% pure single-estate fat/oil." },
            has_allergen: is_vinegar,
            farming: if is_vinegar { "Slow acetification & barrel aging of cooked single-vineyard grape must with zero caramel color." } else { "Hand-raked olives/cream cold-milled within 4 hours of harvest; nitrogen-flushed dark glass bottling." },
            chem_free: "Zero hexane solvent refining, palm blending, artificial flavor drops, or caramel coloring.",
            return_policy: "Returnable within 14 days unopened; instant replacement if glass leaks during transit.",
            metric_defs: if is_vinegar {
                [
                    ("Barrel Age", 12.0, "yr", "Sequential wood cask maturation", 25.0),
                    ("Acidity", 4.6, "%", "Balanced sweet-tart finish", 7.0),
                    ("Must Density", 1.32, "SG", "Rich syrupy pour viscosity", 1.4),
                ]
            } else {
                [
                    ("Free Acidity", 0.22, "%", "Ultra-low extra-virgin threshold (<0.8%)", 0.8),
                    ("Polyphenols", 460.0, "mg/kg", "Peppery antioxidant vibrancy", 650.0),
                    ("Peroxide Value", 5.8, "meq", "Fresh low-oxidation extraction", 20.0),
                ]
            },
            chemicals: if is_vinegar {
                [
                    ("Resveratrol", "1.4 mg/100ml", "Grape-skin polyphenol"),
                    ("Acetic Acid", "4.6 g/100ml", "Aged organic fermentation acid"),
                    ("Tartaric Salts", "0.3 g/100ml", "Natural grape mineral"),
                ]
            } else {
                [
                    ("Oleic Acid", "74 g/100g", "Heart-healthy monounsaturated lipid"),
                    ("Hydroxytyrosol", "22 mg/100g", "Anti-inflammatory polyphenol"),
                    ("Vitamin E", "15 mg/100g", "Natural alpha-tocopherol"),
                ]
            },
            certs: [
                ("EST", "First Cold-Pressed", "Mediterranean Estate Council", "2027-11-30"),
                ("PDO", "Single-Region Trace", "PDO Origin Registry", "2027-08-31"),
                ("ISO", "Pure Unblended Lab", "International Food Safety Board", "2027-06-30"),
            ],
            serving_guide: ServingGuide {
                temp: "Drizzle raw at room temp as a finishing accent (smoke point 200°C for EVOO/ghee)",
                tip: "Keep bottle inside a cool pantry cabinet rather than beside the stove to preserve bright aromatics.",
                pairings: ["Warm crusty sourdough", "Heirloom tomato & burrata", "Aged Parmigiano & strawberries"],
            },
            recipes: [
                RecipeIdea { title: "Whipped Herb Dipping Plate", time: "5 min", level: "Easy", summary: "Pool generously with flaky sea salt, rosemary, cracked pepper, and warm bread." },
                RecipeIdea { title: "Burrata & Heirloom Salad", time: "8 min", level: "Easy", summary: "Spoon over torn burrata, ripe tomatoes, torn basil, and roasted pine nuts." },
                RecipeIdea { title: "Citrus-Roasted Sea Bass", time: "22 min", level: "Medium", summary: "Finish oven-roasted fish right before serving with bright finishing drizzle." },
            ],
        }
    } else if any_in(lower, &["matcha", "tea", "oolong", "sencha", "earl grey", "darjeeling", "assam", "chamomile", "pu-erh", "jasmine", "chai", "gyokuro", "white tea"]) {
        let is_matcha = lower.contains("matcha");
        FamilySpec {
            id_tag: "TEA",
            is_veg: true,
            base_expiry: if is_matcha { 240 } else { 420 },
            expiry_span: 120,
            unseal_note: "Seal tight inside cool tin away from light; enjoy peak emerald aroma within 60 days",
            freshness_tpl: "Nitrogen-flushed first-flush harvest; peak leaf aroma holds {} days sealed.",
            base: if is_matcha {
                NutritionTable { calories: 298, protein: 28.4, carbs: 37.6, fat: 4.4, fiber: 33.8 }
            } else {
                NutritionTable { calories: 16, protein: 1.4, carbs: 3.0, fat: 0.2, fiber: 0.8 }
            },
            serving_g: if is_matcha { 2.0 } else { 3.0 },
            serving_lbl: if is_matcha { "2 g whisked bowl" } else { "3 g loose leaf (200 ml brew)" },
            default_qty: if is_matcha { 50.0 } else { 100.0 },
            default_unit: "g",
            months: [false, false, true, true, true, true, true, true, false, false, false, false],
            season_note: "Spring first-flush pluckings (March–August) deliver maximum sweet umami & aroma",
            allergens: "No declared allergens. Pure single-origin tea leaves.",
            has_allergen: false,
            farming: if is_matcha { "Shade-grown 21 days under reed screens, steamed, deveined, and granite stone-milled slowly." } else { "Hand-plucked two-leaves-and-a-bud from high-elevation organic garden slopes." },
            chem_free: "Zero synthetic pesticides, heavy-metal residue, artificial jasmine perfume, or dust fillers.",
            return_policy: "Returnable unopened in original foil pouch/tin within 14 days.",
            metric_defs: [
                ("L-Theanine", if is_matcha { 26.0 } else { 14.0 }, "mg/g", "Smooth calm-focus amino acid", 30.0),
                ("First-Flush", 96.0, "%", "Whole tender spring leaf grade", 100.0),
                ("Chlorophyll", if is_matcha { 14.8 } else { 8.4 }, "mg/g", "Fresh vibrant leaf brightness", 18.0),
            ],
            chemicals: [
                ("L-Theanine", if is_matcha { "26 mg/g" } else { "14 mg/g" }, "Alpha-wave calm focus compound"),
                ("EGCG Catechins", "112 mg/g", "Potent green-leaf polyphenols"),
                ("Natural Caffeine", "28 mg/g", "Sustained jitter-free energy"),
            ],
            certs: [
                ("JAS", if is_matcha { "Ceremonial Uji Grade" } else { "Single-Estate Whole Leaf" }, "Heritage Tea Guild", "2027-08-31"),
                ("ORG", "Organic High-Altitude", "Global Organic Alliance", "2027-05-31"),
                ("MET", "Heavy-Metal Cleared", "International Food Safety Board", "2027-02-28"),
            ],
            serving_guide: ServingGuide {
                temp: if is_matcha { "Whisk at 72–76°C in a pre-warmed bowl" } else { "Steep 2–3 minutes at 80–90°C (never scorch delicate leaves)" },
                tip: "Use soft filtered water and re-steep whole leaves 2–3 times to taste evolving floral layers.",
                pairings: ["Shortbread or wagashi", "Raw floral honey", "Toasted almond pastries"],
            },
            recipes: [
                RecipeIdea { title: "Silky Ceremonial Latte", time: "5 min", level: "Easy", summary: "Whisk sifted tea with warm splash of water, pour over velvety oat or A2 milk." },
                RecipeIdea { title: "Cold-Brew Citrus Infusion", time: "10 min", level: "Easy", summary: "Steep chilled 6 hours in spring water with a twist of yuzu or orange peel." },
                RecipeIdea { title: "White Chocolate Tea Truffles", time: "35 min", level: "Medium", summary: "Dust silky chilled white-chocolate ganache squares in vibrant stone-milled leaf." },
            ],
        }
    } else if any_in(lower, &["coffee", "espresso", "arabica", "roast", "bourbon", "geisha", "typica"]) {
        FamilySpec {
            id_tag: "COF",
            is_veg: true,
            base_expiry: 180,
            expiry_span: 90,
            unseal_note: "Store in airtight valve bag at room temp; peak crema & bloom within 30 days",
            freshness_tpl: "Small-batch roasted to order and valve-sealed; optimal peak lasts {} days.",
            base: NutritionTable { calories: 22, protein: 1.8, carbs: 2.2, fat: 0.9, fiber: 0.6 },
            serving_g: 15.0,
            serving_lbl: "15 g grounds (250 ml pour-over)",
            default_qty: 250.0,
            default_unit: "g",
            months: [true, true, true, true, false, false, false, false, false, false, true, true],
            season_note: "Fresh crop harvest arrives November through April for peak fruit aromatics",
            allergens: "No declared allergens. 100% single-estate roasted coffee beans.",
            has_allergen: false,
            farming: "Shade-grown under native canopy above 1,400m; washed and raised-bed sun-dried.",
            chem_free: "Zero chicory fillers, synthetic aroma oils, mold mycotoxins, or dark-roast charring.",
            return_policy: "Unopened valve bags eligible for return/exchange within 14 days.",
            metric_defs: [
                ("Q-Cup Score", 88.5, "/100", "SCA specialty grading result", 100.0),
                ("Roast Dev", 15.4, "%", "Balanced sweetness & origin clarity", 22.0),
                ("Elevation", 1620.0, "m", "Slow-ripened dense highland bean", 2200.0),
            ],
            chemicals: [
                ("Chlorogenic Acids", "48 mg/g", "Bright natural roast antioxidants"),
                ("Trigonelline", "9.6 mg/g", "Caramel-floral aroma precursor"),
                ("Caffeine", "13.2 mg/g", "Clean natural alertness compound"),
            ],
            certs: [
                ("SCA", "Specialty Grade 86+", "Specialty Coffee Guild", "2027-07-31"),
                ("DIR", "Direct-Trade Farm Lot", "Ethical Growers Board", "2027-10-31"),
                ("ORG", "Shade-Grown Clean", "Global Organic Alliance", "2027-03-31"),
            ],
            serving_guide: ServingGuide {
                temp: "Brew at 92–94°C with 1:16 ratio (15 g beans : 240 ml water)",
                tip: "Grind fresh seconds before brewing and bloom 45 seconds to release sweet CO2 aromatics.",
                pairings: ["70% dark cacao square", "Buttery almond croissant", "Cardamom shortbread"],
            },
            recipes: [
                RecipeIdea { title: "Hand-Poured V60 Filter", time: "4 min", level: "Easy", summary: "Spiral-pour 93°C water in three pulses for crisp floral sweetness." },
                RecipeIdea { title: "Velvet Cold-Brew Concentrate", time: "10 min", level: "Easy", summary: "Steep coarse grounds 14 hours cold, dilute over clear ice with orange peel." },
                RecipeIdea { title: "Espresso Affogato", time: "3 min", level: "Easy", summary: "Drown a scoop of cold vanilla bean gelato with a hot syrupy shot." },
            ],
        }
    } else if any_in(lower, &["chocolate", "cacao", "couverture", "cocoa", "ganache", "praline", "cognac"]) {
        FamilySpec {
            id_tag: "CAC",
            is_veg: true,
            base_expiry: 270,
            expiry_span: 120,
            unseal_note: "Store cool & dry at 16–20°C away from strong odors; avoid refrigeration",
            freshness_tpl: "Stone-conched single-estate batch; temper & snap stay pristine for {} days.",
            base: NutritionTable { calories: 542, protein: 7.8, carbs: 41.5, fat: 37.2, fiber: 9.6 },
            serving_g: 25.0,
            serving_lbl: "25 g tasting squares",
            default_qty: 100.0,
            default_unit: "g",
            months: ALL_YR,
            season_note: "Crafted fresh year-round from fermented dry-season cacao lots",
            allergens: "Contains: Soy lecithin trace (optional); processed near tree nuts & dairy.",
            has_allergen: true,
            farming: "Heirloom Criollo/Trinitario pods fermented in wooden boxes 6 days and stone-ground 48 hours.",
            chem_free: "Zero palm oil substitutes, PGPR emulsifiers, artificial vanillin, or wax glaze.",
            return_policy: "Shipped in insulated cool-pack; instant refund if melted on arrival.",
            metric_defs: [
                ("Cacao Purity", 72.0, "%", "Single-origin bean mass & butter", 100.0),
                ("Flavanols", 640.0, "mg", "Heart-friendly antioxidants/100g", 900.0),
                ("Conch Time", 48.0, "hr", "Velvety micron particle finish", 72.0),
            ],
            chemicals: [
                ("Flavanols", "640 mg/100g", "High polyphenol antioxidant load"),
                ("Theobromine", "490 mg/100g", "Smooth mood-lifting alkaloid"),
                ("Magnesium", "228 mg/100g", "Essential relaxation mineral"),
            ],
            certs: [
                ("FCA", "Fine Flavor Cacao", "Fine Cacao Institute", "2027-08-31"),
                ("FT", "Direct Fair Trade", "Ethical Growers Board", "2027-12-31"),
                ("ISO", "Heavy-Metal Screened", "International Food Safety Board", "2027-05-31"),
            ],
            serving_guide: ServingGuide {
                temp: "Savor at 20–22°C — let a square melt slowly instead of chewing",
                tip: "Listen for the crisp audible snap when breaking; that confirms proper cocoa-butter temper.",
                pairings: ["Single-origin espresso", "Toasted hazelnuts & sea salt", "Late-harvest ruby wine"],
            },
            recipes: [
                RecipeIdea { title: "Parisian Drinking Chocolate", time: "8 min", level: "Easy", summary: "Whisk finely chopped squares into hot milk with a pinch of flaky salt." },
                RecipeIdea { title: "Two-Ingredient Sea Salt Ganache", time: "15 min", level: "Easy", summary: "Emulsify equal parts warm cream and chopped cacao; chill and dust cocoa." },
                RecipeIdea { title: "Olive Oil Dark Bark", time: "20 min", level: "Easy", summary: "Spread melted temper thin with roasted pistachios, dried figs, and citrus zest." },
            ],
        }
    } else if any_in(lower, &["turmeric", "pepper", "cardamom", "cinnamon", "clove", "cumin", "paprika", "vanilla", "nutmeg", "star anise", "sumac", "spice", "masala", "fennel", "coriander"]) {
        FamilySpec {
            id_tag: "SPC",
            is_veg: true,
            base_expiry: 365,
            expiry_span: 240,
            unseal_note: "Keep airtight in cool dark cupboard; grind whole spices right before cooking",
            freshness_tpl: "Single-region high-oil harvest sealed nitrogen-fresh for {} days.",
            base: NutritionTable { calories: 306, protein: 10.2, carbs: 56.5, fat: 6.4, fiber: 19.2 },
            serving_g: 5.0,
            serving_lbl: "5 g (1 tsp)",
            default_qty: 100.0,
            default_unit: "g",
            months: ALL_YR,
            season_note: "Freshly sun-dried lots rotated seasonally directly from spice estates",
            allergens: "No declared allergens. Single-estate pure spice.",
            has_allergen: false,
            farming: "Intercropped heritage spice vines & rhizomes dried on clean elevated mats without smoke kilns.",
            chem_free: "Zero lead chromate, sawdust fillers, artificial colors, steam irradiation, or anti-caking silica.",
            return_policy: "Unopened sealed jar/tin eligible for return within 14 days.",
            metric_defs: [
                ("Volatile Oil", 4.1, "%", "Concentrated natural essential oils", 6.0),
                ("Purity Assay", 99.6, "%", "Zero stalk, husk, or starch filler", 100.0),
                ("Moisture", 9.2, "%", "Mold-free crisp aromatic cure", 12.0),
            ],
            chemicals: [
                ("Essential Oils", "4.1% w/w", "Intense aroma terpene fraction"),
                ("Polyphenols", "310 mg/100g", "Botanical antioxidant richness"),
                ("Active Ester", "1.6% w/w", "Signature flavor compound"),
            ],
            certs: [
                ("ISO", "ISO Grade-1 Spice", "Spice Quality Authority", "2027-10-31"),
                ("ORG", "Organic Intercropped", "Global Organic Alliance", "2027-06-30"),
                ("NON", "Non-Irradiated Whole", "International Food Safety Board", "2027-04-30"),
            ],
            serving_guide: ServingGuide {
                temp: "Dry-toast 45 seconds in medium pan or bloom in warm ghee/oil",
                tip: "Blooming spices in fat releases fat-soluble volatile oils for dramatically deeper fragrance.",
                pairings: ["Warm ghee & garlic", "Slow-simmered dals & curries", "Spiced baked orchard fruit"],
            },
            recipes: [
                RecipeIdea { title: "Tempered Tadka Finishing Oil", time: "5 min", level: "Easy", summary: "Crackle whole spice gently in warm ghee with curry leaves and chili." },
                RecipeIdea { title: "Golden Spiced Milk", time: "8 min", level: "Easy", summary: "Simmer gently with crushed ginger, raw honey, and pinch of black pepper." },
                RecipeIdea { title: "Aromatic Dry Rub", time: "10 min", level: "Easy", summary: "Mortar-grind with flaky sea salt and orange zest for roasted vegetables." },
            ],
        }
    } else if any_in(lower, &["almond", "walnut", "cashew", "pistachio", "macadamia", "hazelnut", "pecan", "pine nut", "nut"]) {
        FamilySpec {
            id_tag: "NUT",
            is_veg: true,
            base_expiry: 210,
            expiry_span: 120,
            unseal_note: "Store airtight in cool dark pantry or refrigerate to preserve sweet natural oils",
            freshness_tpl: "Cold-stored raw orchard harvest packed vacuum-fresh for {} days.",
            base: NutritionTable { calories: 598, protein: 18.2, carbs: 16.4, fat: 51.6, fiber: 8.8 },
            serving_g: 30.0,
            serving_lbl: "30 g handful",
            default_qty: 250.0,
            default_unit: "g",
            months: [true, true, false, false, false, false, false, false, true, true, true, true],
            season_note: "New-crop orchard cracking runs September through February for peak crispness",
            allergens: "Contains: Tree Nuts.",
            has_allergen: true,
            farming: "Sun-ripened single-orchard nuts cracked gently with low-temp air curing (no oil frying).",
            chem_free: "Zero sulfur dioxide, artificial butter flavor, palm oil roasting, or aflatoxin contamination.",
            return_policy: "Sealed pouches returnable within 14 days; instant replacement if stale or torn.",
            metric_defs: [
                ("Oil Freshness", 0.4, "PV", "Ultra-low peroxide (zero rancidity)", 2.0),
                ("Whole Kernels", 96.0, "%", "Unbroken jumbo orchard grade", 100.0),
                ("Moisture", 4.1, "%", "Clean crisp snap profile", 6.5),
            ],
            chemicals: [
                ("Vitamin E", "21 mg/100g", "Fat-soluble cell antioxidant"),
                ("Magnesium", "240 mg/100g", "Nerve & energy cofactor"),
                ("Plant Sterols", "152 mg/100g", "Heart-supportive phytonutrients"),
            ],
            certs: [
                ("AFT", "Aflatoxin-Free Tested", "International Food Safety Board", "2027-06-30"),
                ("ORC", "Jumbo Orchard Grade", "Global Nut Council", "2027-09-30"),
                ("RAW", "Low-Temp Unfried", "Global Organic Alliance", "2027-04-30"),
            ],
            serving_guide: ServingGuide {
                temp: "Snack raw or dry-toast 4 min at 160°C for richer nutty oils",
                tip: "Add toasted nuts at the very end of salads and bowls so they retain crisp crunch.",
                pairings: ["Dark 70% chocolate", "Fresh figs & soft goat cheese", "Warm spiced oatmeal"],
            },
            recipes: [
                RecipeIdea { title: "Homemade Stone-Ground Butter", time: "12 min", level: "Easy", summary: "Blend gently toasted nuts with flaky sea salt until glossy and pourable." },
                RecipeIdea { title: "Rosemary Sea-Salt Snack Mix", time: "15 min", level: "Easy", summary: "Toss warm kernels with a drizzle of olive oil, chopped rosemary, and chili." },
                RecipeIdea { title: "Crisp Herb Nut Gremolata", time: "8 min", level: "Easy", summary: "Pulse coarsely with parsley and lemon zest to crown roasted vegetables." },
            ],
        }
    } else if any_in(lower, &["sourdough", "baguette", "brioche", "focaccia", "ciabatta", "bread", "rye", "loaf", "boule", "batard", "croissant", "bun"]) {
        FamilySpec {
            id_tag: "BRD",
            is_veg: true,
            base_expiry: 3,
            expiry_span: 2,
            unseal_note: "Keep cut-side down wrapped in linen; slice & freeze extra for up to 30 days",
            freshness_tpl: "Baked fresh before dawn and dispatched warm-cooled; best eaten within {} days.",
            base: NutritionTable { calories: 258, protein: 9.1, carbs: 49.4, fat: 2.9, fiber: 4.4 },
            serving_g: 45.0,
            serving_lbl: "1 thick slice (45 g)",
            default_qty: 400.0,
            default_unit: "g",
            months: ALL_YR,
            season_note: "Baked fresh daily from stone-milled seasonal grains",
            allergens: "Contains: Wheat / Gluten (some variants may contain dairy or sesame).",
            has_allergen: true,
            farming: "Wild 36-hour cold-fermented levain using unbleached heirloom stone-milled wheat flour.",
            chem_free: "Zero potassium bromate, azodicarbonamide, calcium propionate, or commercial sugar dough conditioners.",
            return_policy: "Fresh daily bake; non-returnable unless crushed or incorrect loaf (instant refund).",
            metric_defs: [
                ("Ferment Time", 36.0, "hr", "Wild starter digestibility rest", 48.0),
                ("Hydration", 78.0, "%", "Open airy honeycomb crumb", 88.0),
                ("Whole Grain", 42.0, "%", "Stone-ground bran & germ share", 100.0),
            ],
            chemicals: [
                ("Lactic Acids", "0.48% w/w", "Gentle slow-ferment digestibility"),
                ("Vitamin B1", "0.35 mg/100g", "Whole-grain thiamine"),
                ("Resistant Starch", "2.9 g/100g", "Prebiotic gut-friendly fiber"),
            ],
            certs: [
                ("LEV", "Wild Levain Fermented", "Artisan Bakers Guild", "2027-05-31"),
                ("MIL", "Stone-Milled Unbleached", "Heritage Grain Board", "2027-07-31"),
                ("ISO", "Clean-Label Daily Bake", "International Food Safety Board", "2027-03-31"),
            ],
            serving_guide: ServingGuide {
                temp: "Refresh whole loaf 5 min at 190°C for crackling crust",
                tip: "Sprinkle a few drops of water on day-two crust before oven warming to revive bakery crunch.",
                pairings: ["Cultured sea-salt butter", "Extra-virgin olive oil & dukkah", "Avocado & soft eggs"],
            },
            recipes: [
                RecipeIdea { title: "Whipped Ricotta Tartine", time: "5 min", level: "Easy", summary: "Grill thick slice in olive oil; top with lemon ricotta, basil, and chili." },
                RecipeIdea { title: "Pan Con Tomate", time: "6 min", level: "Easy", summary: "Rub toasted crust with raw garlic, grate ripe tomato, drizzle EVOO & salt." },
                RecipeIdea { title: "Crispy Garlic Croutons", time: "14 min", level: "Easy", summary: "Cube day-two loaf, toss in olive oil and thyme, bake golden for soups." },
            ],
        }
    } else if any_in(lower, &["spaghetti", "penne", "rigatoni", "tagliatelle", "fusilli", "farfalle", "fettuccine", "orzo", "gnocchi", "linguine", "pasta", "macaroni"]) {
        FamilySpec {
            id_tag: "PST",
            is_veg: true,
            base_expiry: 540,
            expiry_span: 180,
            unseal_note: "Keep dry sealed jar in cool cupboard after opening",
            freshness_tpl: "Bronze-die extruded & slow air-dried 36 hrs; pantry shelf life is {} days.",
            base: NutritionTable { calories: 358, protein: 13.0, carbs: 71.8, fat: 1.7, fiber: 3.6 },
            serving_g: 85.0,
            serving_lbl: "85 g dry portion",
            default_qty: 500.0,
            default_unit: "g",
            months: ALL_YR,
            season_note: "Crafted year-round from single-harvest high-protein durum semolina",
            allergens: "Contains: Durum Wheat (Gluten).",
            has_allergen: true,
            farming: "Coarse-milled heirloom durum wheat kneaded with mountain spring water and pressed through bronze dies.",
            chem_free: "Zero artificial yellow dye, high-heat tunnel drying, enriched bleach, or glyphosate.",
            return_policy: "Unopened box eligible for return within 14 days; refund on crushed packages.",
            metric_defs: [
                ("Durum Protein", 13.4, "%", "Springy true al-dente chew", 16.0),
                ("Air-Dry Time", 36.0, "hr", "Low-temp nutrient preservation", 48.0),
                ("Bronze Grip", 95.0, "%", "Micro-rough sauce-clinging texture", 100.0),
            ],
            chemicals: [
                ("Gliadin Matrix", "13 g/100g", "Structured durum wheat protein"),
                ("Folate B9", "45 mcg/100g", "Natural grain vitamin"),
                ("Selenium", "51 mcg/100g", "Trace antioxidant mineral"),
            ],
            certs: [
                ("BRZ", "Bronze-Die Extruded", "Italian Pasta Guild", "2027-09-30"),
                ("SEM", "Non-GMO High-Protein", "Heritage Grain Board", "2027-06-30"),
                ("ISO", "Slow-Dried Verified", "International Food Safety Board", "2027-08-31"),
            ],
            serving_guide: ServingGuide {
                temp: "Boil in generously salted rolling water (10 g salt per liter)",
                tip: "Pull 90 seconds early and finish tossing in the sauce pan with a ladle of starchy cooking water.",
                pairings: ["Aged Parmigiano-Reggiano", "San Marzano basil sauce", "Freshly cracked black pepper"],
            },
            recipes: [
                RecipeIdea { title: "15-Min Lemon Garlic Butter", time: "15 min", level: "Easy", summary: "Emulsify starchy pasta water with cold butter, lemon zest, and Parmigiano." },
                RecipeIdea { title: "Charred Tomato & Basil", time: "20 min", level: "Easy", summary: "Blister sweet cherry tomatoes in olive oil with torn basil and garlic." },
                RecipeIdea { title: "Brown-Butter Sage & Walnut", time: "18 min", level: "Medium", summary: "Toss ribbons in nutty foaming butter, crispy sage leaves, and toasted nuts." },
            ],
        }
    } else if any_in(lower, &["cookie", "biscuit", "shortbread", "snap", "macaron", "wafer", "brownie", "sable", "madeleine"]) {
        FamilySpec {
            id_tag: "BKT",
            is_veg: true,
            base_expiry: 45,
            expiry_span: 45,
            unseal_note: "Store in airtight tin at room temp; enjoy peak snap within 7 days of opening",
            freshness_tpl: "Small-batch butter baked & sealed in lined tin; best within {} days.",
            base: NutritionTable { calories: 452, protein: 6.2, carbs: 59.8, fat: 20.6, fiber: 2.9 },
            serving_g: 30.0,
            serving_lbl: "30 g (2 pieces)",
            default_qty: 200.0,
            default_unit: "g",
            months: ALL_YR,
            season_note: "Small-batch baked fresh every week year-round",
            allergens: "Contains: Wheat (Gluten), Milk (Butter). May contain tree nuts.",
            has_allergen: true,
            farming: "Baked with cultured pasture butter, unbleached heritage flour, and whole vanilla bean seeds.",
            chem_free: "Zero margarine, hydrogenated palm fat, TBHQ preservatives, or artificial flavor essences.",
            return_policy: "Unopened sealed tin returnable within 14 days; instant credit if severely crumbled.",
            metric_defs: [
                ("Cultured Butter", 26.0, "%", "Real dairy butterfat richness", 35.0),
                ("Snap Crispness", 93.0, "%", "Clean delicate bakery bake", 100.0),
                ("Refined Sugar", 21.0, "%", "Restrained balanced sweetness", 35.0),
            ],
            chemicals: [
                ("Butterfat", "15 g/100g", "Natural cultured dairy richness"),
                ("Vanillin Bean", "14 mg/100g", "True Madagascar pod aroma"),
                ("Grain Minerals", "1.2 g/100g", "Trace iron & potassium"),
            ],
            certs: [
                ("ART", "Small-Batch Bakery", "Artisan Confectionery Guild", "2027-04-30"),
                ("CLN", "Zero Trans Fat", "International Food Safety Board", "2027-06-30"),
                ("PUR", "Real Butter Certified", "Global Dairy Alliance", "2027-07-31"),
            ],
            serving_guide: ServingGuide {
                temp: "Serve at room temp or warm gently 3 min at 150°C",
                tip: "Pair with unsweetened espresso or Darjeeling tea to balance the buttery richness.",
                pairings: ["Hot Darjeeling or Assam tea", "Fresh berries & whipped cream", "Dark espresso shot"],
            },
            recipes: [
                RecipeIdea { title: "Crumbled Gelato Sundae", time: "3 min", level: "Easy", summary: "Scatter toasted crumbs over vanilla bean gelato with espresso drizzle." },
                RecipeIdea { title: "Quick Berry Cheesecake Cup", time: "10 min", level: "Easy", summary: "Layer crushed base under lemon-whipped mascarpone and fresh compote." },
                RecipeIdea { title: "Warm Dipping Platter", time: "5 min", level: "Easy", summary: "Serve alongside melted 70% dark chocolate ganache and flaky salt." },
            ],
        }
    } else if any_in(lower, &["chip", "puff", "popcorn", "crisp", "seaweed", "cracker", "pretzel", "nacho", "snack"]) {
        FamilySpec {
            id_tag: "SNK",
            is_veg: true,
            base_expiry: 90,
            expiry_span: 60,
            unseal_note: "Clip pouch airtight after opening; best crisp crunch within 3 days",
            freshness_tpl: "Nitrogen-flushed small-kettle batch; guaranteed crunch for {} days sealed.",
            base: NutritionTable { calories: 428, protein: 7.5, carbs: 55.2, fat: 18.8, fiber: 5.6 },
            serving_g: 30.0,
            serving_lbl: "30 g snack bowl",
            default_qty: 120.0,
            default_unit: "g",
            months: ALL_YR,
            season_note: "Roasted/kettle-cooked in weekly small lots year-round",
            allergens: "Check pack for sesame/soy/dairy seasoning. Zero artificial MSG.",
            has_allergen: false,
            farming: "Thin-cut whole tubers/grains kettle-cooked gently in cold-pressed sunflower or olive oil.",
            chem_free: "Zero MSG, TBHQ, palm olein, artificial orange dyes, or high-fructose glazes.",
            return_policy: "Returnable unopened within 14 days; instant replacement if bag arrives punctured.",
            metric_defs: [
                ("Kettle Temp", 162.0, "°C", "Low-temp clean golden crisp", 190.0),
                ("Sodium Balance", 410.0, "mg", "Light sea-salt seasoning/100g", 800.0),
                ("Oil Purity", 98.0, "%", "Fresh single-press cooking oil", 100.0),
            ],
            chemicals: [
                ("Trace Electrolytes", "410 mg/100g", "Unrefined sea-salt minerals"),
                ("Resistant Starch", "4.0 g/100g", "Slow-release crisp carbohydrate"),
                ("Dietary Fiber", "5.6 g/100g", "Whole-slice natural roughage"),
            ],
            certs: [
                ("KTL", "Small-Lot Kettle", "Clean Snack Alliance", "2027-05-31"),
                ("ZTF", "Zero Trans Fat", "International Food Safety Board", "2027-08-31"),
                ("NON", "Non-GMO Whole Crop", "Global Organic Alliance", "2027-04-30"),
            ],
            serving_guide: ServingGuide {
                temp: "Serve straight from pack at room temperature",
                tip: "Pair crisp salty notes with cool herb yogurt dip or tangy citrus salsa.",
                pairings: ["Whipped feta & lemon dip", "Chilled kombucha", "Fresh guacamole & lime"],
            },
            recipes: [
                RecipeIdea { title: "Loaded Party Board", time: "5 min", level: "Easy", summary: "Fan around bowls of whipped ricotta, olives, hummus, and cherry tomatoes." },
                RecipeIdea { title: "Crispy Salad Topper", time: "2 min", level: "Easy", summary: "Crush lightly over chopped greens for instant golden savory crunch." },
                RecipeIdea { title: "Chili-Lime Street Bowl", time: "4 min", level: "Easy", summary: "Sprinkle with fresh lime juice, red onion, cilantro, and roasted chaat spice." },
            ],
        }
    } else if any_in(lower, &["rice", "quinoa", "dal", "lentil", "millet", "barley", "farro", "buckwheat", "chickpea", "bean", "rajma", "moong", "chana", "oats", "granola", "muesli", "grain"]) {
        let is_oats = any_in(lower, &["oats", "granola", "muesli"]);
        FamilySpec {
            id_tag: if is_oats { "OAT" } else { "GRN" },
            is_veg: true,
            base_expiry: if is_oats { 180 } else { 365 },
            expiry_span: 150,
            unseal_note: "Transfer to dry airtight glass jar; keep away from moisture",
            freshness_tpl: "Unpolished single-harvest crop vacuum-packed fresh; keeps {} days sealed.",
            base: if is_oats {
                NutritionTable { calories: 384, protein: 12.6, carbs: 63.4, fat: 8.4, fiber: 10.2 }
            } else {
                NutritionTable { calories: 342, protein: 14.8, carbs: 63.0, fat: 2.2, fiber: 9.8 }
            },
            serving_g: 60.0,
            serving_lbl: "60 g dry serving",
            default_qty: 500.0,
            default_unit: "g",
            months: ALL_YR,
            season_note: "Aged properly 6–12 months post-harvest for fluffiest aromatic cooking",
            allergens: if is_oats { "Naturally gluten-free; packed in facility handling wheat & nuts." } else { "No declared allergens. Whole unpolished grain/legume." },
            has_allergen: false,
            farming: "Heirloom open-pollinated seed grown in rain-fed crop rotation with natural compost.",
            chem_free: "Zero artificial talc polishing, glyphosate desiccation, bleaching, or chemical fumigation.",
            return_policy: "Unopened sealed packs eligible for return within 14 days.",
            metric_defs: [
                ("Aging Period", 12.0, "mo", "Cured for light non-sticky grains", 24.0),
                ("Whole Bran", 97.0, "%", "Nutrient-rich outer layer retained", 100.0),
                ("Broken Ratio", 1.8, "%", "Whole intact long-grain purity", 5.0),
            ],
            chemicals: [
                ("Beta-Glucan / Fiber", "9.8 g/100g", "Steady blood-sugar soluble fiber"),
                ("Plant Protein", "14.2 g/100g", "Essential amino acid complex"),
                ("Iron & Folate", "3.4 mg/100g", "Natural energy micronutrients"),
            ],
            certs: [
                ("ORG", "Organic Heritage Seed", "Global Organic Alliance", "2027-10-31"),
                ("GLP", "Glyphosate-Free Lab", "International Food Safety Board", "2027-07-31"),
                ("WHG", "100% Unpolished Whole", "Heritage Grain Board", "2027-09-30"),
            ],
            serving_guide: ServingGuide {
                temp: "Rinse 2× and soak 20 minutes before simmering",
                tip: "Rest covered 8 minutes off-heat before fluffing with a fork for separate, fragrant grains.",
                pairings: ["Tempered ghee & cumin", "Roasted seasonal veggies", "Cool cucumber mint raita"],
            },
            recipes: [
                RecipeIdea { title: "One-Pot Herbed Pilaf", time: "25 min", level: "Easy", summary: "Toast briefly in olive oil with garlic, bay leaf, and vegetable broth." },
                RecipeIdea { title: "Warm Harvest Grain Bowl", time: "20 min", level: "Easy", summary: "Layer cooked grains with avocado, roasted squash, greens, and tahini." },
                RecipeIdea { title: "Slow-Simmered Comfort Dal", time: "35 min", level: "Medium", summary: "Simmer tender until creamy, crown with sizzling cumin-garlic ghee." },
            ],
        }
    } else if any_in(lower, &["jam", "spread", "marmalade", "compote", "conserve", "preserve", "jelly", "chutney"]) {
        FamilySpec {
            id_tag: "JAM",
            is_veg: true,
            base_expiry: 270,
            expiry_span: 120,
            unseal_note: "Refrigerate after opening at 2–6°C; use clean dry spoon & finish in 30 days",
            freshness_tpl: "Copper-pan small batch with 70% whole fruit; sealed jar holds {} days.",
            base: NutritionTable { calories: 214, protein: 0.7, carbs: 52.8, fat: 0.2, fiber: 2.6 },
            serving_g: 20.0,
            serving_lbl: "20 g (1 generous tbsp)",
            default_qty: 250.0,
            default_unit: "g",
            months: ALL_YR,
            season_note: "Cooked fresh during each fruit's peak orchard harvest window",
            allergens: "No declared allergens (fruit, cane sugar, lemon juice, natural pectin).",
            has_allergen: false,
            farming: "Ripe ugly-grade heirloom orchard fruit slow-reduced in small copper kettles.",
            chem_free: "Zero high-fructose corn syrup, synthetic pectin, sodium benzoate, or food coloring.",
            return_policy: "Returnable unopened within 14 days; instant replacement if glass lid pops.",
            metric_defs: [
                ("Fruit Content", 72.0, "%", "Whole fruit per 100g finished jar", 100.0),
                ("Brix Level", 56.0, "°Bx", "Balanced fruit-forward sweetness", 70.0),
                ("Natural Pectin", 1.5, "g", "Clean apple/citrus gel set", 2.5),
            ],
            chemicals: [
                ("Fruit Pectin", "1.5 g/100g", "Gentle soluble fruit fiber"),
                ("Anthocyanins", "44 mg/100g", "Jewel-toned antioxidants"),
                ("Organic Acids", "0.9% w/w", "Natural bright finish"),
            ],
            certs: [
                ("FRT", "70%+ Whole Fruit", "Artisan Preserves Guild", "2027-07-31"),
                ("CLN", "Zero Corn Syrup", "International Food Safety Board", "2027-04-30"),
                ("ORG", "Organic Orchard Crop", "Global Organic Alliance", "2027-09-30"),
            ],
            serving_guide: ServingGuide {
                temp: "Serve at cool room temp so fruit aromatics bloom",
                tip: "Spoon over sharp aged cheese or Greek yogurt for an instant cafe dessert.",
                pairings: ["Warm buttered sourdough", "Aged Brie or Manchego", "Creamy skyr & granola"],
            },
            recipes: [
                RecipeIdea { title: "Brie & Preserve Puff Tart", time: "18 min", level: "Easy", summary: "Spoon over sliced brie on puff pastry, bake bubbly, finish with thyme." },
                RecipeIdea { title: "Glazed Overnight Oats", time: "5 min", level: "Easy", summary: "Swirl a spoonful over chilled vanilla oats and toasted almonds." },
                RecipeIdea { title: "Sweet-Tart Pan Glaze", time: "10 min", level: "Easy", summary: "Whisk with balsamic and warm stock for glossy roasted veg or protein glaze." },
            ],
        }
    } else if any_in(lower, &["juice", "elixir", "press", "smoothie", "cider", "kombucha", "tonic", "drink", "soda", "sparkling"]) {
        FamilySpec {
            id_tag: "BEV",
            is_veg: true,
            base_expiry: 5,
            expiry_span: 14,
            unseal_note: "Shake gently; keep chilled at 2–4°C & consume within 24 hours after opening",
            freshness_tpl: "Hydraulic cold-pressed with zero heat pasteurization; chilled life is {} days.",
            base: NutritionTable { calories: 46, protein: 0.6, carbs: 10.8, fat: 0.1, fiber: 0.9 },
            serving_g: 250.0,
            serving_lbl: "250 ml glass bottle",
            default_qty: 250.0,
            default_unit: "ml",
            months: ALL_YR,
            season_note: "Pressed daily using peak-season orchard & garden harvests",
            allergens: "No declared allergens. 100% pure botanical press.",
            has_allergen: false,
            farming: "Slow hydraulic cold-press extracts maximum enzymes without oxygen-spinning blades.",
            chem_free: "Zero concentrate reconstitution, refined white sugar, sulfites, or synthetic flavors.",
            return_policy: "Non-returnable chilled beverage; instant refund if seal popped or bottle warm.",
            metric_defs: [
                ("Vit C Load", 48.0, "mg", "Live unheated antioxidant/100ml", 80.0),
                ("Juice Brix", 11.4, "°Bx", "Pure natural fruit sweetness", 16.0),
                ("Press Temp", 6.0, "°C", "Cold hydraulic extraction", 18.0),
            ],
            chemicals: [
                ("Vitamin C", "48 mg/100ml", "Immune-supporting ascorbic acid"),
                ("Bioflavonoids", "31 mg/100ml", "Whole-press phytonutrients"),
                ("Potassium", "195 mg/100ml", "Natural hydration electrolyte"),
            ],
            certs: [
                ("CLD", "Hydraulic Cold-Pressed", "Fresh Beverage Council", "2027-05-31"),
                ("ZRC", "Never From Concentrate", "International Food Safety Board", "2027-03-31"),
                ("ORG", "Organic Whole Press", "Global Organic Alliance", "2027-08-31"),
            ],
            serving_guide: ServingGuide {
                temp: "Serve icy cold at 3–5°C over clear ice cubes",
                tip: "Do not dilute — let natural sediment settle and swirl once before sipping.",
                pairings: ["Sprig of fresh mint", "Sparkling mineral water", "Light brunch bowls"],
            },
            recipes: [
                RecipeIdea { title: "Botanical Spritz Mocktail", time: "3 min", level: "Easy", summary: "Top half a chilled glass with soda water, ice, and rosemary sprig." },
                RecipeIdea { title: "Vibrant Vinaigrette Base", time: "4 min", level: "Easy", summary: "Whisk 2 tbsp juice with extra-virgin olive oil, Dijon, and sea salt." },
                RecipeIdea { title: "Frosty Granita Cups", time: "10 min", level: "Easy", summary: "Freeze in shallow tray scraping with a fork every hour for icy crystals." },
            ],
        }
    } else if any_in(lower, &["berry", "berries", "strawberry", "blueberry", "raspberry", "blackberry", "currant", "cranberry", "cherry"]) && !lower.contains("cherry tomato") {
        let is_dried = lower.contains("dried");
        FamilySpec {
            id_tag: "BRY",
            is_veg: true,
            base_expiry: if is_dried { 180 } else { 3 },
            expiry_span: if is_dried { 90 } else { 2 },
            unseal_note: if is_dried {
                "Reseal pouch tightly in cool dry cupboard; stays chewy up to 6 months"
            } else {
                "Do not wash until ready to eat; store dry in vented berry box at 1–3°C"
            },
            freshness_tpl: if is_dried {
                "Gently air-dried whole berries without sulfur; sealed shelf life is {} days."
            } else {
                "Dawn hand-picked fragile berries; peak crispness lasts {} days chilled."
            },
            base: NutritionTable { calories: 54, protein: 1.0, carbs: 12.6, fat: 0.3, fiber: 3.8 },
            serving_g: 100.0,
            serving_lbl: "100 g fresh punnet serving",
            default_qty: 200.0,
            default_unit: "g",
            months: [false, false, false, true, true, true, true, true, true, false, false, false],
            season_note: "Peak sweet orchard berry season spans April through September",
            allergens: "No declared allergens. Whole fresh washed-free orchard fruit.",
            has_allergen: false,
            farming: "Grown in breathable coco-coir raised beds pollinated naturally by bumblebees.",
            chem_free: "Zero synthetic fungicides, wax sprays, or chlorpyrifos residue.",
            return_policy: "Ultra-perishable fresh berries; instant refund/credit within 12 hours if crushed or soft.",
            metric_defs: [
                ("Brix Sweet", 12.8, "°Bx", "Ripe peak-sugar refraction score", 16.0),
                ("Firmness", 94.0, "%", "Plump taut berry skin rating", 100.0),
                ("Harvest Age", 16.0, "hr", "Farm-to-door cold dispatch", 36.0),
            ],
            chemicals: [
                ("Anthocyanins", "178 mg/100g", "Deep jewel berry polyphenols"),
                ("Vitamin C", "44 mg/100g", "Bright natural antioxidant"),
                ("Ellagic Acid", "25 mg/100g", "Cellular protection compound"),
            ],
            certs: [
                ("RES", "Residue-Free Screened", "International Food Safety Board", "2027-04-30"),
                ("ORG", "Bee-Pollinated Organic", "Global Organic Alliance", "2027-07-31"),
                ("CLD", "Dawn-Pick Cold Box", "Fresh Growers Council", "2027-03-31"),
            ],
            serving_guide: ServingGuide {
                temp: "Bring to cool room temp (14°C) 10 min before tasting for sweetest aroma",
                tip: "Rinse quickly right before eating — damp berries soften quickly in the fridge.",
                pairings: ["Thick Greek yogurt & honey", "Dark 70% chocolate shards", "Mascarpone & mint leaves"],
            },
            recipes: [
                RecipeIdea { title: "10-Min Warm Berry Compote", time: "10 min", level: "Easy", summary: "Simmer lightly with splash of lemon juice and honey for pancakes or yogurt." },
                RecipeIdea { title: "Burrata & Balsamic Salad", time: "6 min", level: "Easy", summary: "Toss halved berries with baby arugula, torn burrata, and aged balsamic." },
                RecipeIdea { title: "No-Bake Ricotta Parfait", time: "8 min", level: "Easy", summary: "Layer fresh berries with whipped lemon ricotta and toasted oat crumble." },
            ],
        }
    } else if any_in(lower, &["lemon", "lime", "orange", "grapefruit", "yuzu", "mandarin", "clementine", "tangerine", "pomelo", "citrus"]) {
        FamilySpec {
            id_tag: "CIT",
            is_veg: true,
            base_expiry: 14,
            expiry_span: 10,
            unseal_note: "Store cool pantry 5 days or crisper drawer up to 2–3 weeks; zest unwaxed peel freely",
            freshness_tpl: "Wax-free tree-ripened citrus grove harvest; fresh zest & juice hold {} days.",
            base: NutritionTable { calories: 42, protein: 0.9, carbs: 10.4, fat: 0.2, fiber: 2.4 },
            serving_g: 100.0,
            serving_lbl: "100 g fresh whole fruit",
            default_qty: 500.0,
            default_unit: "g",
            months: [true, true, true, false, false, false, false, false, false, false, true, true],
            season_note: "True winter citrus harvest peaks November through March for highest oil-rich zest",
            allergens: "No declared allergens. Unwaxed whole edible-peel citrus.",
            has_allergen: false,
            farming: "Sun-drenched hillside groves with natural drip irrigation and biodegradable neem pest care.",
            chem_free: "Zero morpholine petroleum wax, imazalil anti-fungal peel dip, or artificial degreening gas.",
            return_policy: "Fresh produce; instant replacement or refund within 24 hours if bruised or dry.",
            metric_defs: [
                ("Juice Yield", 49.0, "%", "Heavy thin-skinned juiciness", 60.0),
                ("Brix / Acid", 11.2, "°Bx", "Balanced vibrant sweet-tart ratio", 15.0),
                ("Peel Oil", 97.0, "%", "Food-safe fragrant unwaxed zest", 100.0),
            ],
            chemicals: [
                ("Ascorbic Acid", "56 mg/100g", "High bioavailable Vitamin C"),
                ("Hesperidin", "45 mg/100g", "White-pith bioflavonoid"),
                ("Citric Acid", "1.2 g/100g", "Natural culinary brightness"),
            ],
            certs: [
                ("WAX", "Unwaxed Edible Peel", "Citrus Growers Alliance", "2027-06-30"),
                ("ORG", "Organic Grove Harvest", "Global Organic Alliance", "2027-09-30"),
                ("BRX", "Peak Brix Inspected", "International Food Safety Board", "2027-03-31"),
            ],
            serving_guide: ServingGuide {
                temp: "Roll firmly on counter at room temp before squeezing for 25% more juice",
                tip: "Grate only the bright colored outer peel before halving — avoid bitter white pith.",
                pairings: ["Roasted fish & olive oil", "Warm honey ginger tea", "Flaky sea salt & avocado"],
            },
            recipes: [
                RecipeIdea { title: "Silky Citrus Vinaigrette", time: "4 min", level: "Easy", summary: "Shake fresh juice, zest, Dijon mustard, raw honey, and EVOO until creamy." },
                RecipeIdea { title: "Charred Citrus Pan Sauce", time: "10 min", level: "Easy", summary: "Caramelize halved fruit in pan juices with butter and fresh thyme." },
                RecipeIdea { title: "Honeyed Zest Ricotta Cake", time: "40 min", level: "Medium", summary: "Fold generous fresh zest into moist olive oil almond sponge." },
            ],
        }
    } else if any_in(lower, &["mango", "dragon fruit", "mangosteen", "papaya", "pineapple", "lychee", "passion", "rambutan", "guava", "kiwi"]) {
        FamilySpec {
            id_tag: "TRP",
            is_veg: true,
            base_expiry: 6,
            expiry_span: 4,
            unseal_note: "Ripen at room temp on paper wrap until fragrant; chill 2 hrs before slicing",
            freshness_tpl: "Tree-matured tropical lot packed in ventilated foam sleeves; peak window {} days.",
            base: NutritionTable { calories: 66, protein: 0.9, carbs: 16.4, fat: 0.3, fiber: 2.7 },
            serving_g: 150.0,
            serving_lbl: "150 g sliced cup",
            default_qty: 500.0,
            default_unit: "g",
            months: [false, false, false, true, true, true, true, false, false, false, false, false],
            season_note: "Prime sun-sweetened tropical peak runs April through July",
            allergens: "No declared allergens. Natural whole tropical fruit.",
            has_allergen: false,
            farming: "Hay-ripened naturally on single-estate orchard trees with zero carbide chambers.",
            chem_free: "Zero calcium carbide artificial ripening, ethylene gas forcing, or wax coatings.",
            return_policy: "Fresh fruit; instant refund/replacement if overripe, damaged, or fermented on delivery.",
            metric_defs: [
                ("Brix Sweet", 18.4, "°Bx", "Natural hay-ripened sugar depth", 24.0),
                ("Fiberless", 95.0, "%", "Silky velvet spoonable flesh", 100.0),
                ("Aroma Peak", 96.0, "%", "Fragrant honey-blossom stem", 100.0),
            ],
            chemicals: [
                ("Beta-Carotene", "680 mcg/100g", "Bright Vitamin A precursor"),
                ("Vitamin C", "45 mg/100g", "Tropical immune antioxidant"),
                ("Enzymes", "34 mg/100g", "Gentle digestive fruit proteases"),
            ],
            certs: [
                ("CFB", "Zero-Carbide Ripened", "Tropical Growers Council", "2027-07-31"),
                ("GI", "Single-Orchard Reserve", "Heritage Fruit Registry", "2027-09-30"),
                ("ORG", "Organic Soil Farmed", "Global Organic Alliance", "2027-05-31"),
            ],
            serving_guide: ServingGuide {
                temp: "Serve chilled at 8–10°C right after slicing",
                tip: "Give gently at the stem; sweet floral perfume at the crown signals exact eating peak.",
                pairings: ["Fresh lime & flaky chili salt", "Coconut sticky rice", "Mint & chilled Greek yogurt"],
            },
            recipes: [
                RecipeIdea { title: "Fresh Chili-Lime Fruit Salsa", time: "8 min", level: "Easy", summary: "Dice fine with red onion, cilantro, jalapeño, and bright lime juice." },
                RecipeIdea { title: "Golden Cardamom Lassi", time: "5 min", level: "Easy", summary: "Blend silky ripe pulp with chilled yogurt, crushed cardamom, and ice." },
                RecipeIdea { title: "Coconut Chia Parfait", time: "10 min", level: "Easy", summary: "Top soaked coconut chia pudding with chilled ribbons and lime zest." },
            ],
        }
    } else if any_in(lower, &["melon", "watermelon", "cantaloupe", "honeydew"]) {
        FamilySpec {
            id_tag: "MEL",
            is_veg: true,
            base_expiry: 7,
            expiry_span: 5,
            unseal_note: "Wrap cut face tightly chilled at 4°C; finish within 3 days of cutting",
            freshness_tpl: "Vine-ripened field harvest tested for hollow crispness; whole life {} days.",
            base: NutritionTable { calories: 34, protein: 0.7, carbs: 8.2, fat: 0.2, fiber: 0.9 },
            serving_g: 200.0,
            serving_lbl: "200 g chilled wedges",
            default_qty: 1000.0,
            default_unit: "g",
            months: [false, false, true, true, true, true, true, true, false, false, false, false],
            season_note: "Sweet sun-warmed vine melons peak from March through August",
            allergens: "No declared allergens. Whole fresh vine fruit.",
            has_allergen: false,
            farming: "Grown in sandy riverbed soil allowing deep sugar concentration and crisp crystalline texture.",
            chem_free: "Zero injected colorants, artificial sweeteners, or ripening hormones.",
            return_policy: "Fresh produce; instant replacement if hollow, under-ripe, or cracked on arrival.",
            metric_defs: [
                ("Core Brix", 12.6, "°Bx", "Non-invasive sweet center rating", 16.0),
                ("Hydration", 91.5, "%", "Bound electrolyte juice content", 95.0),
                ("Crisp Snap", 94.0, "%", "Firm sugar-heart texture", 100.0),
            ],
            chemicals: [
                ("Lycopene", "4.8 mg/100g", "Bright red antioxidant carotenoid"),
                ("L-Citrulline", "195 mg/100g", "Natural muscle recovery amino"),
                ("Electrolytes", "115 mg/100g", "Hydrating potassium & magnesium"),
            ],
            certs: [
                ("BRX", "Brix 12+ Scanned", "Field Growers Alliance", "2027-06-30"),
                ("CLN", "Zero Dye Injection", "International Food Safety Board", "2027-08-31"),
                ("ORG", "Organic Riverbed Lot", "Global Organic Alliance", "2027-05-31"),
            ],
            serving_guide: ServingGuide {
                temp: "Chill whole 3 hours so wedges serve crisp at 6°C",
                tip: "Dust lightly with flaky sea salt and fresh lime to make the sweetness pop.",
                pairings: ["Crumbled salty feta & mint", "Fresh lime & Tajín spice", "Cold sparkling water"],
            },
            recipes: [
                RecipeIdea { title: "Feta, Mint & Lime Cubes", time: "6 min", level: "Easy", summary: "Toss cold cubes with crumbled feta, torn mint, and olive oil drizzle." },
                RecipeIdea { title: "Chilled Summer Agua Fresca", time: "5 min", level: "Easy", summary: "Blend with cold water, lime juice, and a pinch of flaky salt; strain icy." },
                RecipeIdea { title: "Melon & Cucumber Gazpacho", time: "12 min", level: "Easy", summary: "Blend velvety with peeled cucumber, basil, sherry vinegar, and EVOO." },
            ],
        }
    } else if any_in(lower, &["avocado"]) {
        FamilySpec {
            id_tag: "AVO",
            is_veg: true,
            base_expiry: 5,
            expiry_span: 3,
            unseal_note: "Store ripe fruit at 4°C; brush cut half with lemon & wrap tight",
            freshness_tpl: "High-oil highland harvest ripeness-checked before packing; {} days to peak.",
            base: NutritionTable { calories: 164, protein: 2.0, carbs: 8.5, fat: 14.9, fiber: 6.8 },
            serving_g: 75.0,
            serving_lbl: "75 g (½ medium fruit)",
            default_qty: 400.0,
            default_unit: "g",
            months: [false, true, true, true, true, true, true, true, true, true, false, false],
            season_note: "Creamy high-oil highland lots peak February through October",
            allergens: "No declared allergens (note: rare latex-fruit sensitivity).",
            has_allergen: false,
            farming: "Single-orchard Hass/mountain cultivars harvested at high dry-matter % for buttery texture.",
            chem_free: "Zero artificial wax seals, ethylene overdose bruising, or synthetic pesticides.",
            return_policy: "Fresh produce; instant credit if bruised brown inside or hard-damaged (photo verified).",
            metric_defs: [
                ("Dry Matter", 26.5, "%", "Rich buttery oil concentration", 34.0),
                ("Oleic Fat", 9.8, "g", "Heart-friendly lipid per 100g", 13.0),
                ("No-Bruise", 97.0, "%", "Optical sort flesh check", 100.0),
            ],
            chemicals: [
                ("Oleic Acid", "9.8 g/100g", "Silky monounsaturated fat"),
                ("Potassium", "492 mg/100g", "Higher than bananas per 100g"),
                ("Lutein", "275 mcg/100g", "Eye & skin carotenoid"),
            ],
            certs: [
                ("DRY", "24%+ Dry-Matter Lot", "Orchard Ripeness Guild", "2027-07-31"),
                ("ORG", "Regenerative Orchard", "Global Organic Alliance", "2027-05-31"),
                ("OPT", "Internal Scan Cleared", "International Food Safety Board", "2027-04-30"),
            ],
            serving_guide: ServingGuide {
                temp: "Enjoy cool room temperature (16–18°C) immediately after slicing",
                tip: "Keep unripe fruit in a brown paper bag with a banana overnight to ripen evenly.",
                pairings: ["Sourdough & poached egg", "Flaky salt & lemon zest", "Chili flakes & ripe tomato"],
            },
            recipes: [
                RecipeIdea { title: "Whipped Lemon Smash Toast", time: "5 min", level: "Easy", summary: "Mash coarsely with lemon zest, EVOO, flaky sea salt, and chili flakes." },
                RecipeIdea { title: "Classic Lime Guacamole", time: "8 min", level: "Easy", summary: "Fold diced onion, cilantro, jalapeño, and bright lime juice to order." },
                RecipeIdea { title: "Creamy Green Pasta Sauce", time: "15 min", level: "Easy", summary: "Blend ripe flesh with basil, garlic, lemon, and warm pasta water." },
            ],
        }
    } else if any_in(lower, &["apple", "pear", "peach", "plum", "fig", "apricot", "nectarine", "pomegranate", "grape", "date"]) {
        FamilySpec {
            id_tag: "ORC",
            is_veg: true,
            base_expiry: 14,
            expiry_span: 14,
            unseal_note: "Store crisp fruit inside chilled crisper at 1–4°C away from onions",
            freshness_tpl: "High-altitude cold-stored orchard pick; firm snap lasts {} days.",
            base: NutritionTable { calories: 58, protein: 0.7, carbs: 14.8, fat: 0.2, fiber: 2.9 },
            serving_g: 150.0,
            serving_lbl: "150 g whole serving",
            default_qty: 500.0,
            default_unit: "g",
            months: [true, true, false, false, false, false, false, false, true, true, true, true],
            season_note: "Crisp cool-night orchard harvests peak September through February",
            allergens: "No declared allergens. Whole unwaxed orchard fruit.",
            has_allergen: false,
            farming: "Cold-night mountain orchards producing dense aromatic flesh and thin edible skin.",
            chem_free: "Zero carnauba/shellac shine wax, diphenylamine scald dip, or synthetic sweeteners.",
            return_policy: "Fresh produce; instant replacement if bruised or soft within 24 hours of delivery.",
            metric_defs: [
                ("Brix Sweet", 14.2, "°Bx", "Balanced crisp orchard sweetness", 18.0),
                ("Firm Snap", 93.0, "%", "Penetrometer crunch reading", 100.0),
                ("Wax-Free", 100.0, "%", "Zero glossy synthetic coating", 100.0),
            ],
            chemicals: [
                ("Quercetin", "16 mg/100g", "Skin-rich orchard polyphenol"),
                ("Soluble Pectin", "1.7 g/100g", "Prebiotic gut-friendly fiber"),
                ("Potassium", "152 mg/100g", "Essential balanced mineral"),
            ],
            certs: [
                ("ORC", "Mountain Orchard Lot", "Global Organic Alliance", "2027-08-31"),
                ("CLD", "Zero-Wax Cold Store", "International Food Safety Board", "2027-05-31"),
                ("BRX", "Sweetness Graded", "Heritage Fruit Registry", "2027-06-30"),
            ],
            serving_guide: ServingGuide {
                temp: "Eat crisp chilled straight from crisper drawer or room temp for stone fruit",
                tip: "Slice vertically close to the core and squeeze a drop of lemon to prevent browning.",
                pairings: ["Aged Cheddar or Gorgonzola", "Raw almond butter", "Toasted walnuts & honey"],
            },
            recipes: [
                RecipeIdea { title: "Spiced Skillet Compote", time: "12 min", level: "Easy", summary: "Sauté slices gently with butter, cinnamon bark, and lemon juice." },
                RecipeIdea { title: "Crisp Walnut Fennel Salad", time: "10 min", level: "Easy", summary: "Toss paper-thin slices with shaved fennel, toasted nuts, and vinaigrette." },
                RecipeIdea { title: "Rustic Honey Galette", time: "35 min", level: "Medium", summary: "Bake folded over crisp pastry with thyme, raw sugar, and flaky salt." },
            ],
        }
    } else {
        // Fresh veggies, leafy greens, herbs, aromatics, heirloom tomatoes, microgreens
        FamilySpec {
            id_tag: "VEG",
            is_veg: true,
            base_expiry: 5,
            expiry_span: 4,
            unseal_note: "Wrap loosely in damp breathable cloth inside crisper drawer at 3–5°C",
            freshness_tpl: "Dawn-picked living farm harvest dispatched cool; peak crunch holds {} days.",
            base: NutritionTable { calories: 34, protein: 2.4, carbs: 6.8, fat: 0.3, fiber: 3.1 },
            serving_g: 100.0,
            serving_lbl: "100 g fresh serving",
            default_qty: 250.0,
            default_unit: "g",
            months: [true, true, true, true, false, false, false, false, false, true, true, true],
            season_note: "Sweetest crisp greens & aromatics arrive October through April",
            allergens: "No declared allergens. Farm-fresh single-ingredient produce.",
            has_allergen: false,
            farming: "Living-soil organic beds irrigated with drip mineral water; harvested before sunrise to preserve turgor.",
            chem_free: "Zero neonicotinoids, synthetic ripening sprays, heavy-metal runoff, or chlorine dips.",
            return_policy: "Fresh farm produce; instant refund/replacement if wilted or bruised within 12 hours.",
            metric_defs: [
                ("Turgor Crisp", 96.0, "%", "Dew-fresh leaf/bulb hydration", 100.0),
                ("Brix Density", 7.4, "°Bx", "Mineral-rich soil sweetness", 12.0),
                ("Harvest Age", 14.0, "hr", "Farm cut-to-crate timing", 36.0),
            ],
            chemicals: [
                ("Chlorophyll", "4.8 mg/100g", "Fresh green phytonutrient"),
                ("Vitamin K", "124 mcg/100g", "Essential vascular & bone nutrient"),
                ("Soil Nitrates", "31 mg/100g", "Natural nitric-oxide precursors"),
            ],
            certs: [
                ("NPOP", "Organic Living Soil", "Global Organic Alliance", "2027-07-31"),
                ("RES", "Pesticide-Free Assay", "International Food Safety Board", "2027-04-30"),
                ("FRM", "Traceable Dawn Pick", "Fresh Growers Council", "2027-06-30"),
            ],
            serving_guide: ServingGuide {
                temp: "Refresh briefly in cold water; spin dry before dressing",
                tip: "Dress leafy greens right at the table so every leaf stays crisp and lively.",
                pairings: ["Cold-pressed olive oil", "Flaky salt & fresh lemon", "Toasted pine nuts & Parmigiano"],
            },
            recipes: [
                RecipeIdea { title: "Charred Garlic Pan Saute", time: "10 min", level: "Easy", summary: "Blister briefly in hot olive oil with sliced garlic, chili flake, and lemon." },
                RecipeIdea { title: "Garden Herb Green Salad", time: "6 min", level: "Easy", summary: "Toss crisp leaves with shaved radish, herbs, and mustard vinaigrette." },
                RecipeIdea { title: "Sheet-Pan Herb Roast", time: "22 min", level: "Easy", summary: "Roast high-heat at 210°C until edges caramelize; finish with flaky salt." },
            ],
        }
    }
}

/// Parses realistic numeric quantity & unit (`"g"` or `"ml"`) from strings like `"50g"`, `"1kg"`, `"250ml"`, `"1L"`, `"6 pcs"`.
fn parse_pack_measure(volume: &str, default_qty: f32, default_unit: &'static str) -> (f32, &'static str) {
    let low = volume.to_ascii_lowercase();
    let num_str: String = low
        .chars()
        .skip_while(|c| !c.is_ascii_digit() && *c != '.')
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let raw = num_str.parse::<f32>().ok().filter(|v| *v > 0.0);
    if let Some(n) = raw {
        if low.contains("kg") {
            return (n * 1000.0, "g");
        }
        if low.contains("ml") {
            return (n, "ml");
        }
        if low.contains(" l") || low.ends_with('l') && !low.contains("lb") {
            return (n * 1000.0, "ml");
        }
        if low.contains('g') {
            return (n, "g");
        }
        if low.contains("oz") {
            return ((n * 28.35).round(), "g");
        }
        if low.contains("lb") {
            return ((n * 453.6).round(), "g");
        }
        if any_in(&low, &["pc", "pack", "bunch", "box", "jar", "bottle", "tin", "piece", "slice"]) {
            return (default_qty.max(n * 50.0), default_unit);
        }
    }
    (default_qty, default_unit)
}

fn format_qty(qty: f32, unit: &'static str) -> String {
    if qty >= 1000.0 && (unit == "g" || unit == "ml") {
        let k = qty / 1000.0;
        let big_u = if unit == "g" { "kg" } else { "L" };
        if (k - k.round()).abs() < 0.01 {
            format!("{}{big_u}", k.round() as u32)
        } else {
            format!("{k:.1}{big_u}")
        }
    } else {
        format!("{}{unit}", qty.round() as u32)
    }
}

fn build_variants(base_qty: f32, unit: &'static str, base_label: &str) -> Vec<PackVariant> {
    // 3–4 realistic weight/size choices around the product's catalog pack size, with slight bulk savings.
    let mut specs: Vec<(f32, f32)> = Vec::new();
    if base_qty <= 10.0 {
        specs.push((0.5, 0.56));
        specs.push((1.0, 1.00));
        specs.push((2.0, 1.88));
        specs.push((4.0, 3.55));
    } else if base_qty <= 60.0 {
        specs.push((0.6, 0.64));
        specs.push((1.0, 1.00));
        specs.push((2.0, 1.88));
        specs.push((4.0, 3.52));
    } else {
        specs.push((0.5, 0.55));
        specs.push((1.0, 1.00));
        specs.push((2.0, 1.86));
    }

    let mut out = Vec::with_capacity(specs.len());
    for (qm, pm) in specs {
        let q = (base_qty * qm).max(1.0);
        let lbl = if (qm - 1.0).abs() < 0.01 {
            base_label.to_owned()
        } else {
            format_qty(q, unit)
        };
        out.push(PackVariant {
            label: lbl,
            price_multiplier: pm,
            qty: q,
            unit,
        });
    }
    out
}

fn build_ingredients(product: &Product, spec: &FamilySpec) -> String {
    let low = product.name.to_ascii_lowercase();
    if spec.id_tag == "CAV" {
        format!("Wild/Aquacultured Sturgeon Roe (97.1%), Malossol Fine Sea Salt (2.9%). Origin: {}.", product.origin)
    } else if spec.id_tag == "HON" {
        format!("100% Pure Raw Unheated Floral Honey ({} single-origin nectar). Zero added sugar or syrup.", product.origin)
    } else if spec.id_tag == "OIL" {
        format!("100% First Cold-Pressed {} ({}). Unblended single-estate extraction.", product.name, product.origin)
    } else if spec.id_tag == "VIN" {
        format!("Cooked Single-Estate Grape Must (85%), Aged Wine Vinegar (15%). Barrel-matured in {}.", product.origin)
    } else if spec.id_tag == "CHS" {
        format!("Pasture-Raised Grass-Fed Milk (96.5%), Sea Salt (2.1%), Live Lactic Cultures (0.9%), Microbial Rennet (0.5%).")
    } else if spec.id_tag == "BRD" {
        format!("Unbleached Stone-Milled Wheat Flour (54%), Filtered Spring Water (40%), Wild Levain Starter (4%), Sea Salt (2%).")
    } else if spec.id_tag == "PST" {
        format!("High-Protein Durum Wheat Semolina (88%), Alpine Spring Water (12%).")
    } else if spec.id_tag == "CAC" {
        format!("Single-Estate Roasted Cacao Mass (58%), Unrefined Cane Sugar (28%), Cold-Pressed Cocoa Butter (13.6%), Sunflower Lecithin (0.4%).")
    } else if spec.id_tag == "BKT" {
        format!("Unbleached Wheat Flour (46%), Cultured Pasture Butter (26%), Unrefined Cane Sugar (21%), Whole Milk (5%), Sea Salt & Vanilla Bean (2%).")
    } else if spec.id_tag == "SNK" {
        if low.contains("seaweed") {
            "Roasted Marine Seaweed Sheets (74%), Cold-Pressed Sesame Oil (19%), Unrefined Sea Salt (7%).".to_owned()
        } else {
            format!("Whole {} (82%), Cold-Pressed High-Oleic Oil (15%), Flaky Sea Salt & Natural Spices (3%).", product.name)
        }
    } else if spec.id_tag == "JAM" {
        format!("Whole {} Fruit (72%), Organic Cane Sugar (26%), Fresh Lemon Juice (1.2%), Natural Apple Pectin (0.8%).", product.name)
    } else if spec.id_tag == "BEV" {
        format!("100% Cold-Pressed {} (99%), Fresh Lemon Juice or Ginger Extract (1%). Zero concentrate.", product.name)
    } else if spec.id_tag == "MEA" {
        format!("100% Whole-Cut {} ({}). Zero marinades, brines, or injected water.", product.name, product.origin)
    } else if spec.id_tag == "FSH" || spec.id_tag == "SHF" {
        format!("100% Fresh {} ({}). Packed chilled on ice; zero glazing chemicals.", product.name, product.origin)
    } else {
        format!("100% Whole Single-Origin {} ({}). Clean-label natural harvest.", product.name, product.origin)
    }
}

fn build_fssai(product: &Product) -> String {
    // Realistic 14-digit Indian FSSAI format: [1=Central/2=State][state 01-29][year 21-25][reg 001-099][serial 6 digits]
    let h = fnv1a_64(product.id) ^ fnv1a_64(product.origin);
    let prefix = if is_indian_origin(product.origin) { 1u64 } else { 1u64 }; // Central license covers interstate/imports
    let state = (h % 27) + 1;
    let year = 21 + ((h >> 8) % 5);
    let auth = ((h >> 16) % 95) + 1;
    let serial = ((h >> 24) % 899_999) + 100_000;
    format!("{prefix}{state:02}{year:02}{auth:03}{serial:06}")
}

fn build_manufacturer(product: &Product, spec: &FamilySpec) -> (String, Option<String>) {
    let h = fnv1a_64(product.origin);
    let hub_cities = [
        "Unit 4, Cold-Chain Reserve Park, BKC Annexe, Mumbai 400051, Maharashtra",
        "Plot 18, Agro-Tech Logistics Hub, Hebbal, Bengaluru 560024, Karnataka",
        "Gate 2, Aerocity Fresh Vault, Indira Gandhi Intl Corridor, New Delhi 110037",
        "Block C, Heritage Harbour Cold Hub, Guindy, Chennai 600032, Tamil Nadu",
    ];
    let hub = hub_cities[(h as usize) % hub_cities.len()];
    let maker_kind = match spec.id_tag {
        "CAV" => "Reserve Roe House",
        "MEA" => "Estate Ranch & Butchery",
        "FSH" | "SHF" => "Coastal Fishery Co-op",
        "CHS" | "DRY" => "Creamery & Cellars",
        "OIL" | "VIN" => "Estate Mill & Cellars",
        "TEA" | "COF" => "Highland Growers Estate",
        "CAC" => "Single-Origin Bean-to-Bar Works",
        "BRD" | "BKT" => "Heritage Hearth Bakery",
        _ => "Artisan Harvest Collective",
    };
    let producer = format!("{} {}, {}", product.origin, maker_kind, product.origin);
    if is_indian_origin(product.origin) {
        (format!("{producer} • Packed at {hub}"), None)
    } else {
        (
            producer,
            Some(format!("Quake Gourmet Imports Pvt. Ltd., {hub}")),
        )
    }
}

pub fn product_details_data(product: &Product) -> ProductDetailsData {
    let lower = product.name.to_ascii_lowercase();
    let spec = family_spec(&lower);
    let h = fnv1a_64(product.id);

    // Deterministic product-level micro-variation so siblings in the same family read authentically.
    let v = 0.92 + ((h % 17) as f32) * 0.01;
    let nutrition = NutritionTable {
        calories: ((spec.base.calories as f32) * v).round().max(1.0) as u32,
        protein: ((spec.base.protein * v) * 10.0).round() / 10.0,
        carbs: ((spec.base.carbs * v) * 10.0).round() / 10.0,
        fat: ((spec.base.fat * v) * 10.0).round() / 10.0,
        fiber: ((spec.base.fiber * v) * 10.0).round() / 10.0,
    };

    let expiry_days = spec.base_expiry + ((h >> 12) as i64 % spec.expiry_span.max(1));
    let expiry_date = iso_date_plus_days(expiry_days);
    let freshness_summary = spec.freshness_tpl.replacen("{}", &expiry_days.to_string(), 1);

    // Product-specific quality metrics with seeded precision shifts
    let qm = [0, 1, 2].map(|i| {
        let (lbl, base_val, unit, desc, max_v) = spec.metric_defs[i];
        let shift = 0.94 + (((h >> (i * 8 + 4)) % 13) as f32) * 0.01;
        let val = (base_val * shift).min(max_v * 0.99);
        let formatted = if unit == "m" || base_val >= 100.0 {
            format!("{:.0} {unit}", val)
        } else if unit == "%" || unit == "hr" || unit == "d" || unit == "mo" || unit == "yr" {
            if val < 10.0 && unit == "%" {
                format!("{val:.1}{unit}")
            } else {
                format!("{:.0}{unit}", val)
            }
        } else {
            format!("{val:.1} {unit}")
        };
        let pct = if lbl == "Free Acidity" || lbl == "Peroxide Value" || lbl == "Oil Freshness" || lbl == "Moisture" || lbl == "Broken Ratio" || lbl == "Core Temp" || lbl == "Dispatch Age" || lbl == "Harvest Age" {
            // Lower is better -> invert visually so great scores show strong fill bar
            (1.0 - (val / max_v) * 0.42).clamp(0.62, 0.98)
        } else {
            (val / max_v).clamp(0.42, 0.98)
        };
        QualityMetric {
            label: lbl,
            value: formatted,
            pct,
            desc,
        }
    });

    let certs = [0, 1, 2].map(|i| {
        let (pref, title, issuer, valid) = spec.certs[i];
        let code = ((h >> (i * 11 + 3)) % 89_999) + 10_000;
        (format!("{title} • {pref}-{code}"), issuer, valid)
    });

    let (pack_base_qty, pack_unit) = parse_pack_measure(product.volume, spec.default_qty, spec.default_unit);
    let variants = build_variants(pack_base_qty, pack_unit, product.volume);
    let (manufacturer, importer) = build_manufacturer(product, &spec);
    let serial_hash = h % 100_000_000;

    ProductDetailsData {
        serial: format!("{}-{}-{serial_hash:08}", spec.id_tag, product.id),
        is_veg: spec.is_veg,
        fssai_license: build_fssai(product),
        expiry_days,
        expiry_date,
        best_consumed: spec.unseal_note.to_owned(),
        freshness_summary,
        quality_metrics: qm,
        seasonal_months: spec.months,
        season_note: spec.season_note,
        ingredients: build_ingredients(product, &spec),
        allergens: spec.allergens,
        has_allergen: spec.has_allergen,
        manufacturer,
        importer,
        care_email: "care@quakemart.in",
        care_phone: "+91 1800-120-7825 (8 AM–10 PM IST)",
        farming_details: format!("Origin: {} — {}", product.origin, spec.farming),
        chemicals_not_used: spec.chem_free,
        return_policy: spec.return_policy,
        nutrition,
        serving_size_g: spec.serving_g,
        serving_label: spec.serving_lbl,
        pack_base_qty,
        pack_unit,
        variants,
        chemicals: spec.chemicals,
        certifications: certs,
        serving_guide: spec.serving_guide,
        recipes: spec.recipes,
    }
}
