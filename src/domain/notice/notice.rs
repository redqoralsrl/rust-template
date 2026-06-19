use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use utoipa::ToSchema;
use uuid::Uuid;

use super::error::Error;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Notice {
    pub id: Uuid,
    pub title: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[async_trait]
pub trait NoticeRepository: Send + Sync {
    async fn create(
        &self,
        conn: &mut PgConnection,
        title: &str,
        content: &str,
    ) -> Result<Notice, Error>;

    async fn find_by_id(&self, conn: &mut PgConnection, id: Uuid) -> Result<Notice, Error>;

    async fn list(&self, conn: &mut PgConnection) -> Result<Vec<Notice>, Error>;

    async fn delete(&self, conn: &mut PgConnection, id: Uuid) -> Result<(), Error>;
}

#[async_trait]
pub trait NoticeService: Send + Sync {
    async fn create_notice(&self, title: String, content: String) -> Result<Notice, Error>;

    async fn find_notice(&self, id: Uuid) -> Result<Notice, Error>;

    async fn list_notices(&self) -> Result<Vec<Notice>, Error>;

    async fn delete_notice(&self, id: Uuid) -> Result<(), Error>;
}
