//! Members handlers - stub

use axum::{Extension, Json, extract::{Path, Query}};
use std::sync::Arc;
use uuid::Uuid;

use shared::{
    auth::AuthUser,
    db::DualPool,
    error::{AppError, ApiResponse, PaginatedResponse, Pagination},
    models::PaginationParams,
};

use crate::models::LibraryMember;

pub async fn list(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Query(pagination): Query<PaginationParams>,
) -> Result<Json<PaginatedResponse<LibraryMember>>, AppError> {
    Ok(Json(PaginatedResponse {
        data: vec![],
        pagination: Pagination::new(1, 20, 0),
    }))
}

pub async fn create(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Json(req): Json<serde_json::Value>,
) -> Result<Json<ApiResponse<LibraryMember>>, AppError> {
    Err(AppError::Internal("Not implemented".to_string()))
}

pub async fn get(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<LibraryMember>>, AppError> {
    Err(AppError::not_found("Member"))
}

pub async fn update(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<serde_json::Value>,
) -> Result<Json<ApiResponse<LibraryMember>>, AppError> {
    Err(AppError::Internal("Not implemented".to_string()))
}
