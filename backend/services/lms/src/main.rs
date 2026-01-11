//! LMS (Library Management System) Service
//!
//! Manages library entities:
//! - Books
//! - Library Members
//! - Book Loans
//! - Reservations
//! - Fines

use axum::{
    routing::{get, post, put, delete},
    Router, Extension,
};
use std::sync::Arc;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use shared::{
    auth::JwtManager,
    cache::RedisCache,
    config::Config,
    db::DualPool,
};

mod handlers;
mod models;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let config = Config::from_env()?;

    tracing::info!("Starting LMS Service on {}:{}", config.server.host, config.server.port);

    let db = Arc::new(DualPool::new(
        &config.database.primary_url,
        &config.database.replica_url,
        config.database.max_connections,
    ).await?);

    let cache = Arc::new(RedisCache::new(&config.redis.url).await?);
    let jwt = Arc::new(JwtManager::new(&config.jwt.secret, config.jwt.expiry_hours));

    let app = Router::new()
        .route("/health", get(|| async { "OK" }))
        // Books
        .route("/books", get(handlers::books::list).post(handlers::books::create))
        .route("/books/:id", get(handlers::books::get).put(handlers::books::update).delete(handlers::books::delete))
        .route("/books/search", get(handlers::books::search))
        // Members
        .route("/members", get(handlers::members::list).post(handlers::members::create))
        .route("/members/:id", get(handlers::members::get).put(handlers::members::update))
        // Loans
        .route("/loans/issue", post(handlers::loans::issue))
        .route("/loans/return", post(handlers::loans::return_book))
        .route("/loans/renew", post(handlers::loans::renew))
        .route("/loans/overdue", get(handlers::loans::overdue))
        .route("/loans/member/:id", get(handlers::loans::by_member))
        // Reservations
        .route("/reservations", get(handlers::reservations::list).post(handlers::reservations::create))
        .route("/reservations/:id", delete(handlers::reservations::cancel))
        // Reports
        .route("/reports/circulation", get(handlers::reports::circulation))
        .route("/reports/popular", get(handlers::reports::popular))
        .layer(Extension(db))
        .layer(Extension(cache))
        .layer(Extension(jwt))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind(format!(
        "{}:{}",
        config.server.host, config.server.port
    ))
    .await?;

    tracing::info!("LMS Service listening on {}", listener.local_addr()?);

    axum::serve(listener, app).await?;

    Ok(())
}
