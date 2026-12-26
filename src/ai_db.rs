use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::data::{Category, PRODUCTS, Product};
use crate::formatters::fnv1a_64;
use crate::nutrition::product_details_data;
use crate::storage;

const CACHE_SCHEMA_VERSION: u32 = 3;

/// Full indexed record for one product stored in the AI agent's cached database.
/// Contains real computed pricing, macros per pack & per 100g, FSSAI veg/non-veg,
/// item type, certification, origin, rating, freshness, allergens, and ingredients.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiProductRecord {
    pub id: String,
    pub name: String,
    pub category: String,
    pub item_type: String,
    pub price: u32,
    pub mrp: u32,
    pub discount_pct: u32,
    pub volume: String,
    pub pack_grams: f32,
    pub pack_unit: String,
    pub unit_price: f32,
    pub is_veg: bool,
    pub protein_100g: f32,
    pub protein_pack: f32,
    pub calories_100g: u32,
    pub calories_pack: u32,
    pub carbs_pack: f32,
    pub fat_pack: f32,
    pub fiber_pack: f32,
    pub rating: f32,
    pub origin: String,
    pub origin_region: String,
    pub certification: String,
    pub freshness_days: i64,
    pub allergens: String,
    pub has_allergen: bool,
    pub ingredients: String,
    pub description: String,
    pub search_blob: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CachedDbFile {
    schema_version: u32,
    catalog_count: usize,
    records: Vec<AiProductRecord>,
}

pub struct AiCatalogDb {
    pub records: Vec<AiProductRecord>,
    pub item_types: Vec<String>,
    pub origin_regions: Vec<String>,
    pub from_disk_cache: bool,
    pub cache_path: PathBuf,
    index_by_id: std::collections::HashMap<String, usize>,
}

#[derive(Debug, Clone, Default)]
pub struct BundleConstraint {
    pub max_budget_inr: u32,
    pub min_protein_g: f32,
    pub max_calories: Option<u32>,
    pub veg_only: Option<bool>,
    pub item_type: Option<String>,
    pub keyword: Option<String>,
    pub max_distinct_items: usize,
    pub allow_duplicates: bool,
}

#[derive(Debug, Clone)]
pub struct BundleSelection {
    pub items: Vec<(AiProductRecord, u32)>,
    pub total_cost_inr: u32,
    pub total_protein_g: f32,
    pub total_calories: u32,
    pub met_protein_target: bool,
    pub met_budget: bool,
}

static GLOBAL_DB: OnceLock<AiCatalogDb> = OnceLock::new();

pub fn global_db() -> &'static AiCatalogDb {
    GLOBAL_DB.get_or_init(AiCatalogDb::load_or_build)
}

