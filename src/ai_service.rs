use crate::data::{PRODUCTS, Product};
use crate::formatters::format_inr;
use crate::nutrition::product_details_data;

/// Clean local AI assistant grounded in the static product catalog
/// (replaces hardcoded legacy `app-apis` calls with zero runtime crash risk).
pub fn product_summary(product: &Product) -> String {
    let info = product_details_data(product);
    format!(
        "**PRICE:** {} ({} off applied at cart if discounted)\n**SOURCE:** {}\n**VOLUME:** {}\n**STORAGE:** {}\n**EXPIRY:** {} ({} days)\n\n**NUTRITIONAL BREAKDOWN (per 100g):**\n*Calories:* {} kcal\n*Protein:* {}g\n*Carbs:* {}g\n*Fat:* {}g\n*Fiber:* {}g\n\n**DESCRIPTION:** *{}*",
        format_inr(product.discounted_price()),
        if product.discount_percent() > 0 {
            format!("{}%", product.discount_percent())
        } else {
            "0%".to_owned()
        },
        product.origin,
        product.volume,
        product.storage,
        info.expiry_date,
        info.expiry_days,
        info.nutrition.calories,
        info.nutrition.protein,
        info.nutrition.carbs,
        info.nutrition.fat,
        info.nutrition.fiber,
        product.description
    )
}

pub fn answer_product_question(product: &Product, question: &str) -> String {
    let q = question.to_ascii_lowercase();
    let info = product_details_data(product);
    if q.contains("store") || q.contains("keep") || q.contains("fridge") || q.contains("temp") {
        format!(
            "{} storage guide: {}. {}. Estimated expiry: {} ({} days).",
            product.name, product.storage, info.best_consumed, info.expiry_date, info.expiry_days
        )
    } else if q.contains("origin") || q.contains("where") || q.contains("from") || q.contains("country") {
        format!(
            "{} is sourced from {} and comes in a {} pack.",
            product.name, product.origin, product.volume
        )
    } else if q.contains("price") || q.contains("cost") || q.contains("how much") || q.contains("discount") {
        if product.discount_percent() > 0 {
            format!(
                "{} is {} ({}% off from {}) for {}.",
                product.name,
                format_inr(product.discounted_price()),
                product.discount_percent(),
                format_inr(product.price),
                product.volume
            )
        } else {
            format!("{} is priced at {} for {}.", product.name, format_inr(product.price), product.volume)
        }
    } else if q.contains("calor") || q.contains("protein") || q.contains("nutri") || q.contains("carb") || q.contains("fat") || q.contains("fiber") {
        format!(
            "Per 100g for {}: {} kcal, {}g protein, {}g carbs, {}g fat, {}g fiber.",
            product.name,
            info.nutrition.calories,
            info.nutrition.protein,
            info.nutrition.carbs,
            info.nutrition.fat,
            info.nutrition.fiber
        )
    } else {
        format!(
            "{} ({}) — {}, sourced from {}. {}",
            product.name,
            product.volume,
            format_inr(product.discounted_price()),
            product.origin,
            product.description
        )
    }
}

/// Matches a visual description / keyword prompt against the full 3,000-item catalog
/// (fixes the JS fallback that always returned "French Lemons").
pub fn match_product_by_description(query: &str) -> Vec<&'static Product> {
    let words: Vec<String> = query
        .to_ascii_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.len() >= 2)
        .map(str::to_owned)
        .collect();
    if words.is_empty() {
        return Vec::new();
    }
    let mut scored: Vec<(usize, &'static Product)> = PRODUCTS
        .iter()
        .filter_map(|p| {
            let hay = format!("{} {} {} {}", p.name, p.category.label(), p.origin, p.description)
                .to_ascii_lowercase();
            let score = words.iter().filter(|w| hay.contains(w.as_str())).count();
            (score > 0).then_some((score, p))
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name.cmp(b.1.name)));
    scored.into_iter().take(6).map(|(_, p)| p).collect()
}

pub fn suggest_ai_theme_hex(prompt: &str) -> &'static str {
    let lower = prompt.to_ascii_lowercase();
    let table: &[(&[&str], &str)] = &[
        (&["ocean", "sea", "aqua", "blue", "ice", "winter", "glacier"], "#00BCD4"),
        (&["forest", "green", "nature", "emerald", "jungle", "leaf"], "#4CAF50"),
        (&["sunset", "fire", "orange", "warm", "lava", "autumn"], "#FF5722"),
        (&["gold", "luxury", "royal", "amber", "marble", "brass"], "#B8860B"),
        (&["pink", "sakura", "rose", "candy", "blossom", "pastel"], "#FF69B4"),
        (&["cyber", "neon", "tech", "matrix", "laser"], "#2196F3"),
        (&["desert", "sand", "dune", "sahara"], "#DEB887"),
    ];
    for (keys, hex) in table {
        if keys.iter().any(|k| lower.contains(k)) {
            return hex;
        }
    }
    "#8B5CF6"
}

pub fn ai_theme_image_url(prompt: &str) -> String {
    let lower = prompt.to_ascii_lowercase();
    let id = if ["ocean", "sea", "aqua", "blue", "coral", "water"].iter().any(|k| lower.contains(k)) {
        17022298
    } else if ["forest", "green", "nature", "jungle", "tree", "leaf"].iter().any(|k| lower.contains(k)) {
        35218571
    } else if ["farm", "sunset", "field", "orange", "warm", "harvest"].iter().any(|k| lower.contains(k)) {
        6135325
    } else if ["desert", "sand", "dune", "sahara"].iter().any(|k| lower.contains(k)) {
        35970236
    } else if ["mountain", "snow", "alpine", "peak", "ice", "winter"].iter().any(|k| lower.contains(k)) {
        41389578
    } else if ["gold", "luxury", "royal", "amber", "marble"].iter().any(|k| lower.contains(k)) {
        8068653
    } else if ["paint", "water", "art", "pink", "pastel", "flower"].iter().any(|k| lower.contains(k)) {
        3625632
    } else if ["cyber", "city", "street", "tokyo", "night"].iter().any(|k| lower.contains(k)) {
        18867525
    } else if ["space", "galaxy", "star", "nebula", "cosmic"].iter().any(|k| lower.contains(k)) {
        20647886
    } else {
        41513518
    };
    format!("https://images.pexels.com/photos/{id}/pexels-photo-{id}.jpeg?auto=compress&cs=tinysrgb&w=960")
}
