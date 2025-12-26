mod config;
mod db;
mod errors;
mod handlers;
mod middleware;

use axum::{
    middleware as axum_middleware,
    routing::{delete, get, patch, post},
    Router,
};
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use config::Config;
use db::DbPool;

// État partagé de l'application
#[derive(Clone)]
pub struct AppState {
    pub pool: DbPool,
    pub config: Arc<Config>,
}

#[tokio::main]
async fn main() {
    // Initialiser le logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "curebidy_backend=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Charger la configuration
    dotenvy::dotenv().ok();
    let config = Config::from_env().expect("Failed to load configuration");
    let config = Arc::new(config);

    // Établir la connexion à la base de données
    let pool = db::establish_connection_pool();

    // Créer l'état de l'application
    let state = AppState {
        pool,
        config: config.clone(),
    };

    // Configurer CORS
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Routes publiques (sans authentification)
    let public_routes = Router::new()
        // Auth
        .route("/auth/register", post(handlers::register))
        .route("/auth/login", post(handlers::login))
        // Products
        .route("/products", get(handlers::list_products))
        .route("/products/featured", get(handlers::get_featured_products))
        .route("/products/:id", get(handlers::get_product))
        .route("/products/slug/:slug", get(handlers::get_product_by_slug))
        // Categories
        .route("/categories", get(handlers::list_categories))
        .route("/categories/:id", get(handlers::get_category))
        .route("/categories/slug/:slug", get(handlers::get_category_by_slug))
        .route("/categories/:id/products", get(handlers::get_category_products))
        // Cures
        .route("/cures", get(handlers::list_cures))
        .route("/cures/objectives", get(handlers::list_objectives))
        .route("/cures/:id", get(handlers::get_cure))
        .route("/cures/slug/:slug", get(handlers::get_cure_by_slug));

    // Routes protégées (avec authentification)
    let protected_routes = Router::new()
        // Auth
        .route("/auth/logout", post(handlers::logout))
        .route("/auth/profile", get(handlers::get_profile))
        .route("/auth/profile", patch(handlers::update_profile))
        .route("/auth/me", get(handlers::get_current_user))
        // Cart
        .route("/cart", get(handlers::get_cart))
        .route("/cart", delete(handlers::clear_cart))
        .route("/cart/items", post(handlers::add_to_cart))
        .route("/cart/items/:id", patch(handlers::update_cart_item))
        .route("/cart/items/:id", delete(handlers::remove_from_cart))
        // Orders
        .route("/orders", get(handlers::list_orders))
        .route("/orders", post(handlers::create_order))
        .route("/orders/:id", get(handlers::get_order))
        .route("/orders/:id/cancel", patch(handlers::cancel_order))
        .layer(axum_middleware::from_fn_with_state(
            state.clone(),
            middleware::auth_middleware,
        ));

    // Assembler toutes les routes
    let app = Router::new()
        .nest("/api", public_routes)
        .nest("/api", protected_routes)
        .route("/health", get(health_check))
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state);

    // Démarrer le serveur
    let addr: SocketAddr = format!("{}:{}", config.server_host, config.server_port)
        .parse()
        .expect("Invalid address");

    tracing::info!("🚀 Curebidy API démarrée sur http://{}", addr);
    tracing::info!("📚 Documentation disponible sur http://{}/api", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn health_check() -> &'static str {
    "OK"
}