pub fn classify_item_type(product: &Product, is_veg: bool) -> &'static str {
    let n = product.name.to_ascii_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| n.contains(w));

    if has(&[
        "caviar", "roe", "salmon", "tuna", "oyster", "lobster", "crab", "prawn", "shrimp",
        "scallop", "clam", "mussel", "squid", "octopus", "anchov", "sardine", "cod", "halibut",
        "trout", "mackerel", "snapper", "abalone", "eel", "uni", "urchin", "fish", "seafood",
        "bottarga", "hamachi", "bass",
    ]) {
        "Seafood"
    } else if has(&[
        "flower", "blossom", "petal", "rose", "lavender", "jasmine", "orchid", "lotus",
        "hibiscus", "chamomile", "marigold", "elderflower", "saffron blossom", "botanical",
        "lilac", "violet", "peony", "calendula",
    ]) {
        "Flowers"
    } else if !n.contains("tomato") && !n.contains("beefsteak") && !n.contains("avocado") && !n.contains("lettuce") && !n.contains("eggplant") && !n.contains("duckweed") && !n.contains("pigweed") && !n.contains("hog plum") && !n.contains("chicken of the woods") && has(&[
        "wagyu", "kobe", "beef", "steak", "lamb", "pork", "bacon", "ham", "prosciutto",
        "jamon", "salami", "duck", "chicken", "poultry", "turkey", "venison", "veal",
        "bresaola", "chorizo", "sausage", "foie", "jerky", "meat",
    ]) {
        "Meat & Poultry"
    } else if has(&["truffle", "mushroom", "morel", "porcini", "shiitake", "chanterelle", "matsutake"]) {
        "Truffles & Fungi"
    } else if has(&[
        "cheese", "parmesan", "brie", "camembert", "cheddar", "mozzarella", "burrata",
        "gorgonzola", "roquefort", "gruyere", "gouda", "feta", "ricotta", "paneer", "butter",
        "ghee", "cream", "milk", "yogurt", "kefir", "dairy",
    ]) {
        "Dairy & Cheese"
    } else if has(&["saffron", "vanilla", "pepper", "cardamom", "cinnamon", "turmeric", "spice", "clove", "nutmeg", "star anise", "sumac", "za'atar", "paprika", "cumin", "masala", "chili", "chilli", "herb", "rosemary", "thyme", "basil", "oregano", "mint"]) {
        "Spices & Herbs"
    } else if has(&["tea", "matcha", "oolong", "sencha", "gyokuro", "darjeeling", "assam", "coffee", "espresso", "arabica", "roast", "cocoa", "chai", "yerba"]) {
        "Tea & Coffee"
    } else if has(&["chocolate", "cacao", "praline", "ganache", "bonbon", "fudge"]) {
        "Chocolate"
    } else if has(&["honey", "manuka", "maple", "syrup", "jam", "marmalade", "confit", "preserve", "compote", "nectar"]) {
        "Honey & Jams"
    } else if has(&["olive oil", "oil", "vinegar", "balsamic", "tamari", "soy sauce", "miso", "mustard", "pesto", "tahini", "paste", "sauce"]) {
        "Oils & Sauces"
    } else if has(&["almond", "walnut", "pistachio", "cashew", "pecan", "macadamia", "hazelnut", "pine nut", "peanut", "nut", "seed", "chia", "flax", "hemp", "sesame", "pumpkin seed", "sunflower"]) {
        "Nuts & Seeds"
    } else if has(&["berry", "berries", "strawberry", "blueberry", "raspberry", "blackberry", "cranberry", "cherry", "cherries", "currant", "acai", "goji"]) {
        "Berries"
    } else if has(&[
        "mango", "apple", "pear", "peach", "plum", "apricot", "fig", "date", "grape", "melon",
        "pineapple", "banana", "avocado", "kiwi", "lychee", "pomegranate", "orange", "lemon",
        "lime", "yuzu", "grapefruit", "tangerine", "mandarin", "papaya", "guava", "coconut",
        "passion", "dragon", "durian", "persimmon", "fruit",
    ]) {
        "Fruits"
    } else if has(&["bread", "sourdough", "baguette", "croissant", "brioche", "pastry", "cake", "cookie", "biscuit", "cracker", "pasta", "spaghetti", "ramen", "noodle", "udon", "soba", "macaron", "tart", "wafer"]) {
        "Bakery & Pasta"
    } else if has(&["rice", "quinoa", "oats", "oatmeal", "barley", "millet", "buckwheat", "farro", "flour", "wheat", "lentil", "dal", "bean", "chickpea", "grain", "granola", "muesli"]) {
        "Grains & Pulses"
    } else if has(&["juice", "water", "kombucha", "soda", "elixir", "sparkling", "tonic", "drink", "smoothie", "broth", "milkshake"]) {
        "Beverages"
    } else if has(&["tomato", "spinach", "kale", "lettuce", "carrot", "broccoli", "cauliflower", "onion", "garlic", "ginger", "potato", "beet", "asparagus", "artichoke", "pepper", "zucchini", "eggplant", "cucumber", "celery", "radish", "sprout", "corn", "pea", "cabbage", "pumpkin", "squash", "greens", "veg"]) {
        "Vegetables"
    } else if !is_veg {
        "Meat & Seafood"
    } else {
        "Gourmet Pantry"
    }
}

