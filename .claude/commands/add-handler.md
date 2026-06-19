Add a single HTTP handler to an existing domain in this hexagonal architecture Rust project.

Arguments: $ARGUMENTS
Format: `<domain> <METHOD> <path> <fn_name>`
Example: `notice PATCH /notices/:id update_notice`

Parse the four arguments:
- `{domain}` = first token, snake_case (e.g. `notice`)
- `{METHOD}` = second token, uppercase HTTP verb (e.g. `PATCH`)
- `{method}` = lowercase of METHOD (e.g. `patch`)
- `{path}` = third token, path relative to `/api/v1` (e.g. `/notices/:id`)
- `{fn_name}` = fourth token, the Rust function name (e.g. `update_notice`)

Derive:
- `{Name}` = PascalCase of `{domain}` (e.g. `Notice`)
- `{path_openapi}` = replace `:param` segments with `{param}` (e.g. `/notices/{id}`)
- Path params = list of `:param` names extracted from `{path}` (e.g. `["id"]`)
- `{tag}` = PascalCase of `{domain}` + "s" (e.g. `Notices`)

---

## Step 1 — Read existing files

Read these files before making any changes:
- `src/infrastructure/http/handler/{domain}.rs`
- `src/infrastructure/http/router.rs`

You need to understand what's already there to avoid duplication.

---

## Step 2 — Add handler function to `src/infrastructure/http/handler/{domain}.rs`

Append to the end of the file. Choose the right shape based on `{METHOD}`:

### GET (no body)
```rust
/// {METHOD} /api/v1{path}
#[utoipa::path(
    {method},
    path = "/api/v1{path_openapi}",
    tag = "{tag}",
    // add params(...) for each path param:
    params(
        ("param_name" = Uuid, Path, description = "…"),
    ),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "…"),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "Not found"),
    )
)]
pub async fn {fn_name}(
    State(state): State<AppState>,
    _auth: AuthUser,
    // one Path extractor per path param:
    Path(param_name): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    // TODO: call state.{domain}_service.{fn_name}(…).await.map_err(err)?;
    Ok(Json(ApiResponse::success(200, "success", ())))
}
```

### POST / PUT / PATCH (with request body)

First add a request DTO above the handler:
```rust
#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct {FnName}Request {
    // TODO: add fields matching the use case
    #[validate(length(min = 1))]
    pub field: String,
}
```

Then the handler:
```rust
/// {METHOD} /api/v1{path}
#[utoipa::path(
    {method},
    path = "/api/v1{path_openapi}",
    tag = "{tag}",
    params(/* path params if any */),
    request_body = {FnName}Request,
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "…"),
        (status = 400, description = "Validation error"),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "Not found"),
    )
)]
pub async fn {fn_name}(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(param_name): Path<Uuid>,   // only if path has params
    Json(req): Json<{FnName}Request>,
) -> Result<impl IntoResponse, AppError> {
    req.validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    // TODO: call state.{domain}_service.{fn_name}(…).await.map_err(err)?;
    Ok(Json(ApiResponse::success(200, "success", ())))
}
```

### DELETE (no body, returns 200)
```rust
/// {METHOD} /api/v1{path}
#[utoipa::path(
    delete,
    path = "/api/v1{path_openapi}",
    tag = "{tag}",
    params(/* path params */),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Deleted"),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "Not found"),
    )
)]
pub async fn {fn_name}(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(param_name): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    // TODO: call state.{domain}_service.{fn_name}(…).await.map_err(err)?;
    Ok(Json(ApiResponse::success(200, "deleted", ())))
}
```

**Missing imports:** Check the top of the handler file. Add any missing imports (e.g. `delete` from `axum::routing`, `Deserialize`/`Validate` for request DTOs, `Path` extractor). Do not duplicate existing imports.

**If `{FnName}Request` DTO was added:** also add it to the OpenAPI schemas in Step 3.

---

## Step 3 — Update `src/infrastructure/http/router.rs`

### 3a. Add `{fn_name}` to the OpenAPI `paths(...)` list

Find the `#[openapi(paths(` block and append `{domain}::{fn_name},`.

### 3b. Add `{FnName}Request` to schemas (only if a new DTO was created)

Find `components(schemas(` and append `{domain}::{FnName}Request,`.

### 3c. Wire the route

Look at the existing `.route(...)` calls in `build_router`. Two cases:

**Case A — a `.route("{path}", ...)` for this exact path already exists:**
Chain the new method onto it. Example: if `.route("/notices/:id", get(notice::get_notice))` exists and you're adding PATCH, change it to:
```rust
.route("/notices/:id", get(notice::get_notice).patch(notice::update_notice))
```

**Case B — no route for this path exists yet:**
Add a new `.route(...)` call. Place it with the other routes for this domain. If no domain-specific router block exists, add it to `protected_routes` or create a new block before `api_v1` is assembled:
```rust
.route("{path}", {method}({domain}::{fn_name}))
```

### 3d. Ensure the routing verb import is present

The `use axum::routing::{get, post, ...}` import at the top of the file must include the new verb (e.g. `patch`, `put`, `delete`). Add it if missing.

---

## Step 4 — Verify compilation

Run `cargo check` and fix any errors before reporting done.

Common issues:
- `{method}` verb not imported in `router.rs` (`use axum::routing::{get, post, patch, ...}`)
- `Path` extractor not imported in handler file
- `Deserialize` / `Validate` not imported when adding a request DTO
- Route path mismatch between handler `#[utoipa::path]` and `.route(...)` in router (`:param` vs `{param}`)
- New DTO added to handler but not to `components(schemas(...))`
