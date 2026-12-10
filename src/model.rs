use serde::{Deserialize, Serialize};

// alterations made with guidance from copilot and chatgpt

#[derive(Serialize, Deserialize, Clone)]
pub struct Product {
    pub id: i32,
    pub sku: String,
    pub name: String,
    pub brand: String,
    pub price_cents: f32,
    pub description: String,
    pub category_id: i32,
    pub sub_category_id: i32,
    pub is_active: bool,
    pub created_at: String,
    pub stock_quantity: i32,
    pub image: String
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Category {
    pub id: i32,
    pub name: String,
    pub slug: String,
    pub is_active: bool,
    pub parent_category_id: Option<i32>,
}

#[derive(Deserialize)]
pub struct ProductInfo {
    pub product_id: i32,
}
