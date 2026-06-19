// tokio::spawn으로 백그라운드 실행. 서버 루프와 독립적으로 24시간마다 집계.
use std::sync::Arc;

use crate::domain::aggregator::AggregatorService;

pub fn spawn_aggregate_signups(service: Arc<dyn AggregatorService>) {
    tokio::spawn(async move {
        let mut interval =
            tokio::time::interval(tokio::time::Duration::from_secs(24 * 60 * 60));
        interval.tick().await; // 첫 tick 소비 → 시작 즉시 실행 방지 (두 번째 tick부터 실행)
        loop {
            interval.tick().await;
            match service.aggregate_user_signups().await {
                Ok(()) => tracing::info!("user signup stats aggregated"),
                Err(e) => tracing::error!(error = %e, "user signup stats failed"),
            }
        }
    });
}
