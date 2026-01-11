//! Redis cache with write-through pattern
//! 
//! Provides caching utilities with automatic key prefixing by tenant.

use redis::{AsyncCommands, Client, aio::ConnectionManager};
use serde::{Serialize, de::DeserializeOwned};
use uuid::Uuid;

use crate::error::AppError;

/// Redis cache client with connection pooling
#[derive(Clone)]
pub struct RedisCache {
    #[allow(dead_code)]
    client: Client,
    conn: ConnectionManager,
}

impl RedisCache {
    /// Create new Redis cache client
    pub async fn new(redis_url: &str) -> Result<Self, AppError> {
        let client = Client::open(redis_url)
            .map_err(|e| AppError::Cache(e.to_string()))?;
        
        let conn = ConnectionManager::new(client.clone())
            .await
            .map_err(|e| AppError::Cache(e.to_string()))?;

        Ok(Self { client, conn })
    }

    /// Get a value from cache
    pub async fn get<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>, AppError> {
        let mut conn = self.conn.clone();
        let value: Option<String> = conn.get(key).await
            .map_err(|e| AppError::Cache(e.to_string()))?;
        
        match value {
            Some(json) => {
                let parsed = serde_json::from_str(&json)
                    .map_err(|e| AppError::Cache(e.to_string()))?;
                Ok(Some(parsed))
            }
            None => Ok(None),
        }
    }

    /// Set a value in cache with TTL (seconds)
    pub async fn set<T: Serialize>(&self, key: &str, value: &T, ttl_seconds: u64) -> Result<(), AppError> {
        let mut conn = self.conn.clone();
        let json = serde_json::to_string(value)
            .map_err(|e| AppError::Cache(e.to_string()))?;
        
        conn.set_ex::<_, _, ()>(key, json, ttl_seconds).await
            .map_err(|e| AppError::Cache(e.to_string()))?;
        
        Ok(())
    }

    /// Delete a key from cache
    pub async fn delete(&self, key: &str) -> Result<(), AppError> {
        let mut conn = self.conn.clone();
        conn.del::<_, ()>(key).await
            .map_err(|e| AppError::Cache(e.to_string()))?;
        Ok(())
    }

    /// Invalidate all keys matching a pattern
    pub async fn invalidate_pattern(&self, pattern: &str) -> Result<(), AppError> {
        let mut conn = self.conn.clone();
        let keys: Vec<String> = conn.keys(pattern).await
            .map_err(|e| AppError::Cache(e.to_string()))?;
        
        if !keys.is_empty() {
            conn.del::<_, ()>(keys).await
                .map_err(|e| AppError::Cache(e.to_string()))?;
        }
        
        Ok(())
    }

    // ========== WRITE-THROUGH PATTERN ==========

    /// Add item to pending write queue
    pub async fn queue_write(&self, queue_name: &str, data: &impl Serialize) -> Result<(), AppError> {
        let mut conn = self.conn.clone();
        let json = serde_json::to_string(data)
            .map_err(|e| AppError::Cache(e.to_string()))?;
        
        conn.lpush::<_, _, ()>(format!("pending:{}", queue_name), json).await
            .map_err(|e| AppError::Cache(e.to_string()))?;
        
        conn.incr::<_, _, ()>(format!("pending:{}:count", queue_name), 1).await
            .map_err(|e| AppError::Cache(e.to_string()))?;
        
        Ok(())
    }

    /// Get pending records from queue
    pub async fn get_pending<T: DeserializeOwned>(&self, queue_name: &str, batch_size: isize) -> Result<Vec<T>, AppError> {
        let mut conn = self.conn.clone();
        let key = format!("pending:{}", queue_name);
        
        let items: Vec<String> = conn.lrange(&key, 0, batch_size - 1).await
            .map_err(|e| AppError::Cache(e.to_string()))?;
        
        items.into_iter()
            .map(|json| serde_json::from_str(&json).map_err(|e| AppError::Cache(e.to_string())))
            .collect()
    }

    /// Remove synced records from queue
    pub async fn remove_synced(&self, queue_name: &str, count: isize) -> Result<(), AppError> {
        let mut conn = self.conn.clone();
        let key = format!("pending:{}", queue_name);
        
        conn.ltrim::<_, ()>(&key, count, -1).await
            .map_err(|e| AppError::Cache(e.to_string()))?;
        
        conn.decr::<_, _, ()>(format!("pending:{}:count", queue_name), count as i64).await
            .map_err(|e: redis::RedisError| AppError::Cache(e.to_string()))?;
        
        Ok(())
    }

    /// Get pending count
    pub async fn get_pending_count(&self, queue_name: &str) -> Result<i64, AppError> {
        let mut conn = self.conn.clone();
        let count: i64 = conn.get(format!("pending:{}:count", queue_name)).await
            .unwrap_or(0);
        Ok(count)
    }
}

/// Helper for tenant-scoped cache keys
pub fn tenant_key(tenant_id: &Uuid, key: &str) -> String {
    format!("tenant:{}:{}", tenant_id, key)
}
