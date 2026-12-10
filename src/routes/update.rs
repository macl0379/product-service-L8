// ChatGPT was used to handle new product keys and validation 

use actix_web::{web, HttpResponse};

use crate::model::Product;
use crate::startup::AppState;
use super::add::validate_product;

pub async fn update_product(
    data: web::Data<AppState>,
    body: web::Json<Product>,
) -> HttpResponse {

    let mut product = body.into_inner();

    // Validate updated product information
    {
        let categories = data.categories.lock().unwrap();

        if let Err(message) = validate_product(&product, &categories) {
            return HttpResponse::BadRequest().body(message);
        }
    }

    let mut products = data.products.lock().unwrap();

    // Find the existing product
    let index = match products.iter().position(|p| p.id == product.id) {
        Some(index) => index,
        None => {
            return HttpResponse::NotFound()
                .body("Product not found");
        }
    };

    // Ensure the SKU is not assigned to another product
    if products.iter().any(|p| {
        p.id != product.id
            && p.sku.trim().eq_ignore_ascii_case(product.sku.trim())
    }) {
        return HttpResponse::Conflict().body("SKU already exists");
    }

    // Preserve the original creation timestamp
    product.created_at = products[index].created_at.clone();

    // Preserve inventory managed by the inventory endpoint
    product.stock_quantity = products[index].stock_quantity;

    // Replace the existing product
    products[index] = product.clone();

    HttpResponse::Ok().json(product)
}