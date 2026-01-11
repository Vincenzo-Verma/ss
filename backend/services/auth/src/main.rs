//! Auth Service - Handles authentication and authorization
//!
//! Endpoints:
//! - POST /auth/signup - Create new tenant and admin user
//! - POST /auth/login - Login and get JWT token
//! - POST /auth/refresh - Refresh JWT token
//! - GET /auth/me - Get current user info
//! - POST /auth/logout - Invalidate session

use axum::{
    routing::{get, post},
    Router, Extension, Json,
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
    // Load environment variables
    dotenvy::dotenv().ok();

    // Initialize tracing
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    // Load configuration
    let config = Config::from_env()?;

    tracing::info!("Starting Auth Service on {}:{}", config.server.host, config.server.port);

    // Initialize database pools
    let db = Arc::new(DualPool::new(
        &config.database.primary_url,
        &config.database.replica_url,
        config.database.max_connections,
    ).await?);

    // Initialize Redis cache
    let cache = Arc::new(RedisCache::new(&config.redis.url).await?);

    // Initialize JWT manager
    let jwt = Arc::new(JwtManager::new(&config.jwt.secret, config.jwt.expiry_hours));

    // Build router
    let app = Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/auth/signup", post(handlers::signup))
        .route("/auth/login", post(handlers::login))
        .route("/auth/refresh", post(handlers::refresh_token))
        .route("/auth/me", get(handlers::me))
        .route("/auth/logout", post(handlers::logout))
        .layer(Extension(db))
        .layer(Extension(cache))
        .layer(Extension(jwt))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http());

    // Start server
    let listener = tokio::net::TcpListener::bind(format!(
        "{}:{}",
        config.server.host, config.server.port
    ))
    .await?;

    tracing::info!("Auth Service listening on {}", listener.local_addr()?);

    axum::serve(listener, app).await?;

    Ok(())
}
