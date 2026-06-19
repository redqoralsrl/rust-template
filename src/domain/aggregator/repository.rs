// AggregatorRepository 포트의 PostgreSQL 구현체.
use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use sqlx::PgConnection;

use crate::domain::aggregator::{AggregatorRepository, Error};

pub struct PgAggregatorRepository;

impl PgAggregatorRepository {
    pub fn new() -> Self {
        Self
    }
}

impl Default for PgAggregatorRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AggregatorRepository for PgAggregatorRepository {
    async fn count_signups(
        &self,
        conn: &mut PgConnection,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> Result<i64, Error> {
        let count = sqlx::query_scalar(
            "SELECT COUNT(*) FROM users WHERE created_at >= $1 AND created_at < $2",
        )
        .bind(from)
        .bind(to)
        .fetch_one(conn)
        .await?;
        Ok(count)
    }

    // ON CONFLICT DO UPDATE = upsert. 같은 period/period_at가 있으면 count를 덮어쓴다.
    async fn upsert_signup_stats(
        &self,
        conn: &mut PgConnection,
        period: &str,
        period_at: NaiveDate,
        count: i64,
    ) -> Result<(), Error> {
        sqlx::query(
            "INSERT INTO user_signup_stats (period, period_at, count)
             VALUES ($1, $2, $3)
             ON CONFLICT (period, period_at) DO UPDATE SET count = EXCLUDED.count",
        )
        .bind(period)
        .bind(period_at)
        .bind(count)
        .execute(conn)
        .await?;
        Ok(())
    }
}
