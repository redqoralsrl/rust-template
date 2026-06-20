use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use crate::{
    domain::notice::{Error as NoticeError, Notice},
    infrastructure::http::{
        app_state::AppState, error::AppError, middleware::auth::AuthUser, response::ApiResponse,
    },
};

fn err(e: NoticeError) -> AppError {
    match e {
        NoticeError::NotFound => AppError::NotFound,
        NoticeError::AlreadyExists => AppError::Conflict("notice already exists".into()),
        NoticeError::Database(db_err) => {
            tracing::error!(error = %db_err, "database error");
            AppError::Internal(anyhow::anyhow!("database error"))
        }
        NoticeError::Internal(msg) => AppError::Internal(anyhow::anyhow!(msg)),
    }
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateNoticeRequest {
    #[validate(length(min = 1, message = "title must not be empty"))]
    pub title: String,
    #[validate(length(min = 1, message = "content must not be empty"))]
    pub content: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct NoticeListResponse {
    pub items: Vec<Notice>,
    pub total: usize,
}

/// POST /api/v1/notices
#[utoipa::path(
    post,
    path = "/api/v1/notices",
    tag = "Notices",
    request_body = CreateNoticeRequest,
    security(("bearer_auth" = [])),
    responses(
        (status = 201, description = "Notice created", body = inline(ApiResponse<Notice>)),
        (status = 400, description = "Validation error"),
        (status = 409, description = "Notice already exists"),
    )
)]
pub async fn create_notice(
    State(state): State<AppState>,
    _auth: AuthUser,
    Json(req): Json<CreateNoticeRequest>,
) -> Result<impl IntoResponse, AppError> {
    req.validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let item = state
        .notice_service
        .create_notice(req.title, req.content)
        .await
        .map_err(err)?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::success(201, "notice created", item)),
    ))
}

/// GET /api/v1/notices
#[utoipa::path(
    get,
    path = "/api/v1/notices",
    tag = "Notices",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Notice list", body = inline(ApiResponse<NoticeListResponse>)),
        (status = 401, description = "Unauthorized"),
    )
)]
pub async fn list_notices(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let items = state.notice_service.list_notices().await.map_err(err)?;
    let total = items.len();
    Ok(Json(ApiResponse::success(
        200,
        "success",
        NoticeListResponse { items, total },
    )))
}

/// GET /api/v1/notices/:id
#[utoipa::path(
    get,
    path = "/api/v1/notices/{id}",
    tag = "Notices",
    params(("id" = Uuid, Path, description = "Notice ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Notice found", body = inline(ApiResponse<Notice>)),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "Notice not found"),
    )
)]
pub async fn get_notice(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let item = state.notice_service.find_notice(id).await.map_err(err)?;
    Ok(Json(ApiResponse::success(200, "success", item)))
}

/// DELETE /api/v1/notices/:id
#[utoipa::path(
    delete,
    path = "/api/v1/notices/{id}",
    tag = "Notices",
    params(("id" = Uuid, Path, description = "Notice ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Notice deleted"),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "Notice not found"),
    )
)]
pub async fn delete_notice(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    state.notice_service.delete_notice(id).await.map_err(err)?;
    Ok(Json(ApiResponse::success(200, "notice deleted", ())))
}
