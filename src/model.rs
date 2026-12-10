use serde::{Deserialize, Serialize};
use crate::localwasmtime::WasmProduct;

// alterations made with guidance from copilot and chatgpt

#[derive(Serialize, Deserialize, Clone)]
pub struct Product {
    pub id: i32,
    pub sku: String,
    pub name: String,
    pub brand: String,
    pub price_cents: f32,
    pub description: String,
    pub categoryId: i32,
    pub subCategoryId: i32,
    pub isActive: bool,
    pub createdAt
    pub stockQuantity: i32,
    pub image: String
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub id: i32,
    pub name: String,
    pub slug: String,
    pub isActive: bool,
    pub parentCategoryId: Option<i32>,
}

#[derive(Deserialize)]
pub struct ProductInfo {
    pub product_id: i32,
}


impl Into<WasmProduct> for Product {
    fn into(self) -> WasmProduct {
        WasmProduct {
            id: self.id,
            name: self.name,
            description: self.description,
            price: self.price,
            image: self.image,
        }
    }
}

impl From<WasmProduct> for Product {
    fn from(product: WasmProduct) -> Self {
        Self {
            id: product.id,
            name: product.name,
            description: product.description,
            price: product.price,
            image: product.image,
        }
    }
}
