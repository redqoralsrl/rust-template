pub mod stdout;

use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::config::Config;

/// 로거를 초기화한다. 각 백엔드 모듈(stdout, file 등)이 자체 필터를 갖는다.
/// 새 백엔드 추가: 모듈 생성 후 .with(module::layer(...)) 한 줄 추가.
pub fn init(config: &Config) {
    tracing_subscriber::registry()
        .with(stdout::layer(config.is_dev()))
        .init();
}
