// CORS 설정. dev: 모든 origin 허용, prod: origins 목록에 실제 도메인 추가 필요.
use axum::http::{HeaderName, HeaderValue, Method};
use tower_http::cors::{AllowOrigin, CorsLayer};

pub fn cors_layer(is_dev: bool) -> CorsLayer {
    let allow_methods = vec![
        Method::GET,
        Method::POST,
        Method::PUT,
        Method::DELETE,
        Method::OPTIONS,
        Method::PATCH,
    ];

    let allow_headers = vec![
        HeaderName::from_static("accept"),
        HeaderName::from_static("authorization"),
        HeaderName::from_static("content-type"),
        HeaderName::from_static("x-request-id"),
    ];

    if is_dev {
        CorsLayer::new()
            .allow_origin(tower_http::cors::Any)
            .allow_methods(allow_methods)
            .allow_headers(allow_headers)
            .max_age(std::time::Duration::from_secs(300))
    } else {
        // prod: 허용할 origin을 명시적으로 지정
        let origins: Vec<HeaderValue> = vec![
            // "https://yourdomain.com".parse().unwrap(),
        ];

        CorsLayer::new()
            .allow_origin(AllowOrigin::list(origins))
            .allow_methods(allow_methods)
            .allow_headers(allow_headers)
            .allow_credentials(true)
            .max_age(std::time::Duration::from_secs(300))
    }
}
