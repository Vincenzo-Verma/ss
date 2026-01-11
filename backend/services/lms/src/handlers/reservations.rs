//! Reservation handlers - stub

use axum::{Extension, Json, extract::Path};
use std::sync::Arc;
use uuid::Uuid;

use shared::{
    auth::AuthUser,
    db::DualPool,
    error::{AppError, ApiResponse},
};

use crate::models::{BookReservation, CreateReservationRequest};

pub async fn list(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
) -> Result<Json<Vec<BookReservation>>, AppError> {
    Ok(Json(vec![]))
}

pub async fn create(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Json(req): Json<CreateReservationRequest>,
) -> Result<Json<ApiResponse<BookReservation>>, AppError> {
    Err(AppError::Internal("Not implemented".to_string()))
}

pub async fn cancel(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    Err(AppError::Internal("Not implemented".to_string()))
}
