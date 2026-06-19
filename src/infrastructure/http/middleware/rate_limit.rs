// IP별 인메모리 레이트 리밋. governor(token bucket 알고리즘) 사용.
use axum::{
    Json,
    body::Body,
    extract::{ConnectInfo, State},
    http::{Request, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use dashmap::DashMap;
use governor::{
    Quota, RateLimiter,
    clock::DefaultClock,
    middleware::NoOpMiddleware,
    state::{InMemoryState, NotKeyed},
};
use std::{net::SocketAddr, num::NonZeroU32, sync::Arc};
use tokio::time::{Duration, interval};

use crate::infrastructure::http::{app_state::AppState, response::ApiResponse};

type IpLimiter = Arc<RateLimiter<NotKeyed, InMemoryState, DefaultClock, NoOpMiddleware>>;

#[derive(Clone)]
pub struct RateLimitState {
    limiters: Arc<DashMap<std::net::IpAddr, IpLimiter>>, // DashMap: RwLock 없이 샤딩으로 동시 접근 처리
    quota: Quota,
}

impl RateLimitState {
    /// 초당 `rps` 요청, 버스트 `burst` 허용
    pub fn new(rps: u32, burst: u32) -> Self {
        let quota = Quota::per_second(NonZeroU32::new(rps).unwrap())
            .allow_burst(NonZeroU32::new(burst).unwrap());

        let limiters: Arc<DashMap<std::net::IpAddr, IpLimiter>> = Arc::new(DashMap::new());

        // 10분마다 미사용 limiter 정리
        let limiters_clone = limiters.clone();
        tokio::spawn(async move {
            let mut ticker = interval(Duration::from_secs(600));
            loop {
                ticker.tick().await;
                limiters_clone.retain(|_, v| Arc::strong_count(v) > 1); // strong_count==1이면 미들웨어 참조 없음 → 메모리 회수
            }
        });

        Self { limiters, quota }
    }

    fn get_or_create(&self, ip: std::net::IpAddr) -> IpLimiter {
        self.limiters
            .entry(ip)
            .or_insert_with(|| Arc::new(RateLimiter::direct(self.quota)))
            .clone()
    }
}

pub async fn rate_limit_middleware(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    request: Request<Body>,
    next: Next,
) -> Response {
    let path = request.uri().path();
    if path == "/health" {
        return next.run(request).await;
    }

    let limiter = state.rate_limit.get_or_create(addr.ip());

    if limiter.check().is_err() {
        let body = ApiResponse::error(429, "too many requests", None);
        return (StatusCode::TOO_MANY_REQUESTS, Json(body)).into_response();
    }

    next.run(request).await
}
