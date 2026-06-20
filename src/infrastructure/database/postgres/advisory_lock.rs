// 트랜잭션 범위 분산 락. 동일 키의 동시 요청을 DB 레벨에서 차단.
use fnv::FnvHasher; // Go의 fnv.New32a와 동일 알고리즘 → 언어 간 락 키 호환
use sqlx::PgConnection;
use std::hash::{Hash, Hasher};

/// Go 템플릿의 NSLockName에 해당하는 기본 네임스페이스
// pub const NS_LOCK_NAME: i32 = 1001;
pub const NS_USER_SIGN_UP: i32 = 1001;

/// 트랜잭션 범위 PostgreSQL advisory lock 획득 시도.
/// 트랜잭션 종료 시 자동 해제 (session lock 아님).
/// Go의 pg_try_advisory_xact_lock과 동일.
pub async fn try_advisory_xact_lock(
    conn: &mut PgConnection,
    namespace: i32,
    key: &str,
) -> Result<bool, sqlx::Error> {
    let mut hasher = FnvHasher::default();
    key.hash(&mut hasher);
    let key_hash = hasher.finish() as i32;

    let row: (bool,) = sqlx::query_as("SELECT pg_try_advisory_xact_lock($1, $2)")
        .bind(namespace)
        .bind(key_hash)
        .fetch_one(conn)
        .await?;

    Ok(row.0)
}
