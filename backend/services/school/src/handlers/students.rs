//! Student handlers

use axum::{Extension, Json, extract::Path, extract::Query};
use std::sync::Arc;
use uuid::Uuid;

use shared::{
    auth::AuthUser,
    db::{DualPool, set_tenant_context},
    error::{AppError, ApiResponse, PaginatedResponse, Pagination},
    models::PaginationParams,
};

use crate::models::{Student, CreateStudentRequest};

/// GET /students - List all students
pub async fn list(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Query(pagination): Query<PaginationParams>,
) -> Result<Json<PaginatedResponse<Student>>, AppError> {
    let pool = db.read();
    set_tenant_context(pool, &user.tenant_id).await?;

    let students: Vec<Student> = sqlx::query_as(
        r#"
        SELECT * FROM students 
        WHERE tenant_id = $1
        ORDER BY created_at DESC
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
        "SELECT COUNT(*) FROM students WHERE tenant_id = $1"
    )
    .bind(user.tenant_id)
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::Database(e.to_string()))?;

    Ok(Json(PaginatedResponse {
        data: students,
        pagination: Pagination::new(pagination.page, pagination.per_page, total.0 as u64),
    }))
}

/// POST /students - Create new student
pub async fn create(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Json(req): Json<CreateStudentRequest>,
) -> Result<Json<ApiResponse<Student>>, AppError> {
    let pool = db.write();
    set_tenant_context(pool, &user.tenant_id).await?;

    let id = Uuid::new_v4();
    
    let student: Student = sqlx::query_as(
        r#"
        INSERT INTO students (id, tenant_id, admission_number, first_name, last_name, 
                              date_of_birth, gender, class_id, section_id, 
                              parent_phone, parent_email, address, status)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, 'active')
        RETURNING *
        "#
    )
    .bind(id)
    .bind(user.tenant_id)
    .bind(&req.admission_number)
    .bind(&req.first_name)
    .bind(&req.last_name)
    .bind(&req.date_of_birth)
    .bind(&req.gender)
    .bind(&req.class_id)
    .bind(&req.section_id)
    .bind(&req.parent_phone)
    .bind(&req.parent_email)
    .bind(&req.address)
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::Database(e.to_string()))?;

    Ok(Json(ApiResponse::success(student)))
}

/// GET /students/:id - Get student by ID
pub async fn get(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<Student>>, AppError> {
    let pool = db.read();
    set_tenant_context(pool, &user.tenant_id).await?;

    let student: Student = sqlx::query_as(
        "SELECT * FROM students WHERE id = $1 AND tenant_id = $2"
    )
    .bind(id)
    .bind(user.tenant_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::Database(e.to_string()))?
    .ok_or_else(|| AppError::not_found("Student"))?;

    Ok(Json(ApiResponse::success(student)))
}

/// PUT /students/:id - Update student
pub async fn update(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<CreateStudentRequest>,
) -> Result<Json<ApiResponse<Student>>, AppError> {
    let pool = db.write();
    set_tenant_context(pool, &user.tenant_id).await?;

    let student: Student = sqlx::query_as(
        r#"
        UPDATE students SET
            admission_number = $3, first_name = $4, last_name = $5,
            date_of_birth = $6, gender = $7, class_id = $8, section_id = $9,
            parent_phone = $10, parent_email = $11, address = $12,
            updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING *
        "#
    )
    .bind(id)
    .bind(user.tenant_id)
    .bind(&req.admission_number)
    .bind(&req.first_name)
    .bind(&req.last_name)
    .bind(&req.date_of_birth)
    .bind(&req.gender)
    .bind(&req.class_id)
    .bind(&req.section_id)
    .bind(&req.parent_phone)
    .bind(&req.parent_email)
    .bind(&req.address)
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::Database(e.to_string()))?
    .ok_or_else(|| AppError::not_found("Student"))?;

    Ok(Json(ApiResponse::success(student)))
}

/// DELETE /students/:id - Delete student
pub async fn delete(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    let pool = db.write();
    set_tenant_context(pool, &user.tenant_id).await?;

    let result = sqlx::query(
        "DELETE FROM students WHERE id = $1 AND tenant_id = $2"
    )
    .bind(id)
    .bind(user.tenant_id)
    .execute(pool)
    .await
    .map_err(|e| AppError::Database(e.to_string()))?;

    if result.rows_affected() == 0 {
        return Err(AppError::not_found("Student"));
    }

    Ok(Json(ApiResponse::message("Student deleted")))
}
