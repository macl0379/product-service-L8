// Product JSON contract consumed by order-service and store-front.
use product_service::model::{Category, Product};
use serde_json::{json, Value};

#[test]
fn product_uses_snake_case_keys_and_integer_category_ids() {
    let input = json!({
        "id": 1, "sku": "LAP-001", "name": "Test Laptop",
        "brand": "Test", "price_cents": 89999,
        "description": "Demo laptop", "category_id": 1,
        "sub_category_id": 2, "is_active": true,
        "created_at": "2026-12-10T00:00:00Z",
        "stock_quantity": 5, "image": ""
    });
    let product: Product = serde_json::from_value(input).expect("deserialize product");
    let output = serde_json::to_value(product).expect("serialize product");
    assert_eq!(output["id"], 1);
    assert_eq!(output["category_id"], 1);
    assert_eq!(output["sub_category_id"], 2);
    assert_eq!(output["is_active"], true);
    assert_eq!(output["stock_quantity"], 5);
    assert_eq!(output["price_cents"].as_f64(), Some(89999.0));
    assert_eq!(output["image"], "");
    assert_eq!(output["created_at"], "2026-12-10T00:00:00Z");
    for key in ["categoryId", "subCategoryId", "isActive", "stockQuantity", "createdAt"] {
        assert!(output.get(key).is_none(), "Unexpected old JSON field: {}", key);
    }
}

#[test]
fn root_and_child_categories_preserve_relationship() {
    let root: Category = serde_json::from_value(json!({
        "id": 1, "name": "Computers", "slug": "computers",
        "is_active": true, "parent_category_id": null
    })).unwrap();
    let child: Category = serde_json::from_value(json!({
        "id": 2, "name": "Laptops", "slug": "laptops",
        "is_active": true, "parent_category_id": 1
    })).unwrap();
    let root = serde_json::to_value(root).unwrap();
    let child = serde_json::to_value(child).unwrap();
    assert_eq!(root.get("parent_category_id"), Some(&Value::Null));
    assert_eq!(child["parent_category_id"], root["id"]);
    assert_eq!(child["is_active"], true);
    assert!(child.get("parentCategoryId").is_none());
}

#[test]
fn rejects_string_category_id() {
    let bad = json!({
        "id": 2, "name": "Laptops", "slug": "laptops",
        "is_active": true, "parent_category_id": "1"
    });
    assert!(serde_json::from_value::<Category>(bad).is_err());
}
