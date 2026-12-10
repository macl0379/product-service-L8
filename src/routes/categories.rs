// ChatGPT added code to provide functionality for GET categories
use crate::startup::AppState;
use actix_web::{web, HttpResponse};

pub async fn get_categories(
    data: web::Data<AppState>,
) -> HttpResponse {
    let categories = data.categories.lock().unwrap();

    HttpResponse::Ok().json(&*categories)
}

pub async fn get_category(
    data: web::Data<AppState>,
    path: web::Path<i32>,
) -> HttpResponse {
    let categories = data.categories.lock().unwrap();
    let category_id = path.into_inner();

    match categories.iter().find(|c| c.id == category_id) {
        Some(category) => HttpResponse::Ok().json(category),
        None => HttpResponse::NotFound().body("Category not found"),
    }
}