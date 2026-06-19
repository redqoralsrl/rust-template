use async_trait::async_trait;
use deadpool_redis::{Pool, redis::AsyncCommands};

#[derive(Debug, thiserror::Error)]
pub enum RedisClientError {
    #[error("pool error: {0}")]
    Pool(#[from] deadpool_redis::PoolError),
    #[error("redis error: {0}")]
    Redis(#[from] deadpool_redis::redis::RedisError),
}

#[async_trait]
pub trait RedisClient: Send + Sync {
    async fn get(&self, key: &str) -> Result<Option<String>, RedisClientError>;
    async fn set(&self, key: &str, value: &str) -> Result<(), RedisClientError>;
    async fn set_ex(&self, key: &str, value: &str, ttl_secs: u64) -> Result<(), RedisClientError>;
    async fn del(&self, key: &str) -> Result<(), RedisClientError>;
    async fn exists(&self, key: &str) -> Result<bool, RedisClientError>;
}

pub struct DeadpoolRedisClient {
    pool: Pool,
}

impl DeadpoolRedisClient {
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl RedisClient for DeadpoolRedisClient {
    async fn get(&self, key: &str) -> Result<Option<String>, RedisClientError> {
        let mut conn = self.pool.get().await?;
        let value: Option<String> = conn.get(key).await?;
        Ok(value)
    }

    async fn set(&self, key: &str, value: &str) -> Result<(), RedisClientError> {
        let mut conn = self.pool.get().await?;
        conn.set::<_, _, ()>(key, value).await?;
        Ok(())
    }

    async fn set_ex(&self, key: &str, value: &str, ttl_secs: u64) -> Result<(), RedisClientError> {
        let mut conn = self.pool.get().await?;
        conn.set_ex::<_, _, ()>(key, value, ttl_secs).await?;
        Ok(())
    }

    async fn del(&self, key: &str) -> Result<(), RedisClientError> {
        let mut conn = self.pool.get().await?;
        conn.del::<_, ()>(key).await?;
        Ok(())
    }

    async fn exists(&self, key: &str) -> Result<bool, RedisClientError> {
        let mut conn = self.pool.get().await?;
        let count: i64 = conn.exists(key).await?;
        Ok(count > 0)
    }
}
