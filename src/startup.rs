// ChatGPT was used to add new routes for categories and new product routes
use actix_cors::Cors;
use actix_web::dev::Server;
use actix_web::middleware::Logger;
use actix_web::{middleware, web, App, HttpServer};

use std::sync::Mutex;
use mongodb::{Client, Collection, Database, bson::{doc, Document, to_document, from_document}};
use std::io::{Error, ErrorKind};

use crate::configuration::Settings;
use crate::routes::*;
use crate::model::{Product, Category};
use crate::data::{fetch_products, fetch_categories};

pub async fn run(mut settings: Settings) -> Result<Server, std::io::Error> {

    // Load initial product and category data
    let seeds = fetch_products(&settings);
    let categories = fetch_categories(&settings);
    let uri = std::env::var("MONGO_URI")
        .map_err(|_| Error::new(ErrorKind::InvalidInput, "MONGO_URI is not configured"))?;
    let db_name = std::env::var("MONGO_DATABASE").unwrap_or_else(|_| "bestbuy".into());
    let collection_name = std::env::var("MONGO_PRODUCTS_COLLECTION")
        .unwrap_or_else(|_| "products".into());
    let client = Client::with_uri_str(uri).await
        .map_err(|_| Error::other("MongoDB configuration failed"))?;
    let db = client.database(&db_name);
        db.run_command(doc! {"ping": 1}).await
        .map_err(|err| {
            eprintln!("MongoDB ping failed: {}", err);
            Error::other("MongoDB ping failed")
        })?;
    let products = db.collection::<Document>(&collection_name);

    // Fail rather than silently create duplicate IDs or replace an old schema.
    for seed in seeds {
        if let Some(existing) = products.find_one(doc! {"id": seed.id}).await
            .map_err(|_| Error::other("Catalogue lookup failed"))? {
            if existing.get_i32("_id").ok() != Some(seed.id)
                || from_document::<Product>(existing).is_err() {
                return Err(Error::other("Existing catalogue schema incompatible: check integer _id, id and snake_case fields"));
            }
        }
        let record = to_document(&seed).map_err(|_| Error::other("Invalid product seed"))?;
        products.update_one(doc! {"_id": seed.id, "id": seed.id},
            doc! {"$setOnInsert": record}).upsert(true).await
            .map_err(|_| Error::other("Catalogue seed failed"))?;
    }

    // Configure the TCP listener
    let listener = settings.get_tcp_listener()?;
    let port = listener.local_addr()?.port();

    println!("Listening on http://0.0.0.0:{}", port);

    // Initialize shared application state
    let product_state = web::Data::new(AppState {
        db,
        products,
        categories: Mutex::new(categories),
        settings,
    });

    let server = HttpServer::new(move || {

        let cors = Cors::permissive();

        App::new()
            .wrap(cors)
            .wrap(Logger::default())
            .wrap(Logger::new("%a %{User-Agent}i"))
            .wrap(
                middleware::DefaultHeaders::new()
                    .add(("X-Version", "0.2"))
            )
            .app_data(product_state.clone())

            // Health routes
            .route("/health", web::get().to(health))
            .route("/health", web::head().to(health))
            .route("/ready", web::get().to(ready))

            // Product routes
            .route("/products", web::get().to(get_products))
            .route("/products", web::post().to(add_product))
            .route("/products", web::put().to(update_product))
            .route(
                "/products/{product_id}",
                web::get().to(get_product),
            )
            .route(
                "/products/{product_id}",
                web::delete().to(delete_product),
            )

            // Inventory routes
            .route(
                "/products/{product_id}/inventory",
                web::patch().to(update_inventory),
            )

            // Internal routes: do not expose through the storefront/admin nginx proxies.
            .route("/internal/inventory/{product_id}/reserve", web::post().to(reserve_inventory))
            .route("/internal/inventory/{product_id}/release", web::post().to(release_inventory))

            // Category routes
            .route("/categories", web::get().to(get_categories))
            .route(
                "/categories/{category_id}",
                web::get().to(get_category),
            )

            // Existing AI routes
            .route("/ai/health", web::get().to(ai_health))
            .route("/ai/health", web::head().to(ai_health))
            .route(
                "/ai/generate/description",
                web::post().to(ai_generate_description),
            )
            .route(
                "/ai/generate/image",
                web::post().to(ai_generate_image),
            )

            // Legacy routes for existing frontend compatibility
            .route("/", web::get().to(get_products))
            .route("/", web::post().to(add_product))
            .route("/", web::put().to(update_product))
            .route("/{product_id}", web::get().to(get_product))
            .route("/{product_id}", web::delete().to(delete_product))
    })
    .listen(listener)?
    .run();

    Ok(server)
}

// Shared application state
pub struct AppState {
    pub db: Database,
    pub products: Collection<Document>,
    pub categories: Mutex<Vec<Category>>,
    pub settings: Settings,
}