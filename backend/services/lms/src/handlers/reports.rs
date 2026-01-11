//! Report handlers - stub

use axum::{Extension, Json};
use std::sync::Arc;
use serde::Serialize;

use shared::{
    auth::AuthUser,
    db::DualPool,
    error::AppError,
};

#[derive(Serialize)]
pub struct CirculationReport {
    pub total_books: i64,
    pub total_members: i64,
    pub active_loans: i64,
    pub overdue_loans: i64,
    pub loans_today: i64,
    pub returns_today: i64,
}

pub async fn circulation(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
) -> Result<Json<CirculationReport>, AppError> {
    Ok(Json(CirculationReport {
        total_books: 0,
        total_members: 0,
        active_loans: 0,
        overdue_loans: 0,
        loans_today: 0,
        returns_today: 0,
    }))
}

#[derive(Serialize)]
pub struct PopularBook {
    pub book_id: uuid::Uuid,
    pub title: String,
    pub author: Option<String>,
    pub loan_count: i64,
}

pub async fn popular(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
) -> Result<Json<Vec<PopularBook>>, AppError> {
    Ok(Json(vec![]))
}
