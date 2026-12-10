// ChatGPT was used to add a change delete route to make products inactive
// The goal here is to make it inactive and put product data into cold storage
use crate::model::ProductInfo;
use crate::startup::AppState;
use actix_web::{web, Error, HttpResponse};

pub async fn delete_product(
    data: web::Data<AppState>,
    path: web::Path<ProductInfo>,
) -> Result<HttpResponse, Error> {

    let mut products = data.products.lock().unwrap();

    match products.iter_mut().find(|p| p.id == path.product_id) {
        Some(product) => {
            product.is_active = false;

            Ok(HttpResponse::Ok().json(product))
        }
        None => {
            Ok(HttpResponse::NotFound().body("Product not found"))
        }
    }
}