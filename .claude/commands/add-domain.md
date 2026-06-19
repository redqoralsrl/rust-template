Add a new domain to this hexagonal architecture Rust project.

Domain name: $ARGUMENTS

Follow the exact patterns used by the `user` domain. Do ALL of the following steps in order:

---

## Step 1 — Derive naming conventions

From the domain name `$ARGUMENTS`:
- `{name}` = snake_case of `$ARGUMENTS` (e.g. `notice`)
- `{Name}` = PascalCase of `$ARGUMENTS` (e.g. `Notice`)
- `{NAME}` = SCREAMING_SNAKE_CASE of `$ARGUMENTS` (e.g. `NOTICE`)

---

## Step 2 — Create `src/domain/{name}/error.rs`

```rust
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{name} not found")]
    NotFound,

    #[error("{name} already exists")]
    AlreadyExists,

    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("internal error: {0}")]
    Internal(String),
}
```

---

## Step 3 — Create `src/domain/{name}/{name}.rs`

Define the entity struct and the two port traits (`{Name}Repository`, `{Name}Service`).

```rust
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use utoipa::ToSchema;
use uuid::Uuid;

use super::error::Error;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct {Name} {
    pub id: Uuid,
    pub title: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[async_trait]
pub trait {Name}Repository: Send + Sync {
    async fn create(
        &self,
        conn: &mut PgConnection,
        title: &str,
        content: &str,
    ) -> Result<{Name}, Error>;

    async fn find_by_id(&self, conn: &mut PgConnection, id: Uuid) -> Result<{Name}, Error>;

    async fn list(&self, conn: &mut PgConnection) -> Result<Vec<{Name}>, Error>;

    async fn delete(&self, conn: &mut PgConnection, id: Uuid) -> Result<(), Error>;
}

#[async_trait]
pub trait {Name}Service: Send + Sync {
    async fn create_{name}(&self, title: String, content: String) -> Result<{Name}, Error>;

    async fn find_{name}(&self, id: Uuid) -> Result<{Name}, Error>;

    async fn list_{name}s(&self) -> Result<Vec<{Name}>, Error>;

    async fn delete_{name}(&self, id: Uuid) -> Result<(), Error>;
}
```

Adjust fields if the domain name implies different data (e.g. `product` → `name`, `price`; `post` → `title`, `body`). Use judgment based on the domain name.

---

## Step 4 — Create `src/domain/{name}/repository.rs`

PostgreSQL adapter implementing `{Name}Repository`.

```rust
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::domain::{name}::{Error, {Name}, {Name}Repository};

pub struct Pg{Name}Repository;

impl Pg{Name}Repository {
    pub fn new() -> Self {
        Self
    }
}

impl Default for Pg{Name}Repository {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(sqlx::FromRow)]
struct {Name}Row {
    id: Uuid,
    title: String,
    content: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<{Name}Row> for {Name} {
    fn from(row: {Name}Row) -> Self {
        {Name} {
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
impl {Name}Repository for Pg{Name}Repository {
    async fn create(
        &self,
        conn: &mut PgConnection,
        title: &str,
        content: &str,
    ) -> Result<{Name}, Error> {
        let row = sqlx::query_as::<_, {Name}Row>(
            r#"
            INSERT INTO {name}s (title, content)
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

    async fn find_by_id(&self, conn: &mut PgConnection, id: Uuid) -> Result<{Name}, Error> {
        let row = sqlx::query_as::<_, {Name}Row>(
            r#"
            SELECT id, title, content, created_at, updated_at
            FROM {name}s
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(conn)
        .await?
        .ok_or(Error::NotFound)?;

        Ok(row.into())
    }

    async fn list(&self, conn: &mut PgConnection) -> Result<Vec<{Name}>, Error> {
        let rows = sqlx::query_as::<_, {Name}Row>(
            r#"
            SELECT id, title, content, created_at, updated_at
            FROM {name}s
            ORDER BY created_at DESC
            "#,
        )
        .fetch_all(conn)
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn delete(&self, conn: &mut PgConnection, id: Uuid) -> Result<(), Error> {
        let result = sqlx::query("DELETE FROM {name}s WHERE id = $1")
            .bind(id)
            .execute(conn)
            .await?;

        if result.rows_affected() == 0 {
            return Err(Error::NotFound);
        }

        Ok(())
    }
}
```

