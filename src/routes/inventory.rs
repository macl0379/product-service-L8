// Persistent manual stock adjustments and idempotent order reservations.
use actix_web::{error, web, HttpResponse, Result};
use mongodb::{bson::{doc, Document}, options::ReturnDocument};
use serde::Deserialize;
use crate::startup::AppState;
use super::catalogue::{db_error, decode, product_filter};

#[derive(Deserialize)]
pub struct InventoryUpdate {
    pub stock_quantity: i32,
}
pub async fn update_inventory(s: web::Data<AppState>, path: web::Path<i32>, body: web::Json<InventoryUpdate>) -> Result<HttpResponse> {
    if body.stock_quantity < 0 {
        return Err(error::ErrorBadRequest("Stock quantity cannot be negative"));
    }
    let d = s.products.find_one_and_update(product_filter(*path),
        doc! {"$set": {"stock_quantity": body.stock_quantity}})
        .return_document(ReturnDocument::After).await.map_err(db_error)?
        .ok_or_else(|| error::ErrorNotFound("Product not found"))?;
    Ok(HttpResponse::Ok().json(decode(d)?))
}

#[derive(Deserialize)]
pub struct Reservation {
    pub order_id: String,
    pub quantity: i32,
}
fn valid_uuid(s: &str) -> bool {
    s.len() == 36 && s.bytes().enumerate().all(|(i,b)| {
        if matches!(i, 8 | 13 | 18 | 23) { b == b'-' } else { b.is_ascii_hexdigit() }
    })
}
fn key(r: &Reservation) -> Result<String> {
    if !valid_uuid(&r.order_id) || !(1..=20).contains(&r.quantity) {
        return Err(error::ErrorBadRequest("Invalid reservation"));
    }
    // UUID validation also prevents injecting a Mongo field path.
    Ok(format!("inventory_reservations.{}", r.order_id))
}
fn record(r: &Reservation, state: &str) -> Document {
    doc! {"quantity": r.quantity, "state":state}
}
fn field(key: &str, value: Document) -> Document {
    let mut d = Document::new();
    d.insert(key, value);
    d
}
fn existing<'a>(d: &'a Document, r: &Reservation) -> Option<&'a Document> {
    d.get_document("inventory_reservations").ok()?.get_document(&r.order_id).ok()
}

pub async fn reserve_inventory(s: web::Data<AppState>, path: web::Path<i32>, r: web::Json<Reservation>) -> Result<HttpResponse> {
    let key = key(&r)?;
    let mut filter = product_filter(*path);
    filter.insert("is_active", true);
    filter.insert("stock_quantity", doc! {"$gte": r.quantity});
    filter.insert(key.as_str(), doc! {"$exists": false});
    let result = s.products.update_one(filter, doc! {
        "$inc": {"stock_quantity": -r.quantity},
        "$set": field(&key, record(&r, "reserved"))
    }).await.map_err(db_error)?;
    if result.matched_count == 1 { return Ok(HttpResponse::NoContent().finish()); }
    // A repeated request for an already reserved line is successful, even at zero stock.
    let d = s.products.find_one(product_filter(*path)).await.map_err(db_error)?
        .ok_or_else(|| error::ErrorNotFound("Product not found"))?;
    if let Some(old) = existing(&d, &r) {
        if old.get_i32("quantity").ok() == Some(r.quantity)
            && old.get_str("state").ok() == Some("reserved") {
            return Ok(HttpResponse::NoContent().finish());
        }
    }
    Err(error::ErrorConflict("Insufficient stock or reservation conflict"))
}

pub async fn release_inventory(s: web::Data<AppState>, path: web::Path<i32>, r: web::Json<Reservation>) -> Result<HttpResponse> {
    let key = key(&r)?;
    // Atomic release: only a previously reserved line increments inventory.
    // If never reserved, create a released marker to prevent a delayed reserve.
    for _ in 0..3 {
        let mut filter = product_filter(*path);
        filter.insert(format!("{key}.quantity"), r.quantity);
        filter.insert(format!("{key}.state"), "reserved");
        let result = s.products.update_one(filter, doc! {
            "$inc": {"stock_quantity": r.quantity},
            "$set": field(&key, record(&r, "released"))
        }).await.map_err(db_error)?;
        if result.matched_count == 1 { return Ok(HttpResponse::NoContent().finish()); }
        let d = s.products.find_one(product_filter(*path)).await.map_err(db_error)?;
        let Some(d) = d else { return Ok(HttpResponse::NoContent().finish()); };
        if let Some(old) = existing(&d, &r) {
            if old.get_i32("quantity").ok() != Some(r.quantity) {
                return Err(error::ErrorConflict("Reservation quantity mismatch"));
            }
            if old.get_str("state").ok() == Some("released") {
                return Ok(HttpResponse::NoContent().finish());
            }
            continue;
        }
        let mut filter = product_filter(*path);
        filter.insert(key.as_str(), doc! {"$exists": false});
        let result = s.products.update_one(filter, doc! {
            "$set": field(&key, record(&r, "released"))
        }).await.map_err(db_error)?;
        if result.matched_count == 1 { return Ok(HttpResponse::NoContent().finish()); }
    }
    Err(error::ErrorServiceUnavailable("Release pending; retry"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_field_path() {
        assert!(valid_uuid("12345678-1234-1234-1234-123456789abc"));
        assert!(!valid_uuid("12345678-1234-1234-1234-123456789ab."));
        assert!(!valid_uuid("a.b"));
    }
}
