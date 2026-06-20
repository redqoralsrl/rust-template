use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

use crate::{
    domain::notice::{Error, Notice, NoticeRepository, NoticeService},
    infrastructure::database::{postgres::TransactionManager, redis::RedisClient},
};

const CACHE_KEY: &str = "notice:list";
const CACHE_TTL_SECS: u64 = 900;

pub struct NoticeServiceImpl {
    notice_repo: Arc<dyn NoticeRepository>,
    tx_manager: Arc<TransactionManager>,
    redis: Arc<dyn RedisClient>,
}

impl NoticeServiceImpl {
    pub fn new(
        notice_repo: Arc<dyn NoticeRepository>,
        tx_manager: Arc<TransactionManager>,
        redis: Arc<dyn RedisClient>,
    ) -> Self {
        Self {
            notice_repo,
            tx_manager,
            redis,
        }
    }
}

#[async_trait]
impl NoticeService for NoticeServiceImpl {
    async fn create_notice(&self, title: String, content: String) -> Result<Notice, Error> {
        let mut conn = self
            .tx_manager
            .pool()
            .acquire()
            .await
            .map_err(Error::Database)?;
        let item = self.notice_repo.create(&mut conn, &title, &content).await?;

        if let Err(e) = self.redis.del(CACHE_KEY).await {
            tracing::warn!(error = %e, "failed to invalidate notice list cache");
        }

        Ok(item)
    }

    async fn find_notice(&self, id: Uuid) -> Result<Notice, Error> {
        let mut conn = self
            .tx_manager
            .pool()
            .acquire()
            .await
            .map_err(Error::Database)?;
        self.notice_repo.find_by_id(&mut conn, id).await
    }

    async fn list_notices(&self) -> Result<Vec<Notice>, Error> {
        match self.redis.get(CACHE_KEY).await {
            Ok(Some(json)) => match serde_json::from_str::<Vec<Notice>>(&json) {
                Ok(notices) => return Ok(notices),
                Err(e) => tracing::warn!(error = %e, "notice list cache deserialization failed"),
            },
            Ok(None) => {}
            Err(e) => tracing::warn!(error = %e, "failed to read notice list cache"),
        }

        let mut conn = self
            .tx_manager
            .pool()
            .acquire()
            .await
            .map_err(Error::Database)?;
        let notices = self.notice_repo.list(&mut conn).await?;

        match serde_json::to_string(&notices) {
            Ok(json) => {
                if let Err(e) = self.redis.set_ex(CACHE_KEY, &json, CACHE_TTL_SECS).await {
                    tracing::warn!(error = %e, "failed to write notice list cache");
                }
            }
            Err(e) => tracing::warn!(error = %e, "failed to serialize notice list for cache"),
        }

        Ok(notices)
    }

    async fn delete_notice(&self, id: Uuid) -> Result<(), Error> {
        let mut conn = self
            .tx_manager
            .pool()
            .acquire()
            .await
            .map_err(Error::Database)?;
        self.notice_repo.delete(&mut conn, id).await?;

        if let Err(e) = self.redis.del(CACHE_KEY).await {
            tracing::warn!(error = %e, "failed to invalidate notice list cache");
        }

        Ok(())
    }
}