Align the SQL table name, column names, and `{Name}Row` fields with whatever fields you defined in Step 3.

---

## Step 5 — Create `src/domain/{name}/service.rs`

```rust
use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

use crate::{
    domain::{name}::{Error, {Name}, {Name}Repository, {Name}Service},
    infrastructure::database::postgres::TransactionManager,
};

pub struct {Name}ServiceImpl {
    {name}_repo: Arc<dyn {Name}Repository>,
    tx_manager: Arc<TransactionManager>,
}

impl {Name}ServiceImpl {
    pub fn new(
        {name}_repo: Arc<dyn {Name}Repository>,
        tx_manager: Arc<TransactionManager>,
    ) -> Self {
        Self { {name}_repo, tx_manager }
    }
}

#[async_trait]
impl {Name}Service for {Name}ServiceImpl {
    async fn create_{name}(&self, title: String, content: String) -> Result<{Name}, Error> {
        let mut tx = self.tx_manager.begin().await.map_err(Error::Database)?;

        let result = self.{name}_repo.create(&mut *tx, &title, &content).await;

        match result {
            Ok(item) => {
                tx.commit().await.map_err(Error::Database)?;
                Ok(item)
            }
            Err(e) => {
                let _ = tx.rollback().await;
                Err(e)
            }
        }
    }

    async fn find_{name}(&self, id: Uuid) -> Result<{Name}, Error> {
        let mut conn = self.tx_manager.pool().acquire().await.map_err(Error::Database)?;
        self.{name}_repo.find_by_id(&mut conn, id).await
    }

    async fn list_{name}s(&self) -> Result<Vec<{Name}>, Error> {
        let mut conn = self.tx_manager.pool().acquire().await.map_err(Error::Database)?;
        self.{name}_repo.list(&mut conn).await
    }

    async fn delete_{name}(&self, id: Uuid) -> Result<(), Error> {
        let mut tx = self.tx_manager.begin().await.map_err(Error::Database)?;

        let result = self.{name}_repo.delete(&mut *tx, id).await;

        match result {
            Ok(()) => {
                tx.commit().await.map_err(Error::Database)?;
                Ok(())
            }
            Err(e) => {
                let _ = tx.rollback().await;
                Err(e)
            }
        }
    }
}
```

---

## Step 6 — Create `src/domain/{name}/mod.rs`

```rust
pub mod error;
pub mod repository;
pub mod service;
mod {name};

pub use error::Error;
pub use {name}::{Name}, {Name}Repository, {Name}Service};
```

---

## Step 7 — Update `src/domain/mod.rs`

Add `pub mod {name};` alongside the existing module declarations.

---

## Step 8 — Create `src/infrastructure/http/handler/{name}.rs`

