use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::domain::notice::{Error, Notice, NoticeRepository};

pub struct PgNoticeRepository;

impl PgNoticeRepository {
    pub fn new() -> Self {
        Self
    }
}

impl Default for PgNoticeRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(sqlx::FromRow)]
struct NoticeRow {
    id: Uuid,
    title: String,
    content: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<NoticeRow> for Notice {
    fn from(row: NoticeRow) -> Self {
        Notice {
            id: row.id,
            title: row.title,
            content: row.content,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

fn is_unique_violation(e: &sqlx::Error) -> bool {
    if let sqlx::Error::Database(db_err) = e {
        return db_err.code().as_deref() == Some("23505");
    }
    false
}

#[async_trait]
impl NoticeRepository for PgNoticeRepository {
    async fn create(
        &self,
        conn: &mut PgConnection,
        title: &str,
        content: &str,
    ) -> Result<Notice, Error> {
        let row = sqlx::query_as::<_, NoticeRow>(
            r#"
            INSERT INTO notices (title, content)
            VALUES ($1, $2)
            RETURNING id, title, content, created_at, updated_at
            "#,
        )
        .bind(title)
        .bind(content)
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

    async fn find_by_id(&self, conn: &mut PgConnection, id: Uuid) -> Result<Notice, Error> {
        let row = sqlx::query_as::<_, NoticeRow>(
            r#"
            SELECT id, title, content, created_at, updated_at
            FROM notices
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(conn)
        .await?
        .ok_or(Error::NotFound)?;

        Ok(row.into())
    }

    async fn list(&self, conn: &mut PgConnection) -> Result<Vec<Notice>, Error> {
        let rows = sqlx::query_as::<_, NoticeRow>(
            r#"
            SELECT id, title, content, created_at, updated_at
            FROM notices
            ORDER BY created_at DESC
            "#,
        )
        .fetch_all(conn)
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn delete(&self, conn: &mut PgConnection, id: Uuid) -> Result<(), Error> {
        let result = sqlx::query("DELETE FROM notices WHERE id = $1")
            .bind(id)
            .execute(conn)
            .await?;

        if result.rows_affected() == 0 {
            return Err(Error::NotFound);
        }

        Ok(())
    }
}
