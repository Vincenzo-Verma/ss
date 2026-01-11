//! Designation handlers - stub

use axum::{Extension, Json, extract::Query};
use std::sync::Arc;

use shared::{
    auth::AuthUser,
    db::DualPool,
    error::{AppError, ApiResponse, PaginatedResponse, Pagination},
    models::PaginationParams,
};

use crate::models::Designation;

pub async fn list(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Query(pagination): Query<PaginationParams>,
) -> Result<Json<PaginatedResponse<Designation>>, AppError> {
    Ok(Json(PaginatedResponse {
        data: vec![],
        pagination: Pagination::new(1, 20, 0),
    }))
}

pub async fn create(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Json(req): Json<serde_json::Value>,
) -> Result<Json<ApiResponse<Designation>>, AppError> {
    Err(AppError::Internal("Not implemented".to_string()))
}
