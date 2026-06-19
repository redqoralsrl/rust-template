// User 엔티티 + 포트(trait) 정의. 헥사고날의 "계약서" 역할.
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use utoipa::ToSchema;
use uuid::Uuid;

use super::error::Error;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    #[serde(skip_serializing)] // 응답 JSON에서 비밀번호 해시 제외
    pub password_hash: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_login_at: Option<DateTime<Utc>>,
}

// 포트(Port): DB 구현과 무관한 인터페이스. infrastructure가 구현체(PgUserRepository)를 제공.
#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn create(
        &self,
        conn: &mut PgConnection,
        email: &str,
        password_hash: &str,
    ) -> Result<User, Error>;

    async fn find_by_email(&self, conn: &mut PgConnection, email: &str) -> Result<User, Error>;

    async fn record_login(&self, conn: &mut PgConnection, user_id: Uuid) -> Result<(), Error>;
}

// 포트(Port): Use Case 인터페이스. handler는 이 trait만 알면 된다.
#[async_trait]
pub trait UserService: Send + Sync {
    async fn create_user(&self, email: String, password: String) -> Result<User, Error>;

    async fn find_by_email(&self, email: String) -> Result<User, Error>;

    /// Returns (user, jwt_token)
    async fn login(&self, email: String, password: String) -> Result<(User, String), Error>;
}
