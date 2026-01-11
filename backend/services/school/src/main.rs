//! School Service
//!
//! Manages school-specific entities:
//! - Students
//! - Classes
//! - Sections
//! - Teachers
//! - Subjects
//! - Academic Years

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

    tracing::info!("Starting School Service on {}:{}", config.server.host, config.server.port);

    let db = Arc::new(DualPool::new(
        &config.database.primary_url,
        &config.database.replica_url,
        config.database.max_connections,
    ).await?);

    let cache = Arc::new(RedisCache::new(&config.redis.url).await?);
    let jwt = Arc::new(JwtManager::new(&config.jwt.secret, config.jwt.expiry_hours));

    let app = Router::new()
        .route("/health", get(|| async { "OK" }))
        // Students
        .route("/students", get(handlers::students::list).post(handlers::students::create))
        .route("/students/:id", get(handlers::students::get).put(handlers::students::update).delete(handlers::students::delete))
        // Classes
        .route("/classes", get(handlers::classes::list).post(handlers::classes::create))
        .route("/classes/:id", get(handlers::classes::get).put(handlers::classes::update).delete(handlers::classes::delete))
        // Sections
        .route("/sections", get(handlers::sections::list).post(handlers::sections::create))
        // Teachers
        .route("/teachers", get(handlers::teachers::list).post(handlers::teachers::create))
        .route("/teachers/:id", get(handlers::teachers::get).put(handlers::teachers::update))
        // Subjects
        .route("/subjects", get(handlers::subjects::list).post(handlers::subjects::create))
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

    tracing::info!("School Service listening on {}", listener.local_addr()?);

    axum::serve(listener, app).await?;

    Ok(())
}
