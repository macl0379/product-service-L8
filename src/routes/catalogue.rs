// Database-backed catalogue; API keys and existing category relationships are unchanged.
use actix_web::{error, web, HttpResponse, Result};
use futures_util::TryStreamExt;
use mongodb::bson::{doc, from_document, to_document, Document};
use crate::{model::{Product, ProductInfo}, startup::AppState};

pub(super) fn db_error(_: impl std::fmt::Display) -> actix_web::Error {
    log::error!("Catalogue database operation failed");
    error::ErrorServiceUnavailable("Catalogue database unavailable")
}
pub(super) fn product_filter(id: i32) -> Document {
    doc! {"_id": id, "id": id}
}
pub(super) fn decode(d: Document) -> Result<Product> {
    from_document(d).map_err(db_error)
}
async fn stored(s: &AppState, id: i32) -> Result<Product> {
    let d = s.products.find_one(product_filter(id)).await.map_err(db_error)?
        .ok_or_else(|| error::ErrorNotFound("Product not found"))?;
    decode(d)
}
pub async fn ready(s: web::Data<AppState>) -> Result<HttpResponse> {
    s.db.run_command(doc! {"ping": 1}).await.map_err(db_error)?;
    Ok(HttpResponse::Ok().json(serde_json::json!({"status": "ready"})))
}
pub async fn get_products(s: web::Data<AppState>) -> Result<HttpResponse> {
    let docs: Vec<Document> = s.products.find(doc! {}).await.map_err(db_error)?
        .try_collect().await.map_err(db_error)?;
    let products: Vec<Product> = docs.into_iter().map(decode).collect::<Result<_>>()?;
    Ok(HttpResponse::Ok().json(products))
}
pub async fn get_product(s: web::Data<AppState>, path: web::Path<ProductInfo>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(stored(&s, path.product_id).await?))
}
fn validate(s: &AppState, p: &Product) -> Result<()> {
    if p.id <= 0 || p.name.trim().is_empty() || p.sku.trim().is_empty()
        || p.brand.trim().is_empty() || !p.price_cents.is_finite()
        || p.price_cents < 0.0 || p.price_cents.fract() != 0.0
        || p.price_cents > 10_000_000.0 || p.stock_quantity < 0 {
        return Err(error::ErrorBadRequest("Invalid product details"));
    }
    let categories = s.categories.lock().map_err(|_| error::ErrorInternalServerError("Category state unavailable"))?;
    let parent = categories.iter().any(|c| c.id == p.category_id && c.is_active && c.parent_category_id.is_none());
    let child = categories.iter().any(|c| c.id == p.sub_category_id && c.is_active && c.parent_category_id == Some(p.category_id));
    if !parent || !child { return Err(error::ErrorBadRequest("Invalid category hierarchy")); }
    Ok(())
}
async fn check_sku(s: &AppState, p: &Product) -> Result<()> {
    // Prototype: check case-insensitive SKU uniqueness; IDs are enforced by _id.
    let docs: Vec<Document> = s.products.find(doc! {"id": {"$ne":p.id}}).await
        .map_err(db_error)?.try_collect().await.map_err(db_error)?;
    for d in docs {
        if decode(d)?.sku.trim().eq_ignore_ascii_case(p.sku.trim()) {
            return Err(error::ErrorConflict("SKU already exists"));
        }
    }
    Ok(())
}
pub async fn add_product(s: web::Data<AppState>, body: web::Json<Product>) -> Result<HttpResponse> {
    let p = body.into_inner();
    validate(&s, &p)?;
    check_sku(&s, &p).await?;
    if s.products.find_one(product_filter(p.id)).await.map_err(db_error)?.is_some() {
        return Err(error::ErrorConflict("Product ID already exists"));
    }
    let mut d = to_document(&p).map_err(db_error)?;
    d.insert("_id", p.id);
    s.products.insert_one(d).await.map_err(db_error)?;
    Ok(HttpResponse::Created().json(p))
}
pub async fn update_product(s: web::Data<AppState>, body: web::Json<Product>) -> Result<HttpResponse> {
    let mut p = body.into_inner();
    let old = stored(&s, p.id).await?;
    p.created_at = old.created_at;
    p.stock_quantity = old.stock_quantity;
    validate(&s, &p)?;
    check_sku(&s, &p).await?;
    let mut d = to_document(&p).map_err(db_error)?;
    // Never overwrite a concurrent reservation or restock.
    d.remove("stock_quantity");
    d.remove("id");
    s.products.update_one(product_filter(p.id), doc! {"$set": d}).await.map_err(db_error)?;
    Ok(HttpResponse::Ok().json(stored(&s, p.id).await?))
}
pub async fn delete_product(s: web::Data<AppState>, path: web::Path<ProductInfo>) -> Result<HttpResponse> {
    // Soft deletion preserves an order's ability to release existing stock.
    let result = s.products.update_one(product_filter(path.product_id),
        doc! {"$set": {"is_active": false}}).await.map_err(db_error)?;
    if result.matched_count == 0 { return Err(error::ErrorNotFound("Product not found")); }
    Ok(HttpResponse::NoContent().finish())
}