fn origin_region(origin: &str) -> &'static str {
    let o = origin.to_ascii_lowercase();
    if o.contains("india") || o.contains("kashmir") || o.contains("assam") || o.contains("darjeeling") || o.contains("kerala") || o.contains("nilgiri") || o.contains("malabar") || o.contains("himachal") || o.contains("ratnagiri") || o.contains("mysore") || o.contains("coorg") || o.contains("sikkim") || o.contains("bengal") {
        "India"
    } else if o.contains("japan") || o.contains("kyoto") || o.contains("hokkaido") || o.contains("uji") || o.contains("kobe") || o.contains("miyazaki") {
        "Japan"
    } else if o.contains("italy") || o.contains("sicily") || o.contains("modena") || o.contains("parma") || o.contains("alba") || o.contains("tuscany") || o.contains("calabria") || o.contains("piedmont") {
        "Italy"
    } else if o.contains("france") || o.contains("normandy") || o.contains("bordeaux") || o.contains("provence") || o.contains("burgundy") || o.contains("perigord") {
        "France"
    } else if o.contains("spain") || o.contains("andalusia") || o.contains("iberia") || o.contains("la mancha") || o.contains("valencia") {
        "Spain"
    } else if o.contains("new zealand") || o.contains("australia") || o.contains("tasmania") {
        "Oceania"
    } else if o.contains("norway") || o.contains("iceland") || o.contains("scotland") || o.contains("switzerland") || o.contains("greece") || o.contains("belgium") || o.contains("germany") || o.contains("uk") || o.contains("europe") || o.contains("caspian") || o.contains("iran") || o.contains("russia") {
        "Europe & Caspian"
    } else if o.contains("usa") || o.contains("alaska") || o.contains("maine") || o.contains("california") || o.contains("vermont") || o.contains("oregon") || o.contains("mexico") || o.contains("peru") || o.contains("colombia") || o.contains("brazil") || o.contains("chile") || o.contains("canada") || o.contains("ecuador") {
        "Americas"
    } else {
        "Global Reserve"
    }
}

fn compute_rating(product_id: &str, cat: Category) -> f32 {
    let base: f32 = match cat {
        Category::Premium => 4.65,
        Category::NewCollection => 4.50,
        Category::Casual => 4.30,
        Category::Daily => 4.25,
    };
    let frac = (fnv1a_64(product_id) % 45) as f32 / 100.0; // +0.00..+0.44
    ((base + frac).clamp(4.1, 5.0) * 10.0).round() / 10.0
}

fn build_record(p: &Product) -> AiProductRecord {
    let info = product_details_data(p);
    let item_type = classify_item_type(p, info.is_veg).to_owned();
    let price = p.discounted_price();
    let mrp = p.price;
    let pack_grams = info.pack_base_qty.max(1.0);
    let factor = pack_grams / 100.0;
    let pack_macros = info.nutrition.scaled(factor);
    let cert = info.certifications[0].0.clone();
    let reg = origin_region(p.origin).to_owned();
    let rating = compute_rating(p.id, p.category);
    let unit_price = price as f32 / pack_grams;

    let search_blob = format!(
        "{} {} {} {} {} {} {} {} {} {}",
        p.name,
        p.category.label(),
        item_type,
        p.origin,
        reg,
        p.description,
        info.ingredients,
        cert,
        if info.is_veg { "veg vegetarian plant" } else { "non-veg nonveg animal meat seafood" },
        p.volume
    )
    .to_ascii_lowercase();

    AiProductRecord {
        id: p.id.to_owned(),
        name: p.name.to_owned(),
        category: p.category.label().to_owned(),
        item_type,
        price,
        mrp,
        discount_pct: p.discount_percent(),
        volume: p.volume.to_owned(),
        pack_grams,
        pack_unit: info.pack_unit.to_owned(),
        unit_price,
        is_veg: info.is_veg,
        protein_100g: info.nutrition.protein,
        protein_pack: pack_macros.protein,
        calories_100g: info.nutrition.calories,
        calories_pack: pack_macros.calories,
        carbs_pack: pack_macros.carbs,
        fat_pack: pack_macros.fat,
        fiber_pack: pack_macros.fiber,
        rating,
        origin: p.origin.to_owned(),
        origin_region: reg,
        certification: cert,
        freshness_days: info.expiry_days,
        allergens: info.allergens.to_owned(),
        has_allergen: info.has_allergen,
        ingredients: info.ingredients,
        description: p.description.to_owned(),
        search_blob,
    }
}

