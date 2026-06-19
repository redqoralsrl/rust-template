// UserRepository 포트의 PostgreSQL 구현체 (Adapter).
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::domain::user::{Error, User, UserRepository};

pub struct PgUserRepository;

impl PgUserRepository {
    pub fn new() -> Self {
        Self
    }
}

impl Default for PgUserRepository {
    fn default() -> Self {
        Self::new()
    }
}

// sqlx::FromRow 덕분에 query_as로 자동 매핑. User와 분리해 DB 스키마 변경을 격리.
#[derive(sqlx::FromRow)]
struct UserRow {
    id: Uuid,
    email: String,
    password_hash: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    last_login_at: Option<DateTime<Utc>>,
}

impl From<UserRow> for User {
    fn from(row: UserRow) -> Self {
        User {
            id: row.id,
            email: row.email,
            password_hash: row.password_hash,
            created_at: row.created_at,
            updated_at: row.updated_at,
            last_login_at: row.last_login_at,
        }
    }
}

// PostgreSQL 에러코드 23505 = unique_violation. 이메일 중복 삽입 감지.
fn is_unique_violation(e: &sqlx::Error) -> bool {
    if let sqlx::Error::Database(db_err) = e {
        return db_err.code().as_deref() == Some("23505");
    }
    false
}

#[async_trait]
impl UserRepository for PgUserRepository {
    async fn create(
        &self,
        conn: &mut PgConnection,
        email: &str,
        password_hash: &str,
    ) -> Result<User, Error> {
        let row = sqlx::query_as::<_, UserRow>(
            r#"
            INSERT INTO users (email, password_hash)
            VALUES ($1, $2)
            RETURNING id, email, password_hash, created_at, updated_at, last_login_at
            "#,
        )
        .bind(email)
        .bind(password_hash)
        .fetch_one(conn)
        .await
        .map_err(|e| {
            if is_unique_violation(&e) {
                Error::AlreadyExists
            } else {
                Error::Database(e)
            }
        })?;

        Ok(row.into())
    }

    async fn find_by_email(&self, conn: &mut PgConnection, email: &str) -> Result<User, Error> {
        let row = sqlx::query_as::<_, UserRow>(
            r#"
            SELECT id, email, password_hash, created_at, updated_at, last_login_at
            FROM users
            WHERE email = $1
            "#,
        )
        .bind(email)
        .fetch_optional(conn)
        .await?
        .ok_or(Error::NotFound)?;

        Ok(row.into())
    }

    async fn record_login(&self, conn: &mut PgConnection, user_id: Uuid) -> Result<(), Error> {
        sqlx::query("INSERT INTO user_login_logs (user_id) VALUES ($1)")
            .bind(user_id)
            .execute(&mut *conn)
            .await?;

        sqlx::query("UPDATE users SET last_login_at = NOW() WHERE id = $1")
            .bind(user_id)
            .execute(conn)
            .await?;

        Ok(())
    }
}
