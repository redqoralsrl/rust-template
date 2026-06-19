# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
# Development
make run          # Hot-reload dev server (requires cargo-watch)
make build        # Optimized release build (O3, LTO, single codegen unit)
make test         # Run all tests
make fmt          # Format with cargo fmt
make lint         # cargo clippy -- -D warnings
make check        # fmt + lint

# Database
make db-up        # Start PostgreSQL + Redis containers for local dev
make db-down      # Stop dev containers
make migrate      # Run SQLx migrations
make prepare      # Generate SQLx offline query cache (required before CI builds without a DB)
make prepare-check # Verify offline cache is up to date

# Docker (full stack)
make docker-up
make docker-down
```

Copy `.env.template` to `.env` and fill in values before running locally.

## Architecture

This project implements **Hexagonal Architecture (Ports & Adapters)** with three layers:

### Domain Layer (`src/domain/`)
Pure business logic with no external crate dependencies. Contains traits (ports) that define contracts:
- `UserRepository` / `UserService` — user aggregate
- `AggregatorRepository` / `AggregatorService` — daily/weekly/monthly signup analytics

Domain errors (via `thiserror`) are distinct from HTTP errors and get mapped in handlers.

### Infrastructure Layer (`src/infrastructure/`)
Concrete adapters implementing domain ports:
- **`database/postgres/`** — SQLx adapters (`PgUserRepository`, `PgAggregatorRepository`), `TransactionManager` wrapping `PgPool`, `try_advisory_xact_lock()` for distributed cron locking
- **`database/redis/`** — `DeadpoolRedisClient` connection pool adapter
- **`http/handler/`** — Axum handlers (user registration, login, logout, protected lookup)
- **`http/middleware/`** — JWT auth extractor (`AuthUser`), per-IP rate limiting via token bucket (`governor`), security headers, CORS
- **`http/router.rs`** — Nested `/api/v1` routes; Swagger UI gated to `STAGE=dev`
- **`jwt.rs`** — HS256 token generation/validation; HttpOnly cookies in prod, Bearer header in dev
- **`logger/`** — Pretty console logs in dev, JSON structured logs in prod
- **`cron/`** — Tokio background task that runs every 24h to aggregate signup stats

### Dependency Injection (`src/main.rs`)
All dependencies are explicitly wired in `main.rs` — no DI container. `AppState` holds `Arc<dyn Trait>` for each port, enabling cheap clone + `Send + Sync` sharing across Axum handlers.

## Key Patterns

**Transactions:** Services own transaction boundaries (begin/commit/rollback), not handlers. `TransactionManager` provides explicit control to work around Rust's `'static` lifetime requirements on closures.

**Error mapping chain:** `DomainError` → `AppError` (in handler) → HTTP response via `IntoResponse`. All responses use a unified `ApiResponse<T>` envelope `{ code, message, data, error }`.

**Auth extractor:** Adding `AuthUser` as a handler parameter automatically validates the JWT (from cookie in prod, Bearer header in dev) before the handler body runs.

**SQLx offline mode:** `cargo sqlx prepare` generates `.sqlx/` query metadata so CI can compile without a live database. Run this whenever SQL queries change.

**Rate limiting:** Per-IP `DashMap<IpAddr, RateLimiter>` with automatic cleanup of stale entries every 10 minutes. Default: 30 req/s, burst 60.

## Environment Variables

| Variable | Purpose |
|---|---|
| `STAGE` | `dev` or `prod` — controls logging format, CORS strictness, JWT delivery mode |
| `API_PORT` | Listen port (default 8080) |
| `API_SECRET_KEY` | JWT signing key (≥32 chars) |
| `DB_HOST/PORT/USER/PASSWORD/NAME` | PostgreSQL connection |
| `REDIS_HOST/PORT` | Redis connection |
| `SWAGGER_ID/PASSWORD` | Basic auth for Swagger UI (dev only) |

## Database Migrations

Migrations live in `migrations/` with timestamp-based filenames and run automatically at startup via `sqlx::migrate!`. Key tables: `users`, `user_login_logs`, `user_signup_stats`.
