//! Class handlers - stub

use axum::{Extension, Json, extract::{Path, Query}};
use std::sync::Arc;
use uuid::Uuid;

use shared::{
    auth::AuthUser,
    db::DualPool,
    error::{AppError, ApiResponse, PaginatedResponse, Pagination},
    models::PaginationParams,
};

use crate::models::Class;

pub async fn list(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Query(pagination): Query<PaginationParams>,
) -> Result<Json<PaginatedResponse<Class>>, AppError> {
    // TODO: Implement
    Ok(Json(PaginatedResponse {
        data: vec![],
        pagination: Pagination::new(1, 20, 0),
    }))
}

pub async fn create(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Json(req): Json<serde_json::Value>,
) -> Result<Json<ApiResponse<Class>>, AppError> {
    Err(AppError::Internal("Not implemented".to_string()))
}

pub async fn get(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<Class>>, AppError> {
    Err(AppError::not_found("Class"))
}

pub async fn update(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<serde_json::Value>,
) -> Result<Json<ApiResponse<Class>>, AppError> {
    Err(AppError::Internal("Not implemented".to_string()))
}

pub async fn delete(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    Err(AppError::Internal("Not implemented".to_string()))
}
