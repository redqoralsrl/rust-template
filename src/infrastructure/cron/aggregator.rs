// tokio-cron-scheduler로 매일 00:00 UTC에 실행. 분산 락은 서비스 계층(AggregatorServiceImpl)에서 처리.
use std::sync::Arc;

use tokio_cron_scheduler::{Job, JobScheduler};

use crate::domain::aggregator::AggregatorService;

pub async fn spawn_aggregate_signups(
    service: Arc<dyn AggregatorService>,
) -> Result<JobScheduler, tokio_cron_scheduler::JobSchedulerError> {
    let scheduler = JobScheduler::new().await?;

    let job = Job::new_async("0 0 0 * * *", move |_uuid, _l| {
        let service = service.clone();
        Box::pin(async move {
            match service.aggregate_user_signups().await {
                Ok(()) => tracing::info!("user signup stats aggregated"),
                Err(e) => tracing::error!(error = %e, "user signup stats failed"),
            }
        })
    })?;

    scheduler.add(job).await?;
    scheduler.start().await?;

    Ok(scheduler)
}