impl AiCatalogDb {
    fn default_cache_path() -> PathBuf {
        storage::files_dir().join("ai_catalog_cache.json")
    }

    pub fn load_or_build() -> Self {
        let path = Self::default_cache_path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(cached) = serde_json::from_str::<CachedDbFile>(&raw) {
                if cached.schema_version == CACHE_SCHEMA_VERSION && cached.catalog_count == PRODUCTS.len() && cached.records.len() == PRODUCTS.len() {
                    return Self::from_records(cached.records, true, path);
                }
            }
        }
        let records: Vec<AiProductRecord> = PRODUCTS.iter().map(build_record).collect();
        let file = CachedDbFile {
            schema_version: CACHE_SCHEMA_VERSION,
            catalog_count: PRODUCTS.len(),
            records: records.clone(),
        };
        if let Ok(json) = serde_json::to_string(&file) {
            let tmp = path.with_extension("json.tmp");
            if fs::write(&tmp, json).is_ok() {
                let _ = fs::rename(&tmp, &path);
            }
        }
        Self::from_records(records, false, path)
    }

    pub fn build_in_memory_for_test() -> Self {
        let records: Vec<AiProductRecord> = PRODUCTS.iter().map(build_record).collect();
        Self::from_records(records, false, PathBuf::from("<memory>"))
    }

    fn from_records(records: Vec<AiProductRecord>, from_disk_cache: bool, cache_path: PathBuf) -> Self {
        let mut type_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        let mut reg_set: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        let mut index_by_id = std::collections::HashMap::with_capacity(records.len());

        for (i, r) in records.iter().enumerate() {
            *type_counts.entry(r.item_type.clone()).or_insert(0) += 1;
            reg_set.insert(r.origin_region.clone());
            index_by_id.insert(r.id.clone(), i);
        }

        let mut item_types: Vec<(String, usize)> = type_counts.into_iter().collect();
        item_types.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

        Self {
            records,
            item_types: item_types.into_iter().map(|(k, _)| k).collect(),
            origin_regions: reg_set.into_iter().collect(),
            from_disk_cache,
            cache_path,
            index_by_id,
        }
    }

    pub fn get(&self, id: &str) -> Option<&AiProductRecord> {
        self.index_by_id.get(id).map(|&idx| &self.records[idx])
    }

    pub fn veg_count(&self) -> usize {
        self.records.iter().filter(|r| r.is_veg).count()
    }

    pub fn non_veg_count(&self) -> usize {
        self.records.iter().filter(|r| !r.is_veg).count()
    }

    /// Searches the cached 3,000-product DB with multi-attribute filters.
    pub fn search(
        &self,
        keyword: Option<&str>,
        item_type: Option<&str>,
        veg_only: Option<bool>,
        min_price: Option<u32>,
        max_price: Option<u32>,
        min_protein_pack: Option<f32>,
        max_calories_pack: Option<u32>,
        limit: usize,
    ) -> Vec<&AiProductRecord> {
        let q = keyword.map(|s| s.trim().to_ascii_lowercase()).unwrap_or_default();
        let tokens: Vec<&str> = q.split_whitespace().collect();
        let t_filter = item_type.map(|s| s.trim().to_ascii_lowercase());

        let mut out: Vec<&AiProductRecord> = self
            .records
            .iter()
            .filter(|r| {
                if let Some(ref tf) = t_filter {
                    if !r.item_type.to_ascii_lowercase().contains(tf) {
                        return false;
                    }
                }
                if let Some(v) = veg_only {
                    if r.is_veg != v {
                        return false;
                    }
                }
                if let Some(lo) = min_price {
                    if r.price < lo {
                        return false;
                    }
                }
                if let Some(hi) = max_price {
                    if r.price > hi {
                        return false;
                    }
                }
                if let Some(mp) = min_protein_pack {
                    if r.protein_pack < mp {
                        return false;
                    }
                }
                if let Some(mc) = max_calories_pack {
                    if r.calories_pack > mc {
                        return false;
                    }
                }
                if !tokens.is_empty() && !tokens.iter().all(|tok| r.search_blob.contains(tok)) {
                    return false;
                }
                true
            })
            .collect();

        if min_protein_pack.is_some() {
            out.sort_by(|a, b| b.protein_pack.total_cmp(&a.protein_pack).then_with(|| a.price.cmp(&b.price)));
        } else if max_calories_pack.is_some() {
            out.sort_by(|a, b| a.calories_pack.cmp(&b.calories_pack).then_with(|| a.price.cmp(&b.price)));
        } else {
            out.sort_by(|a, b| b.rating.total_cmp(&a.rating).then_with(|| a.price.cmp(&b.price)));
        }
        out.truncate(limit);
        out
    }

    /// Constrained greedy/ratio optimizer over the cached DB to build a real product combination
    /// meeting budget + protein targets (e.g. "under ₹70,000 with more than 300g protein").
    pub fn build_nutrition_bundle(&self, c: &BundleConstraint) -> BundleSelection {
        let max_distinct = c.max_distinct_items.clamp(1, 14);
        let budget = if c.max_budget_inr == 0 { 100_000 } else { c.max_budget_inr };
        let kw = c.keyword.as_deref().map(|s| s.trim().to_ascii_lowercase()).unwrap_or_default();
        let tf = c.item_type.as_deref().map(|s| s.trim().to_ascii_lowercase());

        let mut candidates: Vec<&AiProductRecord> = self
            .records
            .iter()
            .filter(|r| {
                if r.price == 0 || r.price > budget {
                    return false;
                }
                if let Some(v) = c.veg_only {
                    if r.is_veg != v {
                        return false;
                    }
                }
                if let Some(ref t) = tf {
                    if !r.item_type.to_ascii_lowercase().contains(t) {
                        return false;
                    }
                }
                if let Some(mc) = c.max_calories {
                    if r.calories_pack > mc {
                        return false;
                    }
                }
                if !kw.is_empty() && !kw.split_whitespace().all(|tok| r.search_blob.contains(tok)) {
                    return false;
                }
                if c.min_protein_g > 0.0 && r.protein_pack < 5.0 {
                    return false;
                }
                true
            })
            .collect();

        // Score candidates by protein-per-rupee efficiency when protein target is given,
        // otherwise balanced value + rating.
        if c.min_protein_g > 0.0 {
            candidates.sort_by(|a, b| {
                let sa = (a.protein_pack / (a.price as f32).max(1.0)) * (0.65 + a.protein_pack.min(180.0) / 180.0);
                let sb = (b.protein_pack / (b.price as f32).max(1.0)) * (0.65 + b.protein_pack.min(180.0) / 180.0);
                sb.total_cmp(&sa)
            });
        } else {
            candidates.sort_by(|a, b| {
                let sa = a.rating * (1.0 + a.discount_pct as f32 * 0.01);
                let sb = b.rating * (1.0 + b.discount_pct as f32 * 0.01);
                sb.total_cmp(&sa).then_with(|| a.price.cmp(&b.price))
            });
        }

        let mut picked: Vec<(AiProductRecord, u32)> = Vec::new();
        let mut used_types: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut cost: u32 = 0;
        let mut protein: f32 = 0.0;
        let mut calories: u32 = 0;

        // Pass 1: maximize item-type diversity first (aim for at least 4 diverse gourmet items when budget allows).
        for r in &candidates {
            if picked.len() >= max_distinct {
                break;
            }
            if c.min_protein_g > 0.0 && protein >= c.min_protein_g && picked.len() >= 4 {
                break;
            }
            if cost.saturating_add(r.price) > budget {
                continue;
            }
            if used_types.contains(&r.item_type) && used_types.len() < 6 {
                continue;
            }
            // Prefer variety over a single giant bulk sack dominating the entire meal plan
            if c.min_protein_g > 0.0 && picked.is_empty() && r.protein_pack >= c.min_protein_g * 1.5 && r.pack_grams >= 2000.0 {
                continue;
            }
            used_types.insert(r.item_type.clone());
            picked.push(((*r).clone(), 1));
            cost = cost.saturating_add(r.price);
            protein += r.protein_pack;
            calories = calories.saturating_add(r.calories_pack);
        }

        // Pass 2: if protein target isn't met yet, pick highest-protein remaining distinct items under budget.
        if c.min_protein_g > 0.0 && protein < c.min_protein_g {
            let mut by_prot = candidates.clone();
            by_prot.sort_by(|a, b| b.protein_pack.total_cmp(&a.protein_pack).then_with(|| a.price.cmp(&b.price)));
            for r in by_prot {
                if protein >= c.min_protein_g || picked.len() >= max_distinct {
                    break;
                }
                if picked.iter().any(|(x, _)| x.id == r.id) {
                    continue;
                }
                if cost.saturating_add(r.price) > budget {
                    continue;
                }
                picked.push((r.clone(), 1));
                cost = cost.saturating_add(r.price);
                protein += r.protein_pack;
                calories = calories.saturating_add(r.calories_pack);
            }
        }

        // Pass 3: if still short on protein and duplicates allowed, increment quantities of best protein-per-rupee pick.
        if c.allow_duplicates && c.min_protein_g > 0.0 && protein < c.min_protein_g && !picked.is_empty() {
            for _ in 0..20 {
                if protein >= c.min_protein_g {
                    break;
                }
                if let Some((rec, qty)) = picked.iter_mut().find(|(r, _)| cost.saturating_add(r.price) <= budget) {
                    *qty += 1;
                    cost = cost.saturating_add(rec.price);
                    protein += rec.protein_pack;
                    calories = calories.saturating_add(rec.calories_pack);
                } else {
                    break;
                }
            }
        }

        // Also return top value items if there was no protein target and picked is empty
        if picked.is_empty() && !candidates.is_empty() {
            let r = candidates[0];
            picked.push((r.clone(), 1));
            cost = r.price;
            protein = r.protein_pack;
            calories = r.calories_pack;
        }

        BundleSelection {
            items: picked,
            total_cost_inr: cost,
            total_protein_g: (protein * 10.0).round() / 10.0,
            total_calories: calories,
            met_protein_target: c.min_protein_g <= 0.0 || protein >= c.min_protein_g,
            met_budget: cost <= budget,
        }
    }

    pub fn compact_stats_summary(&self) -> String {
        format!(
            "{} products cached ({} veg, {} non-veg, {} types, {} regions{})",
            self.records.len(),
            self.veg_count(),
            self.non_veg_count(),
            self.item_types.len(),
            self.origin_regions.len(),
            if self.from_disk_cache { ", disk cache" } else { ", freshly indexed" }
        )
    }
}
