//! Axum middleware for authentication and tenant context
//! 
//! Provides extractors and layers for request processing.

use axum::{
    async_trait,
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts},
    middleware::Next,
    response::Response,
    Extension,
};
use std::sync::Arc;

use crate::{
    auth::{AuthUser, JwtManager},
    db::{set_tenant_context, DualPool},
    error::AppError,
};

/// Extractor for authenticated user
#[async_trait]
impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        // Get JWT manager from extensions
        let jwt_manager = parts
            .extensions
            .get::<Arc<JwtManager>>()
            .ok_or_else(|| AppError::Internal("JWT manager not configured".to_string()))?;

        // Extract token from Authorization header
        let auth_header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| AppError::Authentication("Missing authorization header".to_string()))?;

        // Parse Bearer token
        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or_else(|| AppError::Authentication("Invalid authorization format".to_string()))?;

        // Validate token and extract claims
        let claims = jwt_manager.validate_token(token)?;

        Ok(AuthUser::from(claims))
    }
}

/// Middleware to set tenant context for database queries
pub async fn tenant_context_middleware(
    Extension(db): Extension<Arc<DualPool>>,
    Extension(user): Extension<AuthUser>,
    request: axum::http::Request<axum::body::Body>,
    next: Next,
) -> Result<Response, AppError> {
    // Set tenant context on primary pool
    set_tenant_context(db.write(), &user.tenant_id).await?;
    
    // Set tenant context on replica pool
    set_tenant_context(db.read(), &user.tenant_id).await?;

    Ok(next.run(request).await)
}

/// Role-based access control helper
pub fn require_role(user: &AuthUser, allowed_roles: &[&str]) -> Result<(), AppError> {
    if allowed_roles.iter().any(|role| user.has_role(role)) {
        Ok(())
    } else {
        Err(AppError::Authorization(format!(
            "Required role: one of {:?}",
            allowed_roles
        )))
    }
}

/// Check if user can perform admin actions
pub fn require_admin(user: &AuthUser) -> Result<(), AppError> {
    if user.is_admin() {
        Ok(())
    } else {
        Err(AppError::Authorization("Admin access required".to_string()))
    }
}

/// Check if user is super admin (platform level)
pub fn require_super_admin(user: &AuthUser) -> Result<(), AppError> {
    if user.is_super_admin() {
        Ok(())
    } else {
        Err(AppError::Authorization("Super admin access required".to_string()))
    }
}
