//! JWT Authentication utilities
//! 
//! Provides token generation and validation.

use chrono::{Duration, Utc};
#[cfg(feature = "backend")]
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::AppError;

/// JWT Claims structure
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    /// Subject (user ID)
    pub sub: Uuid,
    /// Tenant ID
    pub tenant_id: Uuid,
    /// User email
    pub email: String,
    /// User roles
    pub roles: Vec<String>,
    /// Issued at timestamp
    pub iat: i64,
    /// Expiration timestamp
    pub exp: i64,
}

/// JWT token manager
#[cfg(feature = "backend")]
#[derive(Clone)]
pub struct JwtManager {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    expiry_hours: i64,
}

#[cfg(feature = "backend")]
impl JwtManager {
    pub fn new(secret: &str, expiry_hours: i64) -> Self {
        Self {
            encoding_key: EncodingKey::from_secret(secret.as_bytes()),
            decoding_key: DecodingKey::from_secret(secret.as_bytes()),
            expiry_hours,
        }
    }

    /// Generate a new JWT token
    pub fn generate_token(
        &self,
        user_id: Uuid,
        tenant_id: Uuid,
        email: &str,
        roles: Vec<String>,
    ) -> Result<String, AppError> {
        let now = Utc::now();
        let exp = now + Duration::hours(self.expiry_hours);

        let claims = Claims {
            sub: user_id,
            tenant_id,
            email: email.to_string(),
            roles,
            iat: now.timestamp(),
            exp: exp.timestamp(),
        };

        encode(&Header::default(), &claims, &self.encoding_key)
            .map_err(|e| AppError::Internal(format!("Failed to generate token: {}", e)))
    }

    /// Validate and decode a JWT token
    pub fn validate_token(&self, token: &str) -> Result<Claims, AppError> {
        let validation = Validation::default();

        decode::<Claims>(token, &self.decoding_key, &validation)
            .map(|data| data.claims)
            .map_err(|e| AppError::Authentication(format!("Invalid token: {}", e)))
    }
}

/// Password hashing utilities
#[cfg(feature = "backend")]
pub mod password {
    use argon2::{
        password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
        Argon2,
    };

    use crate::error::AppError;

    /// Hash a password using Argon2
    pub fn hash(password: &str) -> Result<String, AppError> {
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();

        argon2
            .hash_password(password.as_bytes(), &salt)
            .map(|hash| hash.to_string())
            .map_err(|e| AppError::Internal(format!("Failed to hash password: {}", e)))
    }

    /// Verify a password against a hash
    pub fn verify(password: &str, hash: &str) -> Result<bool, AppError> {
        let parsed_hash = PasswordHash::new(hash)
            .map_err(|e| AppError::Internal(format!("Invalid hash format: {}", e)))?;

        Ok(Argon2::default()
            .verify_password(password.as_bytes(), &parsed_hash)
            .is_ok())
    }
}

/// Authenticated user context extracted from JWT
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub email: String,
    pub roles: Vec<String>,
}

impl From<Claims> for AuthUser {
    fn from(claims: Claims) -> Self {
        Self {
            id: claims.sub,
            tenant_id: claims.tenant_id,
            email: claims.email,
            roles: claims.roles,
        }
    }
}

/// Permission checking
impl AuthUser {
    pub fn is_admin(&self) -> bool {
        self.roles.iter().any(|r| r == "admin" || r == "super_admin")
    }

    pub fn is_super_admin(&self) -> bool {
        self.roles.iter().any(|r| r == "super_admin")
    }

    pub fn has_role(&self, role: &str) -> bool {
        self.roles.iter().any(|r| r == role)
    }

    pub fn can_access_tenant(&self, tenant_id: &Uuid) -> bool {
        self.is_super_admin() || &self.tenant_id == tenant_id
    }
}

use validator::Validate;

/// Signup request
#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct SignupRequest {
    /// Tenant/Organization name
    #[validate(length(min = 2, max = 100))]
    pub tenant_name: String,
    
    /// Subdomain for the tenant
    #[validate(length(min = 3, max = 50), regex = "SUBDOMAIN_REGEX")]
    pub subdomain: String,
    
    /// Entity type: "school", "office", or "library"
    #[validate(custom = "validate_entity_type")]
    pub entity_type: String,
    
    /// Admin user email
    #[validate(email)]
    pub email: String,
    
    /// Admin user password
    #[validate(length(min = 8, max = 128))]
    pub password: String,
    
    /// Admin first name
    #[validate(length(min = 1, max = 50))]
    pub first_name: String,
    
    /// Admin last name
    #[validate(length(min = 1, max = 50))]
    pub last_name: String,
}

lazy_static::lazy_static! {
    static ref SUBDOMAIN_REGEX: regex::Regex = regex::Regex::new(r"^[a-z0-9]+(-[a-z0-9]+)*$").unwrap();
}

fn validate_entity_type(entity_type: &str) -> Result<(), validator::ValidationError> {
    match entity_type {
        "school" | "office" | "library" => Ok(()),
        _ => Err(validator::ValidationError::new("Invalid entity type")),
    }
}

/// Signup response
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SignupResponse {
    pub tenant_id: Uuid,
    pub user_id: Uuid,
    pub token: String,
    pub message: String,
}

/// Login request
#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct LoginRequest {
    #[validate(email)]
    pub email: String,
    pub password: String,
    /// Optional subdomain for tenant lookup
    pub subdomain: Option<String>,
}

/// Login response
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LoginResponse {
    pub token: String,
    pub user: UserInfo,
    pub tenant: TenantInfo,
}

/// User info in response
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UserInfo {
    pub id: Uuid,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub roles: Vec<String>,
}

/// Tenant info in response
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TenantInfo {
    pub id: Uuid,
    pub name: String,
    pub subdomain: String,
    pub entity_type: String,
}

/// Token refresh request
#[derive(Debug, Serialize, Deserialize)]
pub struct RefreshTokenRequest {
    pub token: String,
}

/// Token refresh response
#[derive(Debug, Serialize, Deserialize)]
pub struct RefreshTokenResponse {
    pub token: String,
    pub expires_at: i64,
}
