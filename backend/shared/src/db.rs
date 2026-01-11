//! Database connection pools with Read/Write split
//! 
//! Provides dual ATP pool for primary (writes) and replica (reads).

use sqlx::{Pool, Postgres, postgres::PgPoolOptions};
use uuid::Uuid;

use crate::error::AppError;

/// Dual connection pool for read/write splitting
#[derive(Clone)]
pub struct DualPool {
    /// Primary pool for writes (INSERT, UPDATE, DELETE)
    primary: Pool<Postgres>,
    /// Replica pool for reads (SELECT)
    replica: Pool<Postgres>,
}

impl DualPool {
    /// Create new dual pool from connection strings
    pub async fn new(primary_url: &str, replica_url: &str, max_connections: u32) -> Result<Self, AppError> {
        let primary: Pool<Postgres> = PgPoolOptions::new()
            .max_connections(max_connections)
            .connect(primary_url)
            .await
            .map_err(|e: sqlx::Error| AppError::Database(e.to_string()))?;

        let replica: Pool<Postgres> = PgPoolOptions::new()
            .max_connections(max_connections)
            .connect(replica_url)
            .await
            .map_err(|e: sqlx::Error| AppError::Database(e.to_string()))?;

        Ok(Self { primary, replica })
    }

    /// Get primary pool for write operations
    pub fn write(&self) -> &Pool<Postgres> {
        &self.primary
    }

    /// Get replica pool for read operations
    pub fn read(&self) -> &Pool<Postgres> {
        &self.replica
    }
}

/// Set tenant context for VPD (Virtual Private Database)
/// This must be called before any query to enforce row-level security
pub async fn set_tenant_context(pool: &Pool<Postgres>, tenant_id: &Uuid) -> Result<(), AppError> {
    sqlx::query("SELECT set_config('app.current_tenant', $1, false)")
        .bind(tenant_id.to_string())
        .execute(pool)
        .await
        .map_err(|e: sqlx::Error| AppError::Database(e.to_string()))?;
    Ok(())
}

/// Transaction helper for write operations
pub struct WriteTransaction<'a> {
    tx: sqlx::Transaction<'a, Postgres>,
    #[allow(dead_code)]
    tenant_id: Uuid,
}

impl<'a> WriteTransaction<'a> {
    pub async fn begin(pool: &'a DualPool, tenant_id: Uuid) -> Result<Self, AppError> {
        let mut tx: sqlx::Transaction<'_, sqlx::Postgres> = pool.write().begin().await
            .map_err(|e: sqlx::Error| AppError::Database(e.to_string()))?;
        
        // Set tenant context in transaction
        sqlx::query("SELECT set_config('app.current_tenant', $1, true)")
            .bind(tenant_id.to_string())
            .execute(&mut *tx)
            .await
            .map_err(|e: sqlx::Error| AppError::Database(e.to_string()))?;
        
        Ok(Self { tx, tenant_id })
    }

    pub async fn commit(self) -> Result<(), AppError> {
        self.tx.commit().await
            .map_err(|e: sqlx::Error| AppError::Database(e.to_string()))
    }

    pub async fn rollback(self) -> Result<(), AppError> {
        self.tx.rollback().await
            .map_err(|e: sqlx::Error| AppError::Database(e.to_string()))
    }

    pub fn inner(&mut self) -> &mut sqlx::Transaction<'a, Postgres> {
        &mut self.tx
    }
}
