//! Book handlers

use axum::{Extension, Json, extract::{Path, Query}};
use std::sync::Arc;
use uuid::Uuid;

use shared::{
    auth::AuthUser,
    db::{DualPool, set_tenant_context},
    error::{AppError, ApiResponse, PaginatedResponse, Pagination},
    models::PaginationParams,
};

use crate::models::{Book, CreateBookRequest};

/// GET /books - List all books
pub async fn list(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Query(pagination): Query<PaginationParams>,
) -> Result<Json<PaginatedResponse<Book>>, AppError> {
    let pool = db.read();
    set_tenant_context(pool, &user.tenant_id).await?;

    let books: Vec<Book> = sqlx::query_as(
        r#"
        SELECT * FROM books 
        WHERE tenant_id = $1
        ORDER BY title ASC
        LIMIT $2 OFFSET $3
        "#
    )
    .bind(user.tenant_id)
    .bind(pagination.limit() as i64)
    .bind(pagination.offset() as i64)
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::Database(e.to_string()))?;

    let total: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM books WHERE tenant_id = $1"
    )
    .bind(user.tenant_id)
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::Database(e.to_string()))?;

    Ok(Json(PaginatedResponse {
        data: books,
        pagination: Pagination::new(pagination.page, pagination.per_page, total.0 as u64),
    }))
}

/// POST /books - Create new book
pub async fn create(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Json(req): Json<CreateBookRequest>,
) -> Result<Json<ApiResponse<Book>>, AppError> {
    let pool = db.write();
    set_tenant_context(pool, &user.tenant_id).await?;

    let id = Uuid::new_v4();
    
    let book: Book = sqlx::query_as(
        r#"
        INSERT INTO books (id, tenant_id, isbn, title, author, publisher, 
                           category, total_copies, available_copies, location, cover_image_url)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $8, $9, $10)
        RETURNING *
        "#
    )
    .bind(id)
    .bind(user.tenant_id)
    .bind(&req.isbn)
    .bind(&req.title)
    .bind(&req.author)
    .bind(&req.publisher)
    .bind(&req.category)
    .bind(req.total_copies)
    .bind(&req.location)
    .bind(&req.cover_image_url)
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::Database(e.to_string()))?;

    Ok(Json(ApiResponse::success(book)))
}

/// GET /books/:id
pub async fn get(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<Book>>, AppError> {
    let pool = db.read();
    set_tenant_context(pool, &user.tenant_id).await?;

    let book: Book = sqlx::query_as(
        "SELECT * FROM books WHERE id = $1 AND tenant_id = $2"
    )
    .bind(id)
    .bind(user.tenant_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::Database(e.to_string()))?
    .ok_or_else(|| AppError::not_found("Book"))?;

    Ok(Json(ApiResponse::success(book)))
}

/// PUT /books/:id
pub async fn update(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<CreateBookRequest>,
) -> Result<Json<ApiResponse<Book>>, AppError> {
    let pool = db.write();
    set_tenant_context(pool, &user.tenant_id).await?;

    let book: Book = sqlx::query_as(
        r#"
        UPDATE books SET
            isbn = $3, title = $4, author = $5, publisher = $6,
            category = $7, total_copies = $8, location = $9, cover_image_url = $10
        WHERE id = $1 AND tenant_id = $2
        RETURNING *
        "#
    )
    .bind(id)
    .bind(user.tenant_id)
    .bind(&req.isbn)
    .bind(&req.title)
    .bind(&req.author)
    .bind(&req.publisher)
    .bind(&req.category)
    .bind(req.total_copies)
    .bind(&req.location)
    .bind(&req.cover_image_url)
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::Database(e.to_string()))?
    .ok_or_else(|| AppError::not_found("Book"))?;

    Ok(Json(ApiResponse::success(book)))
}

/// DELETE /books/:id
pub async fn delete(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    let pool = db.write();
    set_tenant_context(pool, &user.tenant_id).await?;

    let result = sqlx::query(
        "DELETE FROM books WHERE id = $1 AND tenant_id = $2"
    )
    .bind(id)
    .bind(user.tenant_id)
    .execute(pool)
    .await
    .map_err(|e| AppError::Database(e.to_string()))?;

    if result.rows_affected() == 0 {
        return Err(AppError::not_found("Book"));
    }

    Ok(Json(ApiResponse::message("Book deleted")))
}

/// Search parameters
#[derive(Debug, serde::Deserialize)]
pub struct BookSearchParams {
    pub q: Option<String>,
    pub category: Option<String>,
    pub available: Option<bool>,
}

/// GET /books/search
pub async fn search(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Query(params): Query<BookSearchParams>,
) -> Result<Json<Vec<Book>>, AppError> {
    let pool = db.read();
    set_tenant_context(pool, &user.tenant_id).await?;

    let search_term = params.q.unwrap_or_default();
    let pattern = format!("%{}%", search_term);

    let books: Vec<Book> = sqlx::query_as(
        r#"
        SELECT * FROM books 
        WHERE tenant_id = $1 
        AND (title ILIKE $2 OR author ILIKE $2 OR isbn ILIKE $2)
        ORDER BY title ASC
        LIMIT 50
        "#
    )
    .bind(user.tenant_id)
    .bind(&pattern)
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::Database(e.to_string()))?;

    Ok(Json(books))
}
