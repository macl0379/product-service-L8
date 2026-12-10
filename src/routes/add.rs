// ChatGPT was used to create new handling for product keys and validations
use actix_web::{web, HttpResponse};

use crate::model::{Product, Category};
use crate::startup::AppState;

// Validate product properties and category relationships
pub(super) fn validate_product(
    product: &Product,
    categories: &[Category],
) -> Result<(), &'static str> {

    if product.name.trim().is_empty() {
        return Err("Product name is required");
    }

    if product.sku.trim().is_empty() {
        return Err("SKU is required");
    }

    if product.brand.trim().is_empty() {
        return Err("Brand is required");
    }

    if !product.price_cents.is_finite()
        || product.price_cents < 0.0
        || product.price_cents.fract() != 0.0
    {
        return Err("Price must be a nonnegative whole number of cents");
    }

    if product.stock_quantity < 0 {
        return Err("Stock quantity cannot be negative");
    }

    // Validate the primary category
    let category = categories.iter().find(|c| {
        c.id == product.category_id
            && c.is_active
            && c.parent_category_id.is_none()
    });

    if category.is_none() {
        return Err("Invalid primary category");
    }

    // Validate the subcategory and its parent relationship
    let subcategory = categories.iter().find(|c| {
        c.id == product.sub_category_id
            && c.is_active  
            && c.parent_category_id == Some(product.category_id)
    });

    if subcategory.is_none() {
        return Err("Invalid subcategory for the selected category");
    }

    Ok(())
}

pub async fn add_product(
    data: web::Data<AppState>,
    body: web::Json<Product>,
) -> HttpResponse {

    let mut product = body.into_inner();

    // Validate product information
    {
        let categories = data.categories.lock().unwrap();

        if let Err(message) = validate_product(&product, &categories) {
            return HttpResponse::BadRequest().body(message);
        }
    }

    let mut products = data.products.lock().unwrap();

    // Prevent duplicate SKUs
    if products.iter().any(|p| {
        p.sku.trim().eq_ignore_ascii_case(product.sku.trim())
    }) {
        return HttpResponse::Conflict().body("SKU already exists");
    }

    // Generate a new unique integer product ID
    let new_id = match products.iter()
        .map(|p| p.id)
        .max()
        .unwrap_or(0)
        .checked_add(1)
    {
        Some(id) => id,
        None => {
            return HttpResponse::InternalServerError()
                .body("Unable to generate product ID");
        }
    };

    product.id = new_id;

    // Store the new product
    products.push(product.clone());

    HttpResponse::Created().json(product)
}