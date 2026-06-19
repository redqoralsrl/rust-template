# 도메인 추가 & Cron 추가 순서

---

## 새 도메인 추가 (API까지)

### 1. `src/domain/<name>/<name>.rs` — Entity + Port 정의

```rust
use async_trait::async_trait;
use sqlx::PgConnection;
use super::error::Error;

// 엔티티
pub struct Foo { ... }

// Repository 포트 (DB 구현 몰라도 됨)
#[async_trait]
pub trait FooRepository: Send + Sync {
    async fn create(&self, conn: &mut PgConnection, ...) -> Result<Foo, Error>;
    async fn find_by_id(&self, conn: &mut PgConnection, id: Uuid) -> Result<Foo, Error>;
}

// Service 포트 (핸들러가 아는 유일한 인터페이스)
#[async_trait]
pub trait FooService: Send + Sync {
    async fn create_foo(&self, ...) -> Result<Foo, Error>;
}
```

### 2. `src/domain/<name>/error.rs`

```rust
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("foo not found")]
    NotFound,
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("internal error: {0}")]
    Internal(String),
}
```

### 3. `src/domain/<name>/repository.rs` — SQLx 구현체

```rust
pub struct PgFooRepository;

impl PgFooRepository {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl FooRepository for PgFooRepository {
    async fn create(&self, conn: &mut PgConnection, ...) -> Result<Foo, Error> {
        let row = sqlx::query_as!(Foo, "INSERT INTO foos (...) VALUES (...) RETURNING *", ...)
            .fetch_one(conn)
            .await?;
        Ok(row)
    }
}
```

### 4. `src/domain/<name>/service.rs` — Use Case 구현체

트랜잭션이 필요하면 `TransactionManager` 주입. 간단한 조회만이면 `pool.acquire()` 사용.

```rust
pub struct FooServiceImpl {
    repo: Arc<dyn FooRepository>,
    tx_manager: Arc<TransactionManager>,
}

impl FooServiceImpl {
    pub fn new(repo: Arc<dyn FooRepository>, tx_manager: Arc<TransactionManager>) -> Self {
        Self { repo, tx_manager }
    }
}

#[async_trait]
impl FooService for FooServiceImpl {
    async fn create_foo(&self, ...) -> Result<Foo, Error> {
        // 트랜잭션 패턴
        let mut tx = self.tx_manager.begin().await.map_err(Error::Database)?;
        let result: Result<_, Error> = async {
            let foo = self.repo.create(&mut *tx, ...).await?;
            Ok(foo)
        }.await;
        match result {
            Ok(v) => { tx.commit().await.map_err(Error::Database)?; Ok(v) }
            Err(e) => { let _ = tx.rollback().await; Err(e) }
        }
    }
}
```

### 5. `src/domain/<name>/mod.rs`

```rust
pub mod error;
pub mod repository;
pub mod service;
mod foo;

pub use foo::{Foo, FooRepository, FooService};
pub use error::Error;
```

### 6. `src/domain/mod.rs` — 모듈 등록

```rust
pub mod user;
pub mod aggregator;
pub mod foo;   // 추가
```

### 7. `migrations/<timestamp>_create_foos.sql`

```sql
CREATE TABLE foos (
    id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    ...
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);
```

파일명 형식: `YYYYMMDDHHMMSS_create_foos.sql`

### 8. `src/infrastructure/http/handler/<name>.rs` — Axum 핸들러

