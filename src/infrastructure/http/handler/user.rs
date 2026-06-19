use axum::{
    Json,
    extract::{Path, State},
    http::{StatusCode, header::SET_COOKIE},
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

use crate::{
    domain::user::{Error as UserError, User},
    infrastructure::http::{
        app_state::AppState, error::AppError, middleware::auth::AuthUser, response::ApiResponse,
    },
};

const COOKIE_NAME: &str = "access_token";
const COOKIE_MAX_AGE: u32 = 3600;

// 도메인 에러 → HTTP 에러 변환 헬퍼. 각 핸들러 파일에 로컬로 정의해 도메인 의존성 격리.
fn err(e: UserError) -> AppError {
    match e {
        UserError::NotFound => AppError::NotFound,
        UserError::AlreadyExists => AppError::Conflict("user already exists".into()),
        UserError::InvalidCredentials => AppError::Unauthorized,
        UserError::PasswordHash(msg) | UserError::Internal(msg) => {
            AppError::Internal(anyhow::anyhow!(msg))
        }
        UserError::Database(db_err) => {
            tracing::error!(error = %db_err, "database error");
            AppError::Internal(anyhow::anyhow!("database error"))
        }
    }
}

// ── DTOs ──────────────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateUserRequest {
    #[validate(email(message = "invalid email format"))]
    pub email: String,
    #[validate(length(min = 8, message = "password must be at least 8 characters"))]
    pub password: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct LoginRequest {
    #[validate(email)]
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LoginResponse {
    /// dev 환경에서만 포함. prod는 HttpOnly 쿠키로 전달.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_token: Option<String>,
    pub token_type: String,
}

// ── Handlers ──────────────────────────────────────────────────────────────────

/// POST /api/v1/users
#[utoipa::path(
    post,
    path = "/api/v1/users",
    tag = "Users",
    request_body = CreateUserRequest,
    responses(
        (status = 201, description = "User created", body = inline(ApiResponse<User>)),
        (status = 400, description = "Validation error"),
        (status = 409, description = "Email already exists"),
    )
)]
pub async fn create_user(
    State(state): State<AppState>,
    Json(req): Json<CreateUserRequest>,
) -> Result<impl IntoResponse, AppError> {
    req.validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let user = state
        .user_service
        .create_user(req.email, req.password)
        .await
        .map_err(err)?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::success(201, "user created", user)),
    ))
}

/// POST /api/v1/auth/login
#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    tag = "Auth",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login successful", body = inline(ApiResponse<LoginResponse>)),
        (status = 400, description = "Validation error"),
        (status = 401, description = "Invalid credentials"),
    )
)]
pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<impl IntoResponse, AppError> {
    req.validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let (_user, token) = state
        .user_service
        .login(req.email, req.password)
        .await
        .map_err(err)?;

    if state.config.is_dev() {
        Ok((Json(ApiResponse::success(
            200,
            "login successful",
            LoginResponse {
                access_token: Some(token),
                token_type: "Bearer".into(),
            },
        )),)
            .into_response())
    } else {
        let cookie = format!(
            "{}={}; HttpOnly; Secure; SameSite=Strict; Path=/; Max-Age={}",
            COOKIE_NAME, token, COOKIE_MAX_AGE,
        );
        Ok((
            [(SET_COOKIE, cookie)],
            Json(ApiResponse::success(
                200,
                "login successful",
                LoginResponse {
                    access_token: None,
                    token_type: "Bearer".into(),
                },
            )),
        )
            .into_response())
    }
}

/// POST /api/v1/auth/logout
#[utoipa::path(
    post,
    path = "/api/v1/auth/logout",
    tag = "Auth",
    responses(
        (status = 200, description = "Logged out"),
    )
)]
pub async fn logout(State(state): State<AppState>) -> impl IntoResponse {
    if state.config.is_dev() {
        Json(ApiResponse::success(200, "logged out", ())).into_response()
    } else {
        let cookie = format!(
            "{}=; HttpOnly; Secure; SameSite=Strict; Path=/; Max-Age=0",
            COOKIE_NAME,
        );
        (
            [(SET_COOKIE, cookie)],
            Json(ApiResponse::success(200, "logged out", ())),
        )
            .into_response()
    }
}

/// GET /api/v1/users/email/:email
#[utoipa::path(
    get,
    path = "/api/v1/users/email/{email}",
    tag = "Users",
    params(
        ("email" = String, Path, description = "User email")
    ),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "User found", body = inline(ApiResponse<User>)),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "User not found"),
    )
)]
pub async fn find_by_email(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(email): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let user = state.user_service.find_by_email(email).await.map_err(err)?;
    Ok(Json(ApiResponse::success(200, "success", user)))
}
