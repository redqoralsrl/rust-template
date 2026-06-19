// HTTP 레이어 공용 에러. IntoResponse 구현으로 핸들러에서 ? 로 바로 반환 가능.
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use thiserror::Error;

use super::response::ApiResponse;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("not found")]
    NotFound,

    #[error("unauthorized")]
    Unauthorized,

    #[error("forbidden")]
    Forbidden,

    #[error("conflict: {0}")]
    Conflict(String),

    #[error("bad request: {0}")]
    BadRequest(String),

    #[error("validation error: {0}")]
    Validation(String),

    #[error("internal server error")]
    Internal(#[from] anyhow::Error), // anyhow::Error → AppError::Internal 자동 변환
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message, error_detail) = match &self {
            AppError::NotFound => (StatusCode::NOT_FOUND, "not found", None),
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized", None),
            AppError::Forbidden => (StatusCode::FORBIDDEN, "forbidden", None),
            AppError::Conflict(msg) => (StatusCode::CONFLICT, "conflict", Some(msg.clone())),
            AppError::BadRequest(msg) => {
                (StatusCode::BAD_REQUEST, "bad request", Some(msg.clone()))
            }
            AppError::Validation(msg) => {
                (StatusCode::BAD_REQUEST, "invalid input", Some(msg.clone()))
            }
            AppError::Internal(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal server error",
                None,
            ),
        };

        let code = status.as_u16();
        let body = ApiResponse::error(code, message, error_detail);
        (status, Json(body)).into_response()
    }
}
