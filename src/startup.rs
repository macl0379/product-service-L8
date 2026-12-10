// ChatGPT was used to add new routes for categories and new product routes
use actix_cors::Cors;
use actix_web::dev::Server;
use actix_web::middleware::Logger;
use actix_web::{middleware, web, App, HttpServer};

use std::sync::Mutex;

use crate::configuration::Settings;
use crate::routes::*;
use crate::model::{Product, Category};
use crate::data::{fetch_products, fetch_categories};

pub fn run(mut settings: Settings) -> Result<Server, std::io::Error> {

    // Load initial product and category data
    let products = fetch_products(&settings);
    let categories = fetch_categories(&settings);

    // Configure the TCP listener
    let listener = settings.get_tcp_listener()?;
    let port = listener.local_addr()?.port();

    println!("Listening on http://0.0.0.0:{}", port);

    // Initialize shared application state
    let product_state = web::Data::new(AppState {
        products: Mutex::new(products.to_vec()),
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
    pub products: Mutex<Vec<Product>>,
    pub categories: Mutex<Vec<Category>>,
    pub settings: Settings,
}