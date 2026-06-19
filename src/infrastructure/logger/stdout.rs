// 콘솔 출력 레이어. Box<dyn Layer>로 타입 소거해 registry에 동적으로 조립 가능.
use tracing_subscriber::{EnvFilter, Layer, fmt, registry::Registry};

pub fn layer(is_dev: bool) -> Box<dyn Layer<Registry> + Send + Sync + 'static> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        if is_dev {
            EnvFilter::new("debug")
        } else {
            EnvFilter::new("info")
        }
    });

    if is_dev {
        fmt::layer()
            .pretty()
            .with_target(true)
            .with_filter(filter) // 레이어 자체가 필터 보유 → 백엔드별 다른 로그 레벨 설정 가능
            .boxed()
    } else {
        fmt::layer()
            .json()
            .with_target(true)
            .with_current_span(true)
            .with_filter(filter)
            .boxed()
    }
}
