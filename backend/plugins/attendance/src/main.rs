//! Attendance Plugin Service
//!
//! Handles attendance tracking for students and employees.
//! Uses Oracle NoSQL for high-volume attendance data with TTL.

use axum::{
    routing::{get, post},
    Router, Extension, Json,
};
use std::sync::Arc;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use shared::{
    auth::{JwtManager, AuthUser},
    cache::RedisCache,
    config::Config,
    error::{AppError, ApiResponse},
};

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::NaiveDate;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let config = Config::from_env()?;

    tracing::info!("Starting Attendance Plugin on {}:{}", config.server.host, config.server.port);

    let cache = Arc::new(RedisCache::new(&config.redis.url).await?);
    let jwt = Arc::new(JwtManager::new(&config.jwt.secret, config.jwt.expiry_hours));

    let app = Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/attendance/mark", post(mark_attendance))
        .route("/attendance/bulk", post(mark_bulk_attendance))
        .route("/attendance/class/:class_id/date/:date", get(get_class_attendance))
        .route("/attendance/student/:student_id", get(get_student_attendance))
        .route("/attendance/report", get(attendance_report))
        .layer(Extension(cache))
        .layer(Extension(jwt))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind(format!(
        "{}:{}",
        config.server.host, config.server.port
    ))
    .await?;

    tracing::info!("Attendance Plugin listening on {}", listener.local_addr()?);

    axum::serve(listener, app).await?;

    Ok(())
}

#[derive(Debug, Deserialize)]
pub struct MarkAttendanceRequest {
    pub entity_type: String,  // "student" or "employee"
    pub entity_id: Uuid,
    pub class_id: Option<Uuid>,
    pub date: NaiveDate,
    pub status: String,  // "present", "absent", "late", "leave"
}

#[derive(Debug, Serialize)]
pub struct AttendanceRecord {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub entity_type: String,
    pub entity_id: Uuid,
    pub class_id: Option<Uuid>,
    pub date: NaiveDate,
    pub status: String,
    pub marked_by: Uuid,
    pub marked_at: chrono::DateTime<chrono::Utc>,
}

async fn mark_attendance(
    Extension(cache): Extension<Arc<RedisCache>>,
    user: AuthUser,
    Json(req): Json<MarkAttendanceRequest>,
) -> Result<Json<ApiResponse<AttendanceRecord>>, AppError> {
    // Store in Redis for immediate access, will be synced to NoSQL
    let record = AttendanceRecord {
        id: Uuid::new_v4(),
        tenant_id: user.tenant_id,
        entity_type: req.entity_type,
        entity_id: req.entity_id,
        class_id: req.class_id,
        date: req.date,
        status: req.status,
        marked_by: user.id,
        marked_at: chrono::Utc::now(),
    };

    // Queue for write-through sync
    cache.queue_write("attendance", &record).await?;

    // Store in hash for immediate reads
    let hash_key = format!(
        "tenant:{}:attendance:{}:{}",
        user.tenant_id, req.date, record.entity_id
    );
    cache.set(&hash_key, &record, 86400).await?;  // 24 hour cache

    Ok(Json(ApiResponse::success(record)))
}

#[derive(Debug, Deserialize)]
pub struct BulkAttendanceRequest {
    pub class_id: Uuid,
    pub date: NaiveDate,
    pub records: Vec<BulkAttendanceItem>,
}

#[derive(Debug, Deserialize)]
pub struct BulkAttendanceItem {
    pub student_id: Uuid,
    pub status: String,
}

async fn mark_bulk_attendance(
    Extension(cache): Extension<Arc<RedisCache>>,
    user: AuthUser,
    Json(req): Json<BulkAttendanceRequest>,
) -> Result<Json<ApiResponse<i32>>, AppError> {
    let mut count = 0;
    
    for item in req.records {
        let record = AttendanceRecord {
            id: Uuid::new_v4(),
            tenant_id: user.tenant_id,
            entity_type: "student".to_string(),
            entity_id: item.student_id,
            class_id: Some(req.class_id),
            date: req.date,
            status: item.status,
            marked_by: user.id,
            marked_at: chrono::Utc::now(),
        };
        
        cache.queue_write("attendance", &record).await?;
        count += 1;
    }

    Ok(Json(ApiResponse::success(count)))
}

async fn get_class_attendance(
    user: AuthUser,
    axum::extract::Path((class_id, date)): axum::extract::Path<(Uuid, NaiveDate)>,
) -> Result<Json<Vec<AttendanceRecord>>, AppError> {
    // TODO: Fetch from Redis cache or NoSQL
    Ok(Json(vec![]))
}

async fn get_student_attendance(
    user: AuthUser,
    axum::extract::Path(student_id): axum::extract::Path<Uuid>,
) -> Result<Json<Vec<AttendanceRecord>>, AppError> {
    // TODO: Fetch from NoSQL
    Ok(Json(vec![]))
}

#[derive(Debug, Serialize)]
pub struct AttendanceReport {
    pub total_days: i32,
    pub present: i32,
    pub absent: i32,
    pub late: i32,
    pub leave: i32,
    pub percentage: f64,
}

async fn attendance_report(
    user: AuthUser,
) -> Result<Json<AttendanceReport>, AppError> {
    Ok(Json(AttendanceReport {
        total_days: 0,
        present: 0,
        absent: 0,
        late: 0,
        leave: 0,
        percentage: 0.0,
    }))
}
