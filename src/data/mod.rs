pub mod catalog;
pub mod constants;
pub mod types;

pub use catalog::PRODUCTS;
pub use types::*;

pub fn find_product(id: &str) -> Option<&'static Product> {
    PRODUCTS.iter().find(|p| p.id == id)
}
