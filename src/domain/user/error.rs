// 도메인 에러. thiserror로 Display 자동 구현. handler에서 AppError로 변환된다.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("user not found")]
    NotFound,

    #[error("user already exists")]
    AlreadyExists,

    #[error("invalid credentials")]
    InvalidCredentials,

    #[error("password hashing failed: {0}")]
    PasswordHash(String),

    #[error("database error: {0}")]
    Database(#[from] sqlx::Error), // From<sqlx::Error> 자동 구현 → ? 로 전파 가능

    #[error("internal error: {0}")]
    Internal(String),
}
