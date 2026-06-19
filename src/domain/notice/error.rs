#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("notice not found")]
    NotFound,

    #[error("notice already exists")]
    AlreadyExists,

    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("internal error: {0}")]
    Internal(String),
}
