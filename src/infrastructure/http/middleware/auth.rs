use axum::{
    async_trait,
    extract::FromRequestParts,
    http::{
        HeaderMap,
        header::{AUTHORIZATION, COOKIE},
        request::Parts,
    },
};
use uuid::Uuid;

use crate::infrastructure::http::{app_state::AppState, error::AppError};

/// 인증된 유저 정보. 핸들러 파라미터에 추가하면 JWT 검증이 자동으로 수행된다.
/// prod: HttpOnly 쿠키(access_token), dev: Authorization Bearer 헤더 모두 허용.
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub role: String,
}

#[async_trait]
impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = if state.config.is_dev() {
            extract_cookie_token(&parts.headers).or_else(|| extract_bearer_token(&parts.headers))
        } else {
            extract_cookie_token(&parts.headers)
        }
        .ok_or(AppError::Unauthorized)?;

        let claims = state
            .jwt
            .validate(&token)
            .map_err(|_| AppError::Unauthorized)?;

        Ok(AuthUser {
            user_id: claims.user_id,
            role: claims.role,
        })
    }
}

// prod: HttpOnly 쿠키에서 토큰 추출 (JS 접근 불가 → XSS 방어)
fn extract_cookie_token(headers: &HeaderMap) -> Option<String> {
    let cookie_header = headers.get(COOKIE)?.to_str().ok()?;
    cookie_header.split(';').find_map(|part| {
        part.trim()
            .strip_prefix("access_token=")
            .map(|v| v.to_string())
    })
}

// dev: Authorization: Bearer <token> 헤더에서 토큰 추출 (Swagger UI 등 클라이언트 편의)
fn extract_bearer_token(headers: &HeaderMap) -> Option<String> {
    let auth_header = headers.get(AUTHORIZATION)?.to_str().ok()?;
    auth_header.strip_prefix("Bearer ").map(|s| s.to_string())
}
