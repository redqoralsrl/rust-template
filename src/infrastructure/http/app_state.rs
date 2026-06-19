// Axum State. Arc<dyn Trait>으로 저장해 Clone 비용 없이 모든 핸들러에 주입된다.
use std::sync::Arc;

use crate::{
    config::Config,
    domain::{notice::NoticeService, user::UserService},
    infrastructure::{
        database::redis::RedisClient, http::middleware::rate_limit::RateLimitState, jwt::JwtAdapter,
    },
};

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub user_service: Arc<dyn UserService>,
    pub notice_service: Arc<dyn NoticeService>,
    pub jwt: Arc<JwtAdapter>,
    pub rate_limit: Arc<RateLimitState>,
    pub redis: Arc<dyn RedisClient>,
}