```rust
use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use crate::{
    domain::foo::{Error as FooError, Foo},
    infrastructure::http::{app_state::AppState, error::AppError, response::ApiResponse},
};

// 도메인 에러 → HTTP 에러 변환 (각 핸들러 파일에 로컬 정의)
fn err(e: FooError) -> AppError {
    match e {
        FooError::NotFound => AppError::NotFound,
        FooError::Database(e) => {
            tracing::error!(error = %e, "database error");
            AppError::Internal(anyhow::anyhow!("database error"))
        }
        FooError::Internal(msg) => AppError::Internal(anyhow::anyhow!(msg)),
    }
}

#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
pub struct CreateFooRequest { ... }

/// POST /api/v1/foos
#[utoipa::path(
    post,
    path = "/api/v1/foos",
    tag = "Foos",
    request_body = CreateFooRequest,
    responses(
        (status = 201, description = "Foo created", body = inline(ApiResponse<Foo>)),
    )
)]
pub async fn create_foo(
    State(state): State<AppState>,
    Json(req): Json<CreateFooRequest>,
) -> Result<impl IntoResponse, AppError> {
    let foo = state.foo_service.create_foo(...).await.map_err(err)?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(201, "foo created", foo))))
}
```

인증이 필요한 엔드포인트는 파라미터에 `_auth: AuthUser` 추가.

### 9. `src/infrastructure/http/handler/mod.rs`

```rust
pub mod health;
pub mod user;
pub mod foo;   // 추가
```

### 10. `src/infrastructure/http/app_state.rs` — 서비스 필드 추가

```rust
use crate::domain::foo::FooService;

pub struct AppState {
    pub config: Arc<Config>,
    pub user_service: Arc<dyn UserService>,
    pub foo_service: Arc<dyn FooService>,   // 추가
    pub jwt: Arc<JwtAdapter>,
    pub rate_limit: Arc<RateLimitState>,
    pub redis: Arc<dyn RedisClient>,
}
```

### 11. `src/infrastructure/http/router.rs` — 라우트 + OpenAPI 등록

```rust
// 핸들러 import
use super::handler::{health, user, foo};

// OpenAPI 등록
#[derive(OpenApi)]
#[openapi(
    paths(
        // 기존 ...
        foo::create_foo,       // 추가
    ),
    components(schemas(
        // 기존 ...
        crate::domain::foo::Foo,      // 추가 (ToSchema 구현 필요)
        foo::CreateFooRequest,         // 추가
    )),
    tags(
        // 기존 ...
        (name = "Foos", description = "Foo endpoints"),  // 추가
    ),
)]
pub struct ApiDoc;

// 라우트 등록
let public_routes = Router::new()
    .route("/foos", post(foo::create_foo));   // 추가
```

### 12. `src/main.rs` — DI 조립

```rust
use domain::foo::{repository::PgFooRepository, service::FooServiceImpl};

// 기존 pool, tx_manager 생성 후
let foo_repo = Arc::new(PgFooRepository::new());
let foo_service = Arc::new(FooServiceImpl::new(foo_repo, tx_manager.clone()));

let state = AppState {
    config: Arc::new(config.clone()),
    user_service,
    foo_service,   // 추가
    jwt,
    rate_limit,
    redis,
};
```

---

## Cron 추가 순서

### 전제: 집계/통계 목적이면 `domain/aggregator/`에 추가, 독립 도메인이면 별도 생성

---

### Case A: `domain/aggregator/`에 새 집계 메서드 추가

**1. `src/domain/aggregator/aggregator.rs`** — trait에 메서드 추가

```rust
#[async_trait]
pub trait AggregatorRepository: Send + Sync {
    // 기존 메서드들 ...
    async fn count_new_foos(&self, conn: &mut PgConnection, from: DateTime<Utc>, to: DateTime<Utc>) -> Result<i64, Error>;
}

#[async_trait]
pub trait AggregatorService: Send + Sync {
    async fn aggregate_user_signups(&self) -> Result<(), Error>;
    async fn aggregate_foo_stats(&self) -> Result<(), Error>;   // 추가
}
```

**2. `src/domain/aggregator/repository.rs`** — 쿼리 구현 추가

```rust
async fn count_new_foos(&self, conn: &mut PgConnection, from: DateTime<Utc>, to: DateTime<Utc>) -> Result<i64, Error> {
    let count = sqlx::query_scalar("SELECT COUNT(*) FROM foos WHERE created_at >= $1 AND created_at < $2")
        .bind(from).bind(to).fetch_one(conn).await?;
    Ok(count)
}
```

**3. `src/domain/aggregator/service.rs`** — 로직 추가

