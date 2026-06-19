// deadpool-redis 커넥션 풀 생성. Pool은 Clone이므로 AppState에 직접 저장 가능.
use deadpool_redis::{Config, Pool, Runtime};

pub fn create_pool(redis_url: &str) -> Result<Pool, deadpool_redis::CreatePoolError> {
    Config::from_url(redis_url).create_pool(Some(Runtime::Tokio1))
}
