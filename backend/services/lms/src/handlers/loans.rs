//! Loan handlers - stub

use axum::{Extension, Json, extract::{Path, Query}};
use std::sync::Arc;
use uuid::Uuid;

use shared::{
    auth::AuthUser,
    db::DualPool,
    error::{AppError, ApiResponse},
};

use crate::models::{BookLoan, IssueLoanRequest, ReturnBookRequest, ReturnBookResponse};

pub async fn issue(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Json(req): Json<IssueLoanRequest>,
) -> Result<Json<ApiResponse<BookLoan>>, AppError> {
    // TODO: Implement issue book logic
    Err(AppError::Internal("Not implemented".to_string()))
}

pub async fn return_book(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Json(req): Json<ReturnBookRequest>,
) -> Result<Json<ReturnBookResponse>, AppError> {
    // TODO: Implement return book logic
    Err(AppError::Internal("Not implemented".to_string()))
}

pub async fn renew(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Json(req): Json<serde_json::Value>,
) -> Result<Json<ApiResponse<BookLoan>>, AppError> {
    Err(AppError::Internal("Not implemented".to_string()))
}

pub async fn overdue(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
) -> Result<Json<Vec<BookLoan>>, AppError> {
    Ok(Json(vec![]))
}

pub async fn by_member(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Path(member_id): Path<Uuid>,
) -> Result<Json<Vec<BookLoan>>, AppError> {
    Ok(Json(vec![]))
}
