//! Big Kid Store — Rust Axum Backend
//!
//! High-performance API server for the Big Kid Store 3D Web Ecosystem.
//! Serves product data, streams 3D assets (.glb) with Brotli compression,
//! and handles custom job submissions with multipart file uploads.

mod config;
mod db;
mod handlers;
mod models;
mod routes;

use axum::{
    http::{header, Method},
    routing::{get, post},
    Json, Router,
};
use routes::custom_jobs::AppState;
use std::net::SocketAddr;
use tower_http::{compression::CompressionLayer, cors::CorsLayer};

/// Health-check response for uptime monitoring.
#[derive(serde::Serialize)]
struct HealthResponse {
    status: String,
    version: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load .env file (ignore error if file doesn't exist — env may be set externally)
    let _ = dotenvy::dotenv();

    // Initialize structured logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    // Load configuration from environment variables
    let app_config = config::AppConfig::from_env().map_err(|e| {
        tracing::error!("Configuration error: {e}");
        e
    })?;

    tracing::info!(
        "Starting Big Kid Store backend on port {}",
        app_config.port
    );

    // Create database connection pool (includes retry logic)
    let pool = db::connection::create_pool(&app_config.database_url).await?;

    // Run pending SQL migrations before accepting requests
    db::connection::run_migrations(&pool).await.map_err(|e| {
        tracing::error!("Migration failed: {e}");
        format!("Migration failed: {e}")
    })?;

    // Ensure required directories exist
    let assets_dir = std::path::Path::new(&app_config.assets_path);
    if !assets_dir.exists() {
        tokio::fs::create_dir_all(assets_dir).await?;
        tracing::info!("Created assets directory: {}", app_config.assets_path);
    }

    let uploads_dir = std::path::Path::new(&app_config.uploads_path);
    if !uploads_dir.exists() {
        tokio::fs::create_dir_all(uploads_dir).await?;
        tracing::info!("Created uploads directory: {}", app_config.uploads_path);
    }

    // Shared application state (DB pool + config accessible to all handlers)
    let app_state = AppState {
        pool: pool.clone(),
        config: app_config.clone(),
    };

    // Build API routes with shared state
    let api_routes = Router::new()
        // Product endpoints
        .route("/products", get(routes::products::list_products))
        .route("/products/:id", get(routes::products::get_product_detail))
        // Custom job submission (multipart file upload)
        .route("/custom-jobs", post(routes::custom_jobs::submit_custom_job))
        // Asset serving (3D models + HDRI, with caching and ETag)
        .route(
            "/assets/3d/:filename",
            get(routes::assets::serve_3d_asset),
        )
        // Admin endpoints (protected by x-admin-key header)
        .route("/admin/jobs", get(routes::admin::list_jobs))
        .with_state(app_state);

    // Health-check endpoint
    let health_route = Router::new().route(
        "/health",
        get(|| async {
            Json(HealthResponse {
                status: "ok".to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
            })
        }),
    );

    // Compose the full application
    let app = Router::new()
        .nest("/api", api_routes)
        .nest("/api", health_route)
        // Brotli compression for all responses
        .layer(CompressionLayer::new().br(true).gzip(true))
        // CORS policy for the frontend
        .layer(
            CorsLayer::new()
                .allow_origin(
                    app_config
                        .cors_origin
                        .parse::<axum::http::HeaderValue>()
                        .unwrap_or_else(|_| {
                            tracing::warn!("Invalid CORS_ORIGIN, defaulting to localhost:3000");
                            "http://localhost:3000".parse().expect("valid header value")
                        }),
                )
                .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
                .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION, header::ACCEPT]),
        );

    let addr = SocketAddr::from(([0, 0, 0, 0], app_config.port));
    tracing::info!("Big Kid Store API listening on http://{addr}");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
