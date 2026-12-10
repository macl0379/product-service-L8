// ChatGPT generated code to add inventory numbers
use crate::startup::AppState;
use actix_web::{web, HttpResponse};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct InventoryUpdate {
    pub stock_quantity: i32,
}

pub async fn update_inventory(
    data: web::Data<AppState>,
    path: web::Path<i32>,
    body: web::Json<InventoryUpdate>,
) -> HttpResponse {

    let product_id = path.into_inner();

    if body.stock_quantity < 0 {
        return HttpResponse::BadRequest()
            .body("Stock quantity cannot be negative");
    }

    let mut products = data.products.lock().unwrap();

    match products.iter_mut().find(|p| p.id == product_id) {
        Some(product) => {
            product.stock_quantity = body.stock_quantity;

            HttpResponse::Ok().json(product)
        }
        None => HttpResponse::NotFound().body("Product not found"),
    }
}