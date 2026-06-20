// 가입자 수를 daily/weekly/monthly로 집계하는 Use Case.
use std::sync::Arc;

use async_trait::async_trait;
use chrono::{Datelike, Duration, NaiveDate, TimeZone, Utc, Weekday};

use crate::{
    domain::aggregator::{AggregatorRepository, AggregatorService, Error},
    infrastructure::database::postgres::{
        NS_USER_SIGN_UP, TransactionManager, try_advisory_xact_lock,
    },
};

pub struct AggregatorServiceImpl {
    repo: Arc<dyn AggregatorRepository>,
    tx_manager: Arc<TransactionManager>,
}

impl AggregatorServiceImpl {
    pub fn new(repo: Arc<dyn AggregatorRepository>, tx_manager: Arc<TransactionManager>) -> Self {
        Self { repo, tx_manager }
    }

    // period_range로 기간 계산 후 count → upsert 순서로 실행.
    // advisory lock으로 인스턴스 간 중복 집계 방지 (트랜잭션 종료 시 자동 해제).
    async fn run(&self, period: &str, period_at: NaiveDate) -> Result<(), Error> {
        let mut tx = self.tx_manager.begin().await?;

        let lock_key = format!("aggregate_signups:{period}:{period_at}");
        if !try_advisory_xact_lock(&mut tx, NS_USER_SIGN_UP, &lock_key).await? {
            tracing::info!(period = %period, period_at = %period_at, "aggregation already in progress on another instance, skipping");
            tx.rollback().await?;
            return Ok(());
        }

        let (from, to) = period_range(period, period_at);
        let count = self.repo.count_signups(&mut tx, from, to).await?;
        self.repo
            .upsert_signup_stats(&mut tx, period, period_at, count)
            .await?;

        tx.commit().await?;
        Ok(())
    }
}

#[async_trait]
impl AggregatorService for AggregatorServiceImpl {
    async fn aggregate_user_signups(&self) -> Result<(), Error> {
        let today = Utc::now().date_naive();

        self.run("daily", today - Duration::days(1)).await?;

        if today.weekday() == Weekday::Mon {
            self.run("weekly", today - Duration::weeks(1)).await?;
        }

        if today.day() == 1 {
            let first_of_last_month = (today - Duration::days(1)).with_day(1).unwrap();
            self.run("monthly", first_of_last_month).await?;
        }

        Ok(())
    }
}

// 집계 기간의 from/to 계산. "daily"=하루, "weekly"=7일, "monthly"=해당 월 전체.
fn period_range(
    period: &str,
    period_at: NaiveDate,
) -> (chrono::DateTime<Utc>, chrono::DateTime<Utc>) {
    let from = Utc.from_utc_datetime(&period_at.and_hms_opt(0, 0, 0).unwrap());
    let to = match period {
        "weekly" => from + Duration::weeks(1),
        "monthly" => {
            let (year, month) = if period_at.month() == 12 {
                (period_at.year() + 1, 1)
            } else {
                (period_at.year(), period_at.month() + 1)
            };
            Utc.from_utc_datetime(
                &NaiveDate::from_ymd_opt(year, month, 1)
                    .unwrap()
                    .and_hms_opt(0, 0, 0)
                    .unwrap(),
            )
        }
        _ => from + Duration::days(1),
    };
    (from, to)
}
