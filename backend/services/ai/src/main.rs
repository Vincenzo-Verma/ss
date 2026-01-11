//! AI Service
//!
//! Integrates with Oracle HeatWave GenAI for:
//! - Natural language SQL queries
//! - AI chatbot
//! - Predictive analytics
//! - Student performance predictions

use axum::{
    routing::{get, post},
    Router, Extension, Json,
};
use std::sync::Arc;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use shared::{
    auth::{JwtManager, AuthUser},
    config::Config,
    db::DualPool,
    error::{AppError, ApiResponse},
};

use serde::{Deserialize, Serialize};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let config = Config::from_env()?;

    tracing::info!("Starting AI Service on {}:{}", config.server.host, config.server.port);

    let db = Arc::new(DualPool::new(
        &config.database.primary_url,
        &config.database.replica_url,
        config.database.max_connections,
    ).await?);

    let jwt = Arc::new(JwtManager::new(&config.jwt.secret, config.jwt.expiry_hours));

    let app = Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/ai/chat", post(chat))
        .route("/ai/query", post(natural_language_query))
        .route("/ai/predict/performance", post(predict_performance))
        .route("/ai/insights", get(get_insights))
        .layer(Extension(db))
        .layer(Extension(jwt))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind(format!(
        "{}:{}",
        config.server.host, config.server.port
    ))
    .await?;

    tracing::info!("AI Service listening on {}", listener.local_addr()?);

    axum::serve(listener, app).await?;

    Ok(())
}

#[derive(Debug, Deserialize)]
pub struct ChatRequest {
    pub message: String,
    pub context: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ChatResponse {
    pub response: String,
    pub suggestions: Vec<String>,
}

async fn chat(
    user: AuthUser,
    Json(req): Json<ChatRequest>,
) -> Result<Json<ChatResponse>, AppError> {
    // TODO: Integrate with HeatWave GenAI
    Ok(Json(ChatResponse {
        response: format!("AI response to: {}", req.message),
        suggestions: vec!["Try asking about attendance", "View fee status".to_string()],
    }))
}

#[derive(Debug, Deserialize)]
pub struct NLQueryRequest {
    pub question: String,
}

#[derive(Debug, Serialize)]
pub struct NLQueryResponse {
    pub sql: String,
    pub result: serde_json::Value,
    pub explanation: String,
}

async fn natural_language_query(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Json(req): Json<NLQueryRequest>,
) -> Result<Json<NLQueryResponse>, AppError> {
    // TODO: Use HeatWave to convert NL to SQL
    Ok(Json(NLQueryResponse {
        sql: "SELECT * FROM students WHERE ...".to_string(),
        result: serde_json::json!([]),
        explanation: "Query results for your question".to_string(),
    }))
}

#[derive(Debug, Deserialize)]
pub struct PredictRequest {
    pub student_id: uuid::Uuid,
}

#[derive(Debug, Serialize)]
pub struct PredictionResult {
    pub student_id: uuid::Uuid,
    pub predicted_grade: String,
    pub confidence: f64,
    pub factors: Vec<String>,
    pub recommendations: Vec<String>,
}

async fn predict_performance(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Json(req): Json<PredictRequest>,
) -> Result<Json<PredictionResult>, AppError> {
    // TODO: Use HeatWave ML for predictions
    Ok(Json(PredictionResult {
        student_id: req.student_id,
        predicted_grade: "A".to_string(),
        confidence: 0.85,
        factors: vec!["Attendance: 95%".to_string(), "Assignment completion: 90%".to_string()],
        recommendations: vec!["Continue consistent attendance".to_string()],
    }))
}

#[derive(Debug, Serialize)]
pub struct Insight {
    pub category: String,
    pub title: String,
    pub description: String,
    pub action: Option<String>,
}

async fn get_insights(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
) -> Result<Json<Vec<Insight>>, AppError> {
    // TODO: Generate insights using HeatWave analytics
    Ok(Json(vec![
        Insight {
            category: "attendance".to_string(),
            title: "Attendance trend".to_string(),
            description: "Overall attendance improved by 5% this month".to_string(),
            action: None,
        },
    ]))
}
