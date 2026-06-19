// PgPool 생성. 지수 백오프로 재시도 → Docker에서 DB가 늦게 뜨는 경우 대응.
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::time::Duration;
use tokio::time::sleep;
use tracing::{info, warn};

const MAX_RETRIES: u32 = 10;
const INITIAL_BACKOFF_MS: u64 = 500;
const MAX_BACKOFF_MS: u64 = 60_000;
const MAX_CONNECTIONS: u32 = 30;
const MIN_CONNECTIONS: u32 = 5;
const ACQUIRE_TIMEOUT_SECS: u64 = 30;
const IDLE_TIMEOUT_SECS: u64 = 600;
const MAX_LIFETIME_SECS: u64 = 1800;

pub async fn create_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    let mut backoff_ms = INITIAL_BACKOFF_MS;

    for attempt in 0..MAX_RETRIES {
        match PgPoolOptions::new()
            .max_connections(MAX_CONNECTIONS)
            .min_connections(MIN_CONNECTIONS)
            .acquire_timeout(Duration::from_secs(ACQUIRE_TIMEOUT_SECS))
            .idle_timeout(Duration::from_secs(IDLE_TIMEOUT_SECS))
            .max_lifetime(Duration::from_secs(MAX_LIFETIME_SECS))
            .connect(database_url)
            .await
        {
            Ok(pool) => {
                info!(attempts = attempt + 1, "Database connected");
                return Ok(pool);
            }
            Err(e) => {
                warn!(
                    error = %e,
                    attempt = attempt + 1,
                    backoff_ms = backoff_ms,
                    "Failed to connect to database, retrying"
                );
                sleep(Duration::from_millis(backoff_ms)).await;
                backoff_ms = (backoff_ms * 2).min(MAX_BACKOFF_MS);
            }
        }
    }

    Err(sqlx::Error::PoolTimedOut)
}
