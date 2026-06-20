use std::time::Duration;

use axum::{
    Router,
    body::Body,
    http::{HeaderName, Request, Response, StatusCode, header},
    middleware::{self, Next},
    routing::{get, post},
};
use base64::{Engine as _, engine::general_purpose};
use tower::ServiceBuilder;
use tower_http::{
    classify::ServerErrorsFailureClass,
    limit::RequestBodyLimitLayer,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::TraceLayer,
};
use tracing::Span;
use utoipa::{
    Modify, OpenApi,
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
};
use utoipa_swagger_ui::SwaggerUi;

use super::{
    app_state::AppState,
    handler::{health, notice, user},
    middleware::{
        cors::cors_layer, rate_limit::rate_limit_middleware, request_log::request_log_middleware,
        security::security_headers,
    },
};

// OpenAPI 문서에 Bearer 인증 스킴을 추가하는 modifier.
struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            )
        }
    }
}

// utoipa가 컴파일 타임에 OpenAPI 스펙 생성. paths/schemas/tags 세 곳에 등록.
#[derive(OpenApi)]
#[openapi(
    paths(
        health::health_check,
        user::create_user,
        user::login,
        user::logout,
        user::find_by_email,
        notice::create_notice,
        notice::list_notices,
        notice::get_notice,
        notice::delete_notice,
    ),
    components(schemas(
        crate::domain::user::User,
        user::CreateUserRequest,
        user::LoginRequest,
        user::LoginResponse,
        health::HealthResponse,
        crate::domain::notice::Notice,
        notice::CreateNoticeRequest,
        notice::NoticeListResponse,
    )),
    modifiers(&SecurityAddon),
    tags(
        (name = "Auth", description = "Authentication endpoints"),
        (name = "Users", description = "User management endpoints"),
        (name = "Health", description = "Health check endpoints"),
        (name = "Notices", description = "Notice management endpoints"),
    ),
    info(
        title = "Rust Template API",
        version = "1.0.0",
        description = "Hexagonal architecture Rust API template"
    )
)]
pub struct ApiDoc;

async fn swagger_basic_auth(
    req: Request<Body>,
    next: Next,
    expected_id: String,
    expected_password: String,
) -> Response<Body> {
    let authorized = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Basic "))
        .and_then(|encoded| general_purpose::STANDARD.decode(encoded).ok())
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .map(|creds| {
            let mut parts = creds.splitn(2, ':');
            let id = parts.next().unwrap_or_default();
            let pw = parts.next().unwrap_or_default();
            id == expected_id && pw == expected_password
        })
        .unwrap_or(false);

    if !authorized {
        return Response::builder()
            .status(StatusCode::UNAUTHORIZED)
            .header("WWW-Authenticate", r#"Basic realm="Swagger UI""#)
            .body(Body::empty())
            .unwrap();
    }

    next.run(req).await
}

pub fn build_router(state: AppState) -> Router {
    let x_request_id = HeaderName::from_static("x-request-id");
    let is_dev = state.config.is_dev();
    let swagger_id = state.config.swagger_id.clone();
    let swagger_password = state.config.swagger_password.clone();

    // 인증 불필요 (AuthUser extractor 없음)
    let public_routes = Router::new()
        .route("/users", post(user::create_user))
        .route("/auth/login", post(user::login))
        .route("/auth/logout", post(user::logout));

    // 인증 필요 (핸들러 파라미터에 AuthUser가 있으면 JWT 자동 검증)
    let protected_routes = Router::new().route("/users/email/:email", get(user::find_by_email));

    let notice_routes = Router::new()
        .route(
            "/notices",
            post(notice::create_notice).get(notice::list_notices),
        )
        .route(
            "/notices/:id",
            get(notice::get_notice).delete(notice::delete_notice),
        );

    let api_v1 = Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .merge(notice_routes);

    // 미들웨어 적용 순서: 바깥(첫 번째 .layer) → 안(핸들러 직전)
    // security_headers는 RequestBodyLimitLayer 앞에 두어야 body 타입(Limited<Body>)
    // 불일치를 피할 수 있음. rate_limit은 AppState가 필요하므로 from_fn_with_state 사용.
    let tower_layers = ServiceBuilder::new()
        .layer(SetRequestIdLayer::new(
            x_request_id.clone(),
            MakeRequestUuid,
        ))
        .layer(PropagateRequestIdLayer::new(x_request_id))
        .layer(middleware::from_fn(request_log_middleware))
        .layer(middleware::from_fn(security_headers))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(|req: &Request<_>| {
                    let request_id = req
                        .headers()
                        .get("x-request-id")
                        .and_then(|v| v.to_str().ok())
                        .unwrap_or("-");
                    tracing::info_span!(
                        "http",
                        method  = %req.method(),
                        path    = %req.uri().path(),
                        request_id = %request_id,
                        status  = tracing::field::Empty,
                        latency = tracing::field::Empty,
                    )
                })
                .on_request(|_: &Request<_>, _: &Span| {})
                .on_response(|res: &Response<_>, latency: Duration, span: &Span| {
                    span.record("status", res.status().as_u16());
                    span.record("latency", format!("{}ms", latency.as_millis()).as_str());
                })
                .on_failure(
                    |err: ServerErrorsFailureClass, latency: Duration, span: &Span| {
                        span.record("latency", format!("{}ms", latency.as_millis()).as_str());
                        tracing::error!(target: "http", error = %err, "");
                    },
                ),
        )
        .layer(RequestBodyLimitLayer::new(10 * 1024 * 1024)) // 10 MB
        .layer(cors_layer(is_dev));

    let mut app = Router::new()
        .nest("/api/v1", api_v1)
        .route("/health", get(health::health_check))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            rate_limit_middleware,
        ))
        .layer(tower_layers)
        .with_state(state);

    if is_dev {
        let id = swagger_id;
        let pw = swagger_password;
        let swagger_router: Router = Router::new()
            .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
            .layer(middleware::from_fn(
                move |req: Request<Body>, next: Next| {
                    let id = id.clone();
                    let pw = pw.clone();
                    async move { swagger_basic_auth(req, next, id, pw).await }
                },
            ));
        app = app.merge(swagger_router);
    }

    app
}
