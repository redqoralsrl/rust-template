// DI 조립 진입점. 모든 의존성을 여기서만 생성하고 주입.
mod config;
mod domain;
mod infrastructure;

use std::sync::Arc;

use config::Config;
use domain::{
    aggregator::{repository::PgAggregatorRepository, service::AggregatorServiceImpl},
    notice::{repository::PgNoticeRepository, service::NoticeServiceImpl},
    user::{repository::PgUserRepository, service::UserServiceImpl},
};
use infrastructure::{
    database::{
        postgres::{TransactionManager, create_pool},
        redis::{DeadpoolRedisClient, create_redis_pool},
    },
    http::{
        app_state::AppState, middleware::rate_limit::RateLimitState, router::build_router,
        server::serve,
    },
    jwt::JwtAdapter,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 1. 설정 로드
    let config = Config::load();

    // 2. 로거 초기화 (가장 먼저)
    infrastructure::logger::init(&config);

    tracing::info!(stage = %config.stage, port = %config.api_port, "Starting rust-template");

    // 3. 데이터베이스 연결 (지수 백오프 재시도)
    let pool = create_pool(&config.database_url()).await?;

    // 4. Redis 연결
    let redis_pool = create_redis_pool(&config.redis_url())?;
    let redis = Arc::new(DeadpoolRedisClient::new(redis_pool));

    // 5. SQLx 마이그레이션 자동 실행
    sqlx::migrate!("./migrations").run(&pool).await?;
    tracing::info!("Database migrations completed");

    // 6. 인프라 어댑터
    let tx_manager = Arc::new(TransactionManager::new(pool));
    let jwt = Arc::new(JwtAdapter::new(&config.api_secret_key));

    // 7. 레포지토리 (도메인 Port → 인프라 Adapter)
    let user_repo = Arc::new(PgUserRepository::new());
    let notice_repo = Arc::new(PgNoticeRepository::new());

    // 8. 애플리케이션 서비스 (Use Case)
    let user_service = Arc::new(UserServiceImpl::new(
        user_repo,
        tx_manager.clone(),
        jwt.clone(),
    ));
    let notice_service = Arc::new(NoticeServiceImpl::new(
        notice_repo,
        tx_manager.clone(),
        redis.clone(),
    ));

    // 9. HTTP AppState 조립
    let rate_limit = Arc::new(RateLimitState::new(30, 60)); // 30 req/s, burst 60

    let state = AppState {
        config: Arc::new(config.clone()),
        user_service,
        notice_service,
        jwt,
        rate_limit,
        redis,
    };

    // 10. 백그라운드 크론 (가입자 수 daily/weekly/monthly 집계)
    let aggregator_repo = Arc::new(PgAggregatorRepository::new());
    let aggregator_service = Arc::new(AggregatorServiceImpl::new(
        aggregator_repo,
        tx_manager.clone(),
    ));
    // 스케줄러 핸들은 main() 종료 시까지 살아있어야 함 (drop 시 중단됨)
    let _scheduler =
        infrastructure::cron::aggregator::spawn_aggregate_signups(aggregator_service).await?;

    // 11. 라우터 구성 및 서버 시작
    let router = build_router(state);

    if config.is_dev() {
        tracing::info!(
            url = %format!("http://localhost:{}/swagger-ui", config.api_port),
            id = %config.swagger_id,
            "Swagger UI available (Basic Auth required)"
        );
    }

    serve(router, &config.api_port).await?;

    Ok(())
}
