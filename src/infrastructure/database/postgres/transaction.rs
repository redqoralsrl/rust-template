// Pool 래퍼. FnOnce 클로저 라이프타임 문제로 명시적 begin/commit/rollback 채택.
use sqlx::{PgPool, Postgres, Transaction};

pub struct TransactionManager {
    pool: PgPool,
}

impl TransactionManager {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    // pool.begin()은 커넥션을 꺼내 트랜잭션 시작. Transaction이 커넥션 소유 → 'static 라이프타임 가능.
    pub async fn begin(&self) -> Result<Transaction<'static, Postgres>, sqlx::Error> {
        self.pool.begin().await
    }
}
