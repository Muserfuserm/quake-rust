use std::collections::HashMap;
use std::sync::OnceLock;

pub mod catalog;
pub mod constants;
pub mod product_gallery;
pub mod types;

pub use catalog::PRODUCTS;
pub use product_gallery::{complementary_products, distinct_gallery_urls};
pub use types::*;

static PRODUCT_INDEX: OnceLock<HashMap<&'static str, &'static Product>> = OnceLock::new();

pub fn find_product(id: &str) -> Option<&'static Product> {
    let map = PRODUCT_INDEX.get_or_init(|| {
        let mut m = HashMap::with_capacity(PRODUCTS.len());
        for p in PRODUCTS {
            m.insert(p.id, p);
        }
        m
    });
    map.get(id).copied()
}
