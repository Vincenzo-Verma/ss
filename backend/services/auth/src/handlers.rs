//! Auth Service handlers

use axum::{Extension, Json};
use std::sync::Arc;
use uuid::Uuid;

use shared::{
    auth::{password, AuthUser, JwtManager},
    cache::{tenant_key, RedisCache},
    db::DualPool,
    error::{ApiResponse, AppError},
    models::{roles, status},
};

use crate::models::*;

/// POST /auth/signup - Create new tenant and admin user
pub async fn signup(
    Extension(db): Extension<Arc<DualPool>>,
    Extension(jwt): Extension<Arc<JwtManager>>,
    Json(req): Json<SignupRequest>,
) -> Result<Json<SignupResponse>, AppError> {
    let pool = db.write();

    // Check if subdomain already exists
    let existing: Option<(Uuid,)> = sqlx::query_as(
        "SELECT id FROM tenants WHERE subdomain = $1"
    )
    .bind(&req.subdomain)
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::Database(e.to_string()))?;

    if existing.is_some() {
        return Err(AppError::Conflict("Subdomain already taken".to_string()));
    }

    // Check if email already exists
    let existing_email: Option<(Uuid,)> = sqlx::query_as(
        "SELECT id FROM users WHERE email = $1"
    )
    .bind(&req.email)
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::Database(e.to_string()))?;

    if existing_email.is_some() {
        return Err(AppError::Conflict("Email already registered".to_string()));
    }

    // Start transaction
    let mut tx = pool.begin().await
        .map_err(|e| AppError::Database(e.to_string()))?;

    // Create tenant
    let tenant_id = Uuid::new_v4();
    sqlx::query(
        r#"
        INSERT INTO tenants (id, name, subdomain, entity_type, status)
        VALUES ($1, $2, $3, $4, $5)
        "#
    )
    .bind(tenant_id)
    .bind(&req.tenant_name)
    .bind(&req.subdomain)
    .bind(&req.entity_type)
    .bind(status::ACTIVE)
    .execute(&mut *tx)
    .await
    .map_err(|e| AppError::Database(e.to_string()))?;

    // Hash password
    let password_hash = password::hash(&req.password)?;

    // Create admin user
    let user_id = Uuid::new_v4();
    sqlx::query(
        r#"
        INSERT INTO users (id, tenant_id, email, password_hash, first_name, last_name, roles, status)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        "#
    )
    .bind(user_id)
    .bind(tenant_id)
    .bind(&req.email)
    .bind(&password_hash)
    .bind(&req.first_name)
    .bind(&req.last_name)
    .bind(vec![roles::ADMIN.to_string()])
    .bind(status::ACTIVE)
    .execute(&mut *tx)
    .await
    .map_err(|e| AppError::Database(e.to_string()))?;

    // Commit transaction
    tx.commit().await
        .map_err(|e| AppError::Database(e.to_string()))?;

    // Generate JWT token
    let token = jwt.generate_token(user_id, tenant_id, &req.email, vec![roles::ADMIN.to_string()])?;

    Ok(Json(SignupResponse {
        tenant_id,
        user_id,
        token,
        message: "Signup successful".to_string(),
    }))
}

/// POST /auth/login - Authenticate user and return JWT
pub async fn login(
    Extension(db): Extension<Arc<DualPool>>,
    Extension(cache): Extension<Arc<RedisCache>>,
    Extension(jwt): Extension<Arc<JwtManager>>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    let pool = db.read();

    // Find user by email
    let user: Option<UserRow> = sqlx::query_as(
        r#"
        SELECT u.id, u.tenant_id, u.email, u.password_hash, u.first_name, u.last_name, u.roles, u.status,
               t.name as tenant_name, t.subdomain, t.entity_type
        FROM users u
        JOIN tenants t ON u.tenant_id = t.id
        WHERE u.email = $1 AND u.status = 'active'
        "#
    )
    .bind(&req.email)
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::Database(e.to_string()))?;

    let user = user.ok_or_else(|| AppError::Authentication("Invalid credentials".to_string()))?;

    // Verify password
    if !password::verify(&req.password, &user.password_hash)? {
        return Err(AppError::Authentication("Invalid credentials".to_string()));
    }

    // Generate token
    let token = jwt.generate_token(user.id, user.tenant_id, &user.email, user.roles.clone())?;

    // Cache user session
    let session_key = tenant_key(&user.tenant_id, &format!("session:{}", user.id));
    cache.set(&session_key, &token, 86400).await.ok(); // 24 hours

    Ok(Json(LoginResponse {
        token,
        user: UserInfo {
            id: user.id,
            email: user.email,
            first_name: user.first_name,
            last_name: user.last_name,
            roles: user.roles,
        },
        tenant: TenantInfo {
            id: user.tenant_id,
            name: user.tenant_name,
            subdomain: user.subdomain,
            entity_type: user.entity_type,
        },
    }))
}

/// GET /auth/me - Get current authenticated user
pub async fn me(
    Extension(db): Extension<Arc<DualPool>>,
    user: AuthUser,
) -> Result<Json<LoginResponse>, AppError> {
    let pool = db.read();

    let row: UserRow = sqlx::query_as(
        r#"
        SELECT u.id, u.tenant_id, u.email, u.password_hash, u.first_name, u.last_name, u.roles, u.status,
               t.name as tenant_name, t.subdomain, t.entity_type
        FROM users u
        JOIN tenants t ON u.tenant_id = t.id
        WHERE u.id = $1
        "#
    )
    .bind(user.id)
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::Database(e.to_string()))?;

    Ok(Json(LoginResponse {
        token: String::new(), // Not included in /me response
        user: UserInfo {
            id: row.id,
            email: row.email,
            first_name: row.first_name,
            last_name: row.last_name,
            roles: row.roles,
        },
        tenant: TenantInfo {
            id: row.tenant_id,
            name: row.tenant_name,
            subdomain: row.subdomain,
            entity_type: row.entity_type,
        },
    }))
}

/// POST /auth/refresh - Refresh JWT token
pub async fn refresh_token(
    Extension(jwt): Extension<Arc<JwtManager>>,
    Json(req): Json<RefreshTokenRequest>,
) -> Result<Json<RefreshTokenResponse>, AppError> {
    // Validate current token
    let claims = jwt.validate_token(&req.token)?;

    // Generate new token
    let new_token = jwt.generate_token(claims.sub, claims.tenant_id, &claims.email, claims.roles)?;

    // Calculate expiry
    let expires_at = chrono::Utc::now().timestamp() + (24 * 3600);

    Ok(Json(RefreshTokenResponse {
        token: new_token,
        expires_at,
    }))
}

/// POST /auth/logout - Invalidate session
pub async fn logout(
    Extension(cache): Extension<Arc<RedisCache>>,
    user: AuthUser,
) -> Result<Json<ApiResponse<()>>, AppError> {
    // Remove session from cache
    let session_key = tenant_key(&user.tenant_id, &format!("session:{}", user.id));
    cache.delete(&session_key).await.ok();

    Ok(Json(ApiResponse::<()>::message("Logged out successfully")))
}

// Internal row type for query
#[derive(sqlx::FromRow)]
struct UserRow {
    id: Uuid,
    tenant_id: Uuid,
    email: String,
    password_hash: String,
    first_name: String,
    last_name: String,
    roles: Vec<String>,
    status: String,
    tenant_name: String,
    subdomain: String,
    entity_type: String,
}