```rust
async fn aggregate_foo_stats(&self) -> Result<(), Error> {
    let today = Utc::now().date_naive();
    self.run_foo("daily", today - Duration::days(1)).await?;
    Ok(())
}
```

**4. `src/infrastructure/cron/aggregator.rs`** — spawn 함수 추가

```rust
pub fn spawn_aggregate_foos(service: Arc<dyn AggregatorService>) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(60 * 60)); // 1h
        interval.tick().await; // 시작 직후 즉시 실행 방지
        loop {
            interval.tick().await;
            match service.aggregate_foo_stats().await {
                Ok(()) => tracing::info!("foo stats aggregated"),
                Err(e) => tracing::error!(error = %e, "foo stats aggregation failed"),
            }
        }
    });
}
```

> `interval.tick().await`를 루프 **전에 한 번** 호출하는 이유:
> `tokio::time::interval`은 생성 즉시 첫 틱이 발화한다. 미리 소비해서 서버 시작 직후 실행을 막는다.

**5. `src/main.rs`** — spawn 호출 추가

```rust
// AppState 조립 후 (aggregator_service는 기존에 이미 있음)
infrastructure::cron::aggregator::spawn_aggregate_foos(aggregator_service.clone());
```

---

### Case B: 완전히 새로운 독립 Cron 도메인

**1~5** 위 도메인 추가 순서(API 없으므로 핸들러/라우터 단계 생략)를 따라 도메인 생성 후:

**6. `src/infrastructure/cron/<name>.rs`** — spawn 함수

```rust
use std::sync::Arc;
use crate::domain::<name>::<Name>Service;

pub fn spawn_<name>(service: Arc<dyn <Name>Service>) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(/* 주기 */));
        interval.tick().await;
        loop {
            interval.tick().await;
            match service.<method>().await {
                Ok(()) => tracing::info!("<name> cron ok"),
                Err(e) => tracing::error!(error = %e, "<name> cron failed"),
            }
        }
    });
}
```

**7. `src/infrastructure/cron/mod.rs`** — 모듈 등록

```rust
pub mod aggregator;
pub mod <name>;   // 추가
```

**8. `src/main.rs`** — DI 조립 + spawn 호출

```rust
let <name>_repo = Arc::new(Pg<Name>Repository::new());
let <name>_service = Arc::new(<Name>ServiceImpl::new(<name>_repo, tx_manager.clone()));
infrastructure::cron::<name>::spawn_<name>(<name>_service);
```

---

## 체크리스트 요약

### 새 도메인 + API

- [ ] `domain/<name>/<name>.rs` — Entity, Repository trait, Service trait
- [ ] `domain/<name>/error.rs` — thiserror Error enum
- [ ] `domain/<name>/repository.rs` — PgXxxRepository (SQLx)
- [ ] `domain/<name>/service.rs` — XxxServiceImpl (트랜잭션 포함)
- [ ] `domain/<name>/mod.rs` — pub use flat re-export
- [ ] `domain/mod.rs` — `pub mod <name>` 추가
- [ ] `migrations/` — 테이블 생성 SQL
- [ ] `infrastructure/http/handler/<name>.rs` — 핸들러 + `fn err()` + utoipa 어노테이션
- [ ] `infrastructure/http/handler/mod.rs` — `pub mod <name>` 추가
- [ ] `infrastructure/http/app_state.rs` — `<name>_service` 필드 추가
- [ ] `infrastructure/http/router.rs` — paths / schemas / tags / route 등록
- [ ] `main.rs` — repo → service → AppState DI 조립

### 새 Cron 추가

- [ ] 집계 목적이면 `domain/aggregator/`에 메서드 추가, 독립 도메인이면 위 도메인 순서 따름
- [ ] `infrastructure/cron/<name>.rs` — `spawn_*` 함수 (interval + tick 선소비)
- [ ] `infrastructure/cron/mod.rs` — `pub mod <name>` 추가
- [ ] `main.rs` — DI 조립 후 `spawn_*` 호출
