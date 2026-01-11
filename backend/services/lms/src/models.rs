//! LMS service data models

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

/// Book entity
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Book {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub isbn: Option<String>,
    pub title: String,
    pub author: Option<String>,
    pub publisher: Option<String>,
    pub category: Option<String>,
    pub total_copies: i32,
    pub available_copies: i32,
    pub location: Option<String>,
    pub cover_image_url: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateBookRequest {
    pub isbn: Option<String>,
    #[validate(length(min = 1, max = 500))]
    pub title: String,
    pub author: Option<String>,
    pub publisher: Option<String>,
    pub category: Option<String>,
    #[serde(default = "default_copies")]
    pub total_copies: i32,
    pub location: Option<String>,
    pub cover_image_url: Option<String>,
}

fn default_copies() -> i32 { 1 }

/// Library Member entity
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct LibraryMember {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub user_id: Option<Uuid>,
    pub member_number: String,
    pub membership_type: Option<String>,
    pub max_books: i32,
    pub valid_until: Option<NaiveDate>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateMemberRequest {
    pub user_id: Option<Uuid>,
    #[validate(length(min = 1, max = 50))]
    pub member_number: String,
    pub membership_type: Option<String>,
    #[serde(default = "default_max_books")]
    pub max_books: i32,
    pub valid_until: Option<NaiveDate>,
}

fn default_max_books() -> i32 { 5 }

/// Book Loan entity
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct BookLoan {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub book_id: Uuid,
    pub member_id: Uuid,
    pub issued_date: NaiveDate,
    pub due_date: NaiveDate,
    pub return_date: Option<NaiveDate>,
    pub status: String,
    pub fine_amount: f64,
    pub issued_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct IssueLoanRequest {
    pub book_id: Uuid,
    pub member_id: Uuid,
    pub due_days: Option<i32>,  // Default 14
}

#[derive(Debug, Deserialize)]
pub struct ReturnBookRequest {
    pub loan_id: Uuid,
}

#[derive(Debug, Serialize)]
pub struct ReturnBookResponse {
    pub success: bool,
    pub fine_amount: f64,
    pub message: String,
}

/// Book Reservation entity
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct BookReservation {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub book_id: Uuid,
    pub member_id: Uuid,
    pub reserved_date: DateTime<Utc>,
    pub status: String,
    pub notified_at: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct CreateReservationRequest {
    pub book_id: Uuid,
    pub member_id: Uuid,
}
