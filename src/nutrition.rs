use crate::data::Product;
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

#[derive(Clone, Copy)]
struct FamilyProfile {
    base: NutritionTable,
    chemicals: [(&'static str, &'static str, &'static str); 3],
    certifications: [(&'static str, &'static str, &'static str); 3],
}

fn any_in(s: &str, keys: &[&str]) -> bool {
    keys.iter().any(|k| s.contains(k))
}

fn family_profile(lower: &str) -> FamilyProfile {
    if any_in(lower, &["wagyu", "kobe", "beef", "steak", "ribeye", "brisket", "foie", "duck", "lamb", "pork", "veal", "poultry", "chicken"]) {
        FamilyProfile {
            base: NutritionTable { calories: 248, protein: 24.5, carbs: 0.2, fat: 18.0, fiber: 0.0 },
            chemicals: [
                ("Heme Iron", "2.6 mg/100g", "Oxygen-Carrying Mineral"),
                ("Creatine", "390 mg/100g", "Natural Muscle Energy"),
                ("Carnosine", "310 mg/100g", "Cellular Antioxidant"),
            ],
            certifications: [
                ("Pasture-Raised Verified", "Global Livestock Council", "2027-03-31"),
                ("Cold-Chain HACCP", "International Food Safety Board", "2026-12-31"),
                ("Origin Traceable", "Estate Reserve Registry", "2027-06-30"),
            ],
        }
    } else if any_in(lower, &["caviar", "roe", "salmon", "trout", "tuna", "mackerel", "sardine", "sea cucumber"]) {
        FamilyProfile {
            base: NutritionTable { calories: 205, protein: 21.0, carbs: 1.0, fat: 12.8, fiber: 0.0 },
            chemicals: [
                ("Omega-3 EPA/DHA", "2.1 g/100g", "Heart & Brain Fatty Acids"),
                ("Astaxanthin", "3.4 mg/100g", "Marine Carotenoid"),
                ("Selenium", "36 mcg/100g", "Trace Antioxidant Mineral"),
            ],
            certifications: [
                ("MSC Sustainable Catch", "Marine Stewardship Council", "2027-05-31"),
                ("Cold-Chain HACCP", "International Food Safety Board", "2026-12-31"),
                ("Wild-Origin Verified", "Nordic Fishery Registry", "2027-02-28"),
            ],
        }
    } else if any_in(lower, &["lobster", "shrimp", "prawn", "crab", "scallop", "oyster", "clam", "mussel"]) {
        FamilyProfile {
            base: NutritionTable { calories: 94, protein: 19.6, carbs: 0.6, fat: 1.3, fiber: 0.0 },
            chemicals: [
                ("Marine Zinc", "2.9 mg/100g", "Immune Support Mineral"),
                ("Omega-3 EPA/DHA", "0.5 g/100g", "Essential Fatty Acids"),
                ("Vitamin B12", "1.6 mcg/100g", "Metabolic Cofactor"),
            ],
            certifications: [
                ("MSC Sustainable Catch", "Marine Stewardship Council", "2027-05-31"),
                ("Flash-Chilled Grade A", "Ocean Fresh Alliance", "2026-11-30"),
                ("ISO 22000", "International Food Safety Board", "2027-04-30"),
            ],
        }
    } else if any_in(lower, &["cheese", "brie", "cheddar", "parmesan", "parmigiano", "gouda", "gruyere", "feta", "mozzarella", "burrata", "camembert", "roquefort", "manchego", "pecorino"]) {
        FamilyProfile {
            base: NutritionTable { calories: 335, protein: 22.0, carbs: 2.2, fat: 26.5, fiber: 0.0 },
            chemicals: [
                ("Bioavailable Calcium", "720 mg/100g", "Bone Matrix Mineral"),
                ("CLA Fatty Acids", "0.9 g/100g", "Grass-Fed Lipid Profile"),
                ("Casein Peptides", "16 g/100g", "Slow-Release Protein"),
            ],
            certifications: [
                ("PDO Heritage Origin", "European Artisan Guild", "2027-06-30"),
                ("Grass-Fed Pasture Milk", "Global Dairy Alliance", "2026-12-31"),
                ("HACCP Aged Cellar", "International Food Safety Board", "2027-01-31"),
            ],
        }
    } else if any_in(lower, &["milk", "yogurt", "kefir", "butter", "cream", "curd", "lassi", "paneer", "ricotta", "skyr", "whey"]) {
        FamilyProfile {
            base: NutritionTable { calories: 145, protein: 8.2, carbs: 6.5, fat: 9.4, fiber: 0.0 },
            chemicals: [
                ("Calcium", "280 mg/100g", "Essential Mineral"),
                ("Live Cultures", "10^8 CFU/g", "Natural Fermentation"),
                ("Riboflavin B2", "0.28 mg/100g", "Cellular Energy Vitamin"),
            ],
            certifications: [
                ("Pasture-Fed A2 Herd", "Global Dairy Alliance", "2027-03-31"),
                ("Antibiotic-Free Tested", "Pure Farm Council", "2026-12-31"),
                ("Halal Certified", "Halal Certification Authority", "2026-12-31"),
            ],
        }
    } else if any_in(lower, &["olive oil", "extra virgin", "oil", "ghee", "tallow"]) {
        FamilyProfile {
            base: NutritionTable { calories: 820, protein: 0.0, carbs: 0.0, fat: 92.0, fiber: 0.0 },
            chemicals: [
                ("Oleic Acid (MUFA)", "72 g/100g", "Monounsaturated Lipid"),
                ("Hydroxytyrosol", "18 mg/100g", "Polyphenol Antioxidant"),
                ("Alpha-Tocopherol", "14 mg/100g", "Natural Vitamin E"),
            ],
            certifications: [
                ("First Cold-Pressed", "Mediterranean Olive Council", "2027-08-31"),
                ("Single-Estate Harvest", "PDO Origin Registry", "2027-02-28"),
                ("ISO 22000 Pure", "International Food Safety Board", "2026-12-31"),
            ],
        }
    } else if any_in(lower, &["honey", "manuka", "nectar", "bird's nest", "syrup"]) {
        FamilyProfile {
            base: NutritionTable { calories: 304, protein: 0.4, carbs: 81.5, fat: 0.0, fiber: 0.2 },
            chemicals: [
                ("Methylglyoxal (MGO)", "260 mg/kg", "Natural Bioactive Compound"),
                ("Invertase Enzymes", "85 units/g", "Raw Unheated Activity"),
                ("Floral Polyphenols", "42 mg/100g", "Wild Blossom Antioxidants"),
            ],
            certifications: [
                ("Raw Unfiltered Verified", "Global Apiary Alliance", "2027-04-30"),
                ("Pollen Purity Tested", "International Food Safety Board", "2026-12-31"),
                ("Halal Certified", "Halal Certification Authority", "2026-12-31"),
            ],
        }
    } else if any_in(lower, &["matcha"]) {
        FamilyProfile {
            base: NutritionTable { calories: 295, protein: 28.0, carbs: 38.0, fat: 4.5, fiber: 34.0 },
            chemicals: [
                ("L-Theanine", "24 mg/g", "Calm Focus Amino Acid"),
                ("EGCG Catechins", "110 mg/g", "Green Leaf Polyphenol"),
                ("Chlorophyll", "14 mg/g", "Shade-Grown Leaf Pigment"),
            ],
            certifications: [
                ("Ceremonial Grade", "Uji Tea Guild", "2027-05-31"),
                ("JAS Organic Certified", "Global Organic Alliance", "2026-12-31"),
                ("Heavy-Metal Screened", "International Food Safety Board", "2027-01-31"),
            ],
        }
    } else if any_in(lower, &["tea", "oolong", "sencha", "earl grey", "darjeeling", "assam", "chamomile", "pu-erh", "jasmine", "chai", "gyokuro", "white tea"]) {
        FamilyProfile {
            base: NutritionTable { calories: 18, protein: 1.5, carbs: 3.2, fat: 0.2, fiber: 1.0 },
            chemicals: [
                ("L-Theanine", "12 mg/g", "Soothing Amino Acid"),
                ("Tea Polyphenols", "165 mg/g", "Whole-Leaf Antioxidants"),
                ("Theaflavins", "18 mg/g", "Aromatic Brew Compound"),
            ],
            certifications: [
                ("Single-Estate Loose Leaf", "Heritage Tea Council", "2027-06-30"),
                ("Organic Cultivation", "Global Organic Alliance", "2026-12-31"),
                ("Fair Trade Harvest", "Ethical Growers Board", "2027-03-31"),
            ],
        }
    } else if any_in(lower, &["coffee", "espresso", "arabica", "roast", "aa selection", "caffeine", "bourbon", "geisha", "typica", "single-origin"]) {
        FamilyProfile {
            base: NutritionTable { calories: 22, protein: 1.8, carbs: 2.5, fat: 0.8, fiber: 0.5 },
            chemicals: [
                ("Chlorogenic Acids", "45 mg/g", "Roast Antioxidant Complex"),
                ("Trigonelline", "9 mg/g", "Aroma Precursor Alkaloid"),
                ("Natural Caffeine", "13 mg/g", "Clean Energy Compound"),
            ],
            certifications: [
                ("Specialty Grade 86+", "Specialty Coffee Guild", "2027-04-30"),
                ("Direct-Trade Estate", "Ethical Growers Board", "2026-12-31"),
                ("Shade-Grown Organic", "Global Organic Alliance", "2027-02-28"),
            ],
        }
    } else if any_in(lower, &["chocolate", "cacao", "couverture", "cocoa", "ganache", "praline", "cognac"]) {
        FamilyProfile {
            base: NutritionTable { calories: 535, protein: 7.4, carbs: 43.0, fat: 36.5, fiber: 9.2 },
            chemicals: [
                ("Cacao Flavanols", "620 mg/100g", "Heart-Healthy Polyphenols"),
                ("Theobromine", "480 mg/100g", "Gentle Mood Compound"),
                ("Magnesium", "210 mg/100g", "Essential Relaxation Mineral"),
            ],
            certifications: [
                ("Single-Origin Cacao", "Fine Cacao Institute", "2027-05-31"),
                ("Fair Trade Verified", "Ethical Growers Board", "2026-12-31"),
                ("Halal Certified", "Halal Certification Authority", "2026-12-31"),
            ],
        }
    } else if any_in(lower, &["saffron", "turmeric", "pepper", "cardamom", "cinnamon", "clove", "cumin", "paprika", "vanilla", "nutmeg", "star anise", "sumac", "spice", "masala", "fennel", "coriander"]) {
        FamilyProfile {
            base: NutritionTable { calories: 310, protein: 10.5, carbs: 58.0, fat: 6.2, fiber: 18.0 },
            chemicals: [
                ("Volatile Essential Oils", "3.8% w/w", "Concentrated Aroma Terpenes"),
                ("Botanical Polyphenols", "290 mg/100g", "Natural Antioxidant Load"),
                ("Piperine / Crocin", "1.4% w/w", "Signature Bioactive Ester"),
            ],
            certifications: [
                ("ISO Grade-1 Purity", "Spice Quality Authority", "2027-06-30"),
                ("Single-Region Harvest", "Global Organic Alliance", "2026-12-31"),
                ("Non-Irradiated Whole", "International Food Safety Board", "2027-01-31"),
            ],
        }
    } else if any_in(lower, &["almond", "walnut", "cashew", "pistachio", "macadamia", "hazelnut", "pecan", "pine nut", "nut"]) {
        FamilyProfile {
            base: NutritionTable { calories: 590, protein: 17.5, carbs: 16.0, fat: 51.0, fiber: 8.5 },
            chemicals: [
                ("Vitamin E Tocopherols", "18 mg/100g", "Lipid Antioxidant"),
                ("Magnesium", "225 mg/100g", "Cellular Cofactor"),
                ("Plant Sterols", "145 mg/100g", "Heart-Support Compound"),
            ],
            certifications: [
                ("Raw Orchard Grade", "Global Nut Council", "2027-04-30"),
                ("Aflatoxin-Free Tested", "International Food Safety Board", "2026-12-31"),
                ("Halal Certified", "Halal Certification Authority", "2026-12-31"),
            ],
        }
    } else if any_in(lower, &["sourdough", "baguette", "brioche", "focaccia", "ciabatta", "bread", "rye", "loaf", "boule", "batard", "croissant", "bun"]) {
        FamilyProfile {
            base: NutritionTable { calories: 255, protein: 8.8, carbs: 49.0, fat: 2.8, fiber: 4.1 },
            chemicals: [
                ("Organic Lactic Acids", "0.45% w/w", "Long-Ferment Digestibility"),
                ("Whole-Grain Thiamine", "0.32 mg/100g", "Vitamin B1 Nutrient"),
                ("Resistant Starch", "2.6 g/100g", "Prebiotic Fiber Fraction"),
            ],
            certifications: [
                ("Wild-Starter Fermented", "Artisan Bakers Guild", "2027-02-28"),
                ("Unbleached Stone-Mill", "Heritage Grain Board", "2026-12-31"),
                ("Halal Certified", "Halal Certification Authority", "2026-12-31"),
            ],
        }
    } else if any_in(lower, &["spaghetti", "penne", "rigatoni", "tagliatelle", "fusilli", "farfalle", "fettuccine", "orzo", "gnocchi", "linguine", "pasta", "macaroni"]) {
        FamilyProfile {
            base: NutritionTable { calories: 356, protein: 12.6, carbs: 72.0, fat: 1.8, fiber: 3.4 },
            chemicals: [
                ("Durum Gliadin Matrix", "12.4 g/100g", "Al Dente Texture Protein"),
                ("Folate (Vitamin B9)", "42 mcg/100g", "Natural Grain Vitamin"),
                ("Trace Selenium", "48 mcg/100g", "Antioxidant Mineral"),
            ],
            certifications: [
                ("Bronze-Die Extruded", "Italian Pasta Guild", "2027-06-30"),
                ("Slow Air-Dried 36h", "Heritage Grain Board", "2026-12-31"),
                ("Non-GMO Semolina", "International Food Safety Board", "2027-03-31"),
            ],
        }
    } else if any_in(lower, &["cookie", "biscuit", "shortbread", "snap", "macaron", "wafer", "brownie", "sable", "madeleine"]) {
        FamilyProfile {
            base: NutritionTable { calories: 445, protein: 6.1, carbs: 61.0, fat: 19.5, fiber: 2.8 },
            chemicals: [
                ("Cultured Butterfat", "14 g/100g", "Natural Rich Flavor"),
                ("Vanilla Vanillin", "12 mg/100g", "Real Bean Aromatic"),
                ("Whole-Grain Minerals", "1.1 g/100g", "Trace Iron & Potassium"),
            ],
            certifications: [
                ("Small-Batch Baked", "Artisan Confectionery Guild", "2027-02-28"),
                ("No Artificial Flavors", "International Food Safety Board", "2026-12-31"),
                ("Halal Certified", "Halal Certification Authority", "2026-12-31"),
            ],
        }
    } else if any_in(lower, &["chip", "puff", "popcorn", "crisp", "seaweed", "cracker", "pretzel", "nacho", "snack"]) {
        FamilyProfile {
            base: NutritionTable { calories: 420, protein: 7.4, carbs: 56.0, fat: 18.2, fiber: 5.5 },
            chemicals: [
                ("Sea-Salt Electrolytes", "410 mg/100g", "Balanced Trace Minerals"),
                ("Resistant Starch", "3.8 g/100g", "Slow-Release Crisp Base"),
                ("Natural Iodine/Fiber", "42 mcg/100g", "Clean Savory Micronutrients"),
            ],
            certifications: [
                ("Kettle-Crafted Small Lot", "Clean Snack Alliance", "2027-01-31"),
                ("Zero Trans Fat", "International Food Safety Board", "2026-12-31"),
                ("Halal Certified", "Halal Certification Authority", "2026-12-31"),
            ],
        }
    } else if any_in(lower, &["oats", "granola", "muesli", "crunch", "bran", "flake"]) {
        FamilyProfile {
            base: NutritionTable { calories: 382, protein: 12.2, carbs: 63.0, fat: 8.6, fiber: 9.8 },
            chemicals: [
                ("Beta-Glucan Fiber", "4.2 g/100g", "Heart-Healthy Soluble Fiber"),
                ("Avenanthramides", "26 mg/100g", "Oat-Specific Antioxidants"),
                ("Manganese", "3.6 mg/100g", "Energy Metabolism Mineral"),
            ],
            certifications: [
                ("Whole-Grain Certified", "Heritage Grain Board", "2027-05-31"),
                ("Glyphosate-Free Tested", "Global Organic Alliance", "2026-12-31"),
                ("Halal Certified", "Halal Certification Authority", "2026-12-31"),
            ],
        }
    } else if any_in(lower, &["rice", "quinoa", "dal", "lentil", "millet", "barley", "farro", "buckwheat", "chickpea", "bean", "rajma", "moong", "chana", "grain"]) {
        FamilyProfile {
            base: NutritionTable { calories: 145, protein: 6.2, carbs: 26.5, fat: 1.4, fiber: 4.8 },
            chemicals: [
                ("Complex Polysaccharides", "24 g/100g", "Sustained Energy Fuel"),
                ("Essential Amino Acids", "5.8 g/100g", "Complete Plant Protein"),
                ("Plant Iron & Folate", "2.1 mg/100g", "Blood & Energy Support"),
            ],
            certifications: [
                ("Organic Heritage Seed", "Global Organic Alliance", "2027-04-30"),
                ("Unpolished Whole Bran", "Heritage Grain Board", "2026-12-31"),
                ("Halal Certified", "Halal Certification Authority", "2026-12-31"),
            ],
        }
    } else if any_in(lower, &["jam", "spread", "marmalade", "compote", "conserve", "preserve", "jelly", "chutney"]) {
        FamilyProfile {
            base: NutritionTable { calories: 220, protein: 0.6, carbs: 54.0, fat: 0.2, fiber: 2.4 },
            chemicals: [
                ("Fruit Pectin", "1.4 g/100g", "Natural Gel Fiber"),
                ("Fruit Anthocyanins", "38 mg/100g", "Rich Jewel Antioxidants"),
                ("Organic Fruit Acids", "0.8% w/w", "Balanced Tart Brightness"),
            ],
            certifications: [
                ("70% Whole Fruit Verified", "Artisan Preserves Guild", "2027-03-31"),
                ("Zero Corn Syrup", "International Food Safety Board", "2026-12-31"),
                ("Halal Certified", "Halal Certification Authority", "2026-12-31"),
            ],
        }
    } else if any_in(lower, &["juice", "elixir", "press", "smoothie", "cider", "kombucha", "tonic", "drink", "soda", "sparkling"]) {
        FamilyProfile {
            base: NutritionTable { calories: 48, protein: 0.6, carbs: 11.2, fat: 0.1, fiber: 0.8 },
            chemicals: [
                ("Vitamin C (Ascorbic)", "44 mg/100ml", "Immune Antioxidant"),
                ("Citrus Bioflavonoids", "28 mg/100ml", "Cold-Press Phytonutrients"),
                ("Potassium Electrolytes", "185 mg/100ml", "Natural Hydration Mineral"),
            ],
            certifications: [
                ("Hydraulic Cold-Pressed", "Fresh Beverage Council", "2027-02-28"),
                ("Zero Concentrate Added", "International Food Safety Board", "2026-12-31"),
                ("Halal Certified", "Halal Certification Authority", "2026-12-31"),
            ],
        }
    } else if any_in(lower, &["truffle", "mushroom", "shiitake", "porcini", "chanterelle", "morel", "enoki", "oyster", "fungi", "matsutake"]) {
        FamilyProfile {
            base: NutritionTable { calories: 58, protein: 4.8, carbs: 7.5, fat: 0.6, fiber: 3.8 },
            chemicals: [
                ("Ergothioneine", "14 mg/100g", "Rare Fungal Antioxidant"),
                ("Beta-Glucan", "2.4 g/100g", "Immune Support Fiber"),
                ("Umami Guanylate", "95 mg/100g", "Deep Savory Nucleotide"),
            ],
            certifications: [
                ("Wild-Foraged Inspected", "Mycology Quality Guild", "2027-01-31"),
                ("Cold-Packed Fresh", "International Food Safety Board", "2026-12-31"),
                ("Organic Forest Origin", "Global Organic Alliance", "2027-04-30"),
            ],
        }
    } else if any_in(lower, &["avocado"]) {
        FamilyProfile {
            base: NutritionTable { calories: 162, protein: 2.0, carbs: 8.5, fat: 14.8, fiber: 6.7 },
            chemicals: [
                ("Oleic Monounsaturates", "9.8 g/100g", "Heart-Healthy Cream Fat"),
                ("Potassium", "485 mg/100g", "Electrolyte Balance"),
                ("Lutein & Zeaxanthin", "270 mcg/100g", "Eye Health Carotenoids"),
            ],
            certifications: [
                ("Single-Orchard Harvest", "Global Organic Alliance", "2027-03-31"),
                ("Ripeness-Checked Lot", "International Food Safety Board", "2026-12-31"),
                ("Halal Certified", "Halal Certification Authority", "2026-12-31"),
            ],
        }
    } else if any_in(lower, &["berry", "strawberry", "blueberry", "raspberry", "blackberry", "currant", "cranberry", "cherry"]) {
        FamilyProfile {
            base: NutritionTable { calories: 52, protein: 1.0, carbs: 12.2, fat: 0.3, fiber: 3.4 },
            chemicals: [
                ("Anthocyanins", "160 mg/100g", "Deep Berry Polyphenols"),
                ("Vitamin C", "38 mg/100g", "Natural Immunity Vitamin"),
                ("Ellagic Acid", "22 mg/100g", "Cellular Protection"),
            ],
            certifications: [
                ("Dawn-Picked Organic", "Global Organic Alliance", "2027-03-31"),
                ("Residue-Free Tested", "International Food Safety Board", "2026-12-31"),
                ("Halal Certified", "Halal Certification Authority", "2026-12-31"),
            ],
        }
    } else if any_in(lower, &["lemon", "lime", "orange", "grapefruit", "yuzu", "mandarin", "clementine", "tangerine", "pomelo", "citrus"]) {
        FamilyProfile {
            base: NutritionTable { calories: 44, protein: 0.9, carbs: 10.6, fat: 0.2, fiber: 2.3 },
            chemicals: [
                ("Ascorbic Acid (Vit C)", "53 mg/100g", "Bright Citrus Antioxidant"),
                ("Hesperidin", "42 mg/100g", "Vascular Bioflavonoid"),
                ("Citric Acid", "1.1 g/100g", "Natural Zesty Brightness"),
            ],
            certifications: [
                ("Wax-Free Orchard Peel", "Global Organic Alliance", "2027-04-30"),
                ("Peak Brix Tested", "International Food Safety Board", "2026-12-31"),
                ("Halal Certified", "Halal Certification Authority", "2026-12-31"),
            ],
        }
    } else if any_in(lower, &["mango", "dragon fruit", "mangosteen", "papaya", "pineapple", "lychee", "passion", "rambutan", "guava", "kiwi"]) {
        FamilyProfile {
            base: NutritionTable { calories: 64, protein: 0.9, carbs: 16.0, fat: 0.3, fiber: 2.6 },
            chemicals: [
                ("Beta-Carotene", "640 mcg/100g", "Tropical Vitamin A Precursor"),
                ("Vitamin C", "42 mg/100g", "Fresh Bright Immunity"),
                ("Digestive Enzymes", "32 mg/100g", "Natural Fruit Proteases"),
            ],
            certifications: [
                ("Tree-Ripened Estate", "Tropical Growers Council", "2027-05-31"),
                ("Organic Certification", "Global Organic Alliance", "2026-12-31"),
                ("Halal Certified", "Halal Certification Authority", "2026-12-31"),
            ],
        }
    } else if any_in(lower, &["melon", "watermelon", "cantaloupe", "honeydew"]) {
        FamilyProfile {
            base: NutritionTable { calories: 34, protein: 0.7, carbs: 8.2, fat: 0.2, fiber: 0.9 },
            chemicals: [
                ("Lycopene / Carotene", "4.5 mg/100g", "Hydrating Antioxidant"),
                ("L-Citrulline", "180 mg/100g", "Natural Recovery Amino Acid"),
                ("Bound Water", "91% w/w", "Electrolyte Hydration"),
            ],
            certifications: [
                ("Field-Ripened Brix 12+", "Global Organic Alliance", "2027-06-30"),
                ("Quality Assurance", "International Food Safety Board", "2026-12-31"),
                ("Halal Certified", "Halal Certification Authority", "2026-12-31"),
            ],
        }
    } else if any_in(lower, &["apple", "pear", "peach", "plum", "fig", "apricot", "nectarine", "pomegranate", "grape", "date"]) {
        FamilyProfile {
            base: NutritionTable { calories: 58, protein: 0.6, carbs: 14.5, fat: 0.2, fiber: 2.8 },
            chemicals: [
                ("Quercetin", "14 mg/100g", "Orchard Skin Polyphenol"),
                ("Soluble Pectin", "1.6 g/100g", "Gut-Friendly Fiber"),
                ("Potassium", "145 mg/100g", "Balanced Mineral"),
            ],
            certifications: [
                ("Organic Orchard", "Global Organic Alliance", "2027-04-30"),
                ("Cold-Stored Crisp", "International Food Safety Board", "2026-12-31"),
                ("Halal Certified", "Halal Certification Authority", "2026-12-31"),
            ],
        }
    } else {
        // Tomatoes, veggies, greens, herbs, aromatics, microgreens
        FamilyProfile {
            base: NutritionTable { calories: 38, protein: 2.3, carbs: 7.4, fat: 0.3, fiber: 2.9 },
            chemicals: [
                ("Chlorophyll & Lutein", "4.2 mg/100g", "Fresh Leaf Phytonutrients"),
                ("Vitamin K & Folate", "115 mcg/100g", "Essential Micronutrients"),
                ("Natural Nitrates", "28 mg/100g", "Soil-Nourished Vitality"),
            ],
            certifications: [
                ("Organic Harvest", "Global Organic Alliance", "2026-12-31"),
                ("Pesticide-Free Tested", "International Food Safety Board", "2027-02-28"),
                ("Halal Certified", "Halal Certification Authority", "2026-12-31"),
            ],
        }
    }
}

pub fn product_details_data(product: &Product) -> ProductDetailsData {
    let lower = product.name.to_ascii_lowercase();
    let profile = family_profile(&lower);
    let h = fnv1a_64(product.id);
    // Gentle deterministic micro-variation (±6%) so items within the same food family read authentically.
    let v = 0.94 + ((h % 13) as f32) * 0.01;
    let nutrition = NutritionTable {
        calories: ((profile.base.calories as f32) * v).round().max(1.0) as u32,
        protein: ((profile.base.protein * v) * 10.0).round() / 10.0,
        carbs: ((profile.base.carbs * v) * 10.0).round() / 10.0,
        fat: ((profile.base.fat * v) * 10.0).round() / 10.0,
        fiber: ((profile.base.fiber * v) * 10.0).round() / 10.0,
    };

    let serial_hash = h % 100_000_000;
    ProductDetailsData {
        serial: format!("{}-{serial_hash:08}", product.id),
        nutrition,
        chemicals: profile.chemicals,
        certifications: profile.certifications,
    }
}
