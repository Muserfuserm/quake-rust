use crate::data::{Category, Product};
use crate::formatters::fnv1a_64;

#[derive(Debug, Clone, Copy)]
pub struct NutritionTable {
    pub calories: u32,
    pub protein: f32,
    pub carbs: f32,
    pub fat: f32,
    pub fiber: f32,
}

#[derive(Debug, Clone)]
pub struct ProductDetailsData {
    pub serial: String,
    pub nutrition: NutritionTable,
    pub chemicals: [(&'static str, &'static str, &'static str); 3],
    pub certifications: [(&'static str, &'static str, &'static str); 3],
}

pub fn product_details_data(product: &Product) -> ProductDetailsData {
    let lower = product.name.to_ascii_lowercase();
    let nutrition = match product.category {
        Category::Premium => {
            if lower.contains("wagyu") || lower.contains("beef") {
                NutritionTable { calories: 250, protein: 25.0, carbs: 0.0, fat: 20.0, fiber: 0.0 }
            } else if lower.contains("caviar") {
                NutritionTable { calories: 80, protein: 8.0, carbs: 1.0, fat: 5.0, fiber: 0.0 }
            } else if lower.contains("truffle") {
                NutritionTable { calories: 70, protein: 6.0, carbs: 3.0, fat: 0.5, fiber: 4.0 }
            } else if lower.contains("lobster") {
                NutritionTable { calories: 90, protein: 19.0, carbs: 0.0, fat: 1.0, fiber: 0.0 }
            } else if lower.contains("saffron") {
                NutritionTable { calories: 310, protein: 11.0, carbs: 65.0, fat: 6.0, fiber: 3.0 }
            } else if lower.contains("honey") {
                NutritionTable { calories: 304, protein: 0.3, carbs: 82.0, fat: 0.0, fiber: 0.0 }
            } else {
                fallback_nutrition(product.name)
            }
        }
        Category::NewCollection => {
            if lower.contains("quinoa") {
                NutritionTable { calories: 120, protein: 4.0, carbs: 21.0, fat: 2.0, fiber: 3.0 }
            } else if lower.contains("dragon fruit") {
                NutritionTable { calories: 60, protein: 2.0, carbs: 13.0, fat: 0.0, fiber: 3.0 }
            } else if lower.contains("microgreens") {
                NutritionTable { calories: 25, protein: 2.5, carbs: 4.0, fat: 0.3, fiber: 2.0 }
            } else if lower.contains("sourdough") {
                NutritionTable { calories: 130, protein: 4.5, carbs: 25.0, fat: 0.8, fiber: 1.2 }
            } else if lower.contains("purple") {
                NutritionTable { calories: 85, protein: 2.0, carbs: 20.0, fat: 0.2, fiber: 3.5 }
            } else {
                fallback_nutrition(product.name)
            }
        }
        Category::Casual => {
            if lower.contains("nuts") {
                NutritionTable { calories: 180, protein: 6.0, carbs: 6.0, fat: 16.0, fiber: 3.0 }
            } else if lower.contains("seaweed") {
                NutritionTable { calories: 30, protein: 2.0, carbs: 5.0, fat: 0.5, fiber: 1.0 }
            } else if lower.contains("popcorn") {
                NutritionTable { calories: 110, protein: 3.0, carbs: 22.0, fat: 1.2, fiber: 3.6 }
            } else if lower.contains("chips") {
                NutritionTable { calories: 150, protein: 2.0, carbs: 15.0, fat: 9.0, fiber: 1.5 }
            } else {
                fallback_nutrition(product.name)
            }
        }
        Category::Daily => {
            if lower.contains("rice") {
                NutritionTable { calories: 130, protein: 3.0, carbs: 28.0, fat: 0.3, fiber: 0.6 }
            } else if lower.contains("bread") {
                NutritionTable { calories: 110, protein: 4.0, carbs: 21.0, fat: 1.5, fiber: 2.0 }
            } else if lower.contains("quinoa") {
                NutritionTable { calories: 120, protein: 4.4, carbs: 21.3, fat: 1.9, fiber: 2.8 }
            } else if lower.contains("oats") {
                NutritionTable { calories: 150, protein: 5.0, carbs: 27.0, fat: 3.0, fiber: 4.0 }
            } else {
                fallback_nutrition(product.name)
            }
        }
    };

    let serial_hash = fnv1a_64(product.id) % 100_000_000;
    ProductDetailsData {
        serial: format!("{}-{serial_hash:08}", product.id),
        nutrition,
        chemicals: [
            ("Natural Fertilizer", "2 mg/kg", "Organic Growth Enhancement"),
            ("Mineral Supplements", "1.5 mg/kg", "Plant Nutrition"),
            ("Bio-enzymes", "0.5 mg/kg", "Natural Preservation"),
        ],
        certifications: [
            ("Organic Certification", "Global Organic Alliance", "2026-12-31"),
            ("Quality Assurance", "International Food Safety Board", "2026-06-30"),
            ("Halal Certified", "Halal Certification Authority", "2026-12-31"),
        ],
    }
}

fn fallback_nutrition(name: &str) -> NutritionTable {
    let len = name.len() as u32;
    NutritionTable {
        calories: 100 + len * 2,
        protein: (3 + (len % 5)) as f32,
        carbs: (15 + (len % 10)) as f32,
        fat: (1 + (len % 3)) as f32,
        fiber: (2 + (len % 4)) as f32,
    }
}
