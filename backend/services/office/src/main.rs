//! Office Service
//!
//! Manages office/corporate entities:
//! - Employees
//! - Departments
//! - Designations
//! - Branches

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

    tracing::info!("Starting Office Service on {}:{}", config.server.host, config.server.port);

    let db = Arc::new(DualPool::new(
        &config.database.primary_url,
        &config.database.replica_url,
        config.database.max_connections,
    ).await?);

    let cache = Arc::new(RedisCache::new(&config.redis.url).await?);
    let jwt = Arc::new(JwtManager::new(&config.jwt.secret, config.jwt.expiry_hours));

    let app = Router::new()
        .route("/health", get(|| async { "OK" }))
        // Employees
        .route("/employees", get(handlers::employees::list).post(handlers::employees::create))
        .route("/employees/:id", get(handlers::employees::get).put(handlers::employees::update).delete(handlers::employees::delete))
        // Departments
        .route("/departments", get(handlers::departments::list).post(handlers::departments::create))
        .route("/departments/:id", get(handlers::departments::get).put(handlers::departments::update))
        // Designations
        .route("/designations", get(handlers::designations::list).post(handlers::designations::create))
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

    tracing::info!("Office Service listening on {}", listener.local_addr()?);

    axum::serve(listener, app).await?;

    Ok(())
}
