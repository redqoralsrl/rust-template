// 집계 도메인 포트. UserService와 분리해 SRP 준수 (단일 책임 원칙).
use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use sqlx::PgConnection;

use super::error::Error;

#[async_trait]
pub trait AggregatorRepository: Send + Sync {
    async fn count_signups(
        &self,
        conn: &mut PgConnection,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> Result<i64, Error>;

    async fn upsert_signup_stats(
        &self,
        conn: &mut PgConnection,
        period: &str,
        period_at: NaiveDate,
        count: i64,
    ) -> Result<(), Error>;
}

#[async_trait]
pub trait AggregatorService: Send + Sync {
    async fn aggregate_user_signups(&self) -> Result<(), Error>;
}