```rust
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use crate::{
    domain::{name}::{Error as {Name}Error, {Name}},
    infrastructure::http::{
        app_state::AppState, error::AppError, middleware::auth::AuthUser, response::ApiResponse,
    },
};

fn err(e: {Name}Error) -> AppError {
    match e {
        {Name}Error::NotFound => AppError::NotFound,
        {Name}Error::AlreadyExists => AppError::Conflict("{name} already exists".into()),
        {Name}Error::Database(db_err) => {
            tracing::error!(error = %db_err, "database error");
            AppError::Internal(anyhow::anyhow!("database error"))
        }
        {Name}Error::Internal(msg) => AppError::Internal(anyhow::anyhow!(msg)),
    }
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct Create{Name}Request {
    #[validate(length(min = 1, message = "title must not be empty"))]
    pub title: String,
    #[validate(length(min = 1, message = "content must not be empty"))]
    pub content: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct {Name}ListResponse {
    pub items: Vec<{Name}>,
    pub total: usize,
}

/// POST /api/v1/{name}s
#[utoipa::path(
    post,
    path = "/api/v1/{name}s",
    tag = "{Name}s",
    request_body = Create{Name}Request,
    security(("bearer_auth" = [])),
    responses(
        (status = 201, description = "{Name} created", body = inline(ApiResponse<{Name}>)),
        (status = 400, description = "Validation error"),
        (status = 409, description = "{Name} already exists"),
    )
)]
pub async fn create_{name}(
    State(state): State<AppState>,
    _auth: AuthUser,
    Json(req): Json<Create{Name}Request>,
) -> Result<impl IntoResponse, AppError> {
    req.validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let item = state
        .{name}_service
        .create_{name}(req.title, req.content)
        .await
        .map_err(err)?;

    Ok((StatusCode::CREATED, Json(ApiResponse::success(201, "{name} created", item))))
}

/// GET /api/v1/{name}s
#[utoipa::path(
    get,
    path = "/api/v1/{name}s",
    tag = "{Name}s",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "{Name} list", body = inline(ApiResponse<{Name}ListResponse>)),
        (status = 401, description = "Unauthorized"),
    )
)]
pub async fn list_{name}s(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let items = state.{name}_service.list_{name}s().await.map_err(err)?;
    let total = items.len();
    Ok(Json(ApiResponse::success(200, "success", {Name}ListResponse { items, total })))
}

/// GET /api/v1/{name}s/:id
#[utoipa::path(
    get,
    path = "/api/v1/{name}s/{id}",
    tag = "{Name}s",
    params(("id" = Uuid, Path, description = "{Name} ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "{Name} found", body = inline(ApiResponse<{Name}>)),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "{Name} not found"),
    )
)]
pub async fn get_{name}(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let item = state.{name}_service.find_{name}(id).await.map_err(err)?;
    Ok(Json(ApiResponse::success(200, "success", item)))
}

/// DELETE /api/v1/{name}s/:id
#[utoipa::path(
    delete,
    path = "/api/v1/{name}s/{id}",
    tag = "{Name}s",
    params(("id" = Uuid, Path, description = "{Name} ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "{Name} deleted"),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "{Name} not found"),
    )
)]
pub async fn delete_{name}(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    state.{name}_service.delete_{name}(id).await.map_err(err)?;
    Ok(Json(ApiResponse::success(200, "{name} deleted", ())))
}
```

---

## Step 9 — Update `src/infrastructure/http/handler/mod.rs`

Add `pub mod {name};` to the existing declarations.

---

## Step 10 — Update `src/infrastructure/http/app_state.rs`

1. Add import: `use crate::domain::{name}::{Name}Service;`
2. Add field to `AppState`: `pub {name}_service: Arc<dyn {Name}Service>,`

---

## Step 11 — Update `src/infrastructure/http/router.rs`

1. Add `{name}` to the handler import list: `handler::{health, user, {name}}`
2. Add routes inside `build_router`:

```rust
let {name}_routes = Router::new()
    .route("/{name}s", post({name}::create_{name}).get({name}::list_{name}s))
    .route("/{name}s/:id", get({name}::get_{name}).delete({name}::delete_{name}));
```

3. Merge into `api_v1`:
```rust
let api_v1 = Router::new().merge(public_routes).merge(protected_routes).merge({name}_routes);
```

4. Register OpenAPI paths and schemas in the `#[openapi(...)]` derive:
   - paths: `{name}::create_{name}`, `{name}::list_{name}s`, `{name}::get_{name}`, `{name}::delete_{name}`
   - schemas: `crate::domain::{name}::{Name}`, `{name}::Create{Name}Request`, `{name}::{Name}ListResponse`
   - tags: `(name = "{Name}s", description = "{Name} management endpoints")`

---

## Step 12 — Update `src/main.rs`

1. Add imports:
```rust
use domain::{name}::{
    repository::Pg{Name}Repository,
    service::{Name}ServiceImpl,
};
```

2. Inside `main()`, after the existing repo/service wiring:
```rust
let {name}_repo = Arc::new(Pg{Name}Repository::new());
let {name}_service = Arc::new({Name}ServiceImpl::new({name}_repo, tx_manager.clone()));
```

3. Add to `AppState { ... }`:
```rust
{name}_service,
```

---

## Step 13 — Create a migration file

Create `migrations/<timestamp>_create_{name}s.sql` (use the current UTC timestamp in the format `YYYYMMDDHHMMSS`):

```sql
CREATE TABLE {name}s (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    title       TEXT NOT NULL,
    content     TEXT NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

Add or remove columns to match the fields you defined in Step 3.

---

## Step 14 — Verify compilation

Run `cargo check` and fix any compile errors before reporting done. Common issues:
- Missing `pub use` in mod.rs
- Import path typos (`crate::domain::{name}` not `domain::{name}`)
- Router merge order matters — `{name}_routes` must be merged before `.with_state(state)`
- `AppState` fields must be added in the struct definition AND in every place `AppState { ... }` is constructed (currently just `main.rs`)
