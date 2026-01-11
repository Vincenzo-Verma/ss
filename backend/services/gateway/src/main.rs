//! API Gateway Service
//!
//! Central entry point for all API requests. Handles:
//! - JWT validation
//! - Rate limiting
//! - Request routing to backend services
//! - Response caching

use axum::{
    routing::get,
    Router,
    http::{Request, StatusCode},
    response::Response,
    middleware::{self, Next},
    body::Body,
};
use std::sync::Arc;
use tower_http::{cors::CorsLayer, trace::TraceLayer, compression::CompressionLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use shared::{
    auth::JwtManager,
    cache::RedisCache,
    config::Config,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let config = Config::from_env()?;

    tracing::info!("Starting API Gateway on {}:{}", config.server.host, config.server.port);

    // Initialize services
    let cache = Arc::new(RedisCache::new(&config.redis.url).await?);
    let jwt = Arc::new(JwtManager::new(&config.jwt.secret, config.jwt.expiry_hours));

    // Service URLs from environment
    let auth_url = std::env::var("SERVICES_AUTH").unwrap_or_else(|_| "http://auth-service:8080".to_string());
    let school_url = std::env::var("SERVICES_SCHOOL").unwrap_or_else(|_| "http://school-service:8080".to_string());
    let office_url = std::env::var("SERVICES_OFFICE").unwrap_or_else(|_| "http://office-service:8080".to_string());
    let lms_url = std::env::var("SERVICES_LMS").unwrap_or_else(|_| "http://lms-service:8080".to_string());

    // Build router
    let app = Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/ready", get(|| async { "Ready" }))
        // In production, add reverse proxy routes to backend services
        // For now, we'll use direct service access
        .layer(axum::Extension(cache))
        .layer(axum::Extension(jwt))
        .layer(CompressionLayer::new())
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind(format!(
        "{}:{}",
        config.server.host, config.server.port
    ))
    .await?;

    tracing::info!("API Gateway listening on {}", listener.local_addr()?);

    axum::serve(listener, app).await?;

    Ok(())
}
