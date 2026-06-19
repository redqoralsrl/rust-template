.PHONY: help run build test fmt lint check docker-up docker-down db-up db-down redis-up redis-down migrate migrate-add prepare

# 기본 타겟
help: ## 사용 가능한 명령 목록
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | \
		awk 'BEGIN {FS = ":.*?## "}; {printf "\033[36m%-20s\033[0m %s\n", $$1, $$2}'

run: ## 개발 서버 실행 (cargo watch 필요: cargo install cargo-watch)
	RUST_LOG=debug cargo watch -x run

run-release: ## 릴리즈 빌드 실행
	cargo run --release

build: ## 릴리즈 빌드
	cargo build --release

test: ## 테스트 실행
	cargo test

fmt: ## 코드 포맷
	cargo fmt

lint: ## Clippy 정적 분석
	cargo clippy -- -D warnings

check: fmt lint ## 포맷 + 린트

docker-up: ## 전체 스택 시작 (DB + API)
	docker compose --env-file .env up -d

docker-down: ## 전체 스택 중지
	docker compose down

db-up: ## DB + Redis 시작 (로컬 개발용)
	docker compose --env-file .env up -d db redis

db-down: ## DB + Redis 중지
	docker compose stop db redis

redis-up: ## Redis만 시작
	docker compose --env-file .env up -d redis

redis-down: ## Redis 중지
	docker compose stop redis

migrate: ## 마이그레이션 실행 (sqlx-cli 필요: cargo install sqlx-cli)
	sqlx migrate run --database-url "$$(grep DATABASE_URL .env | cut -d= -f2-)"

migrate-add: ## 마이그레이션 추가 (예: make migrate-add NAME=add_profile)
	sqlx migrate add $(NAME)

prepare: ## SQLx 오프라인 쿼리 캐시 생성 (CI용)
	cargo sqlx prepare

prepare-check: ## SQLx 오프라인 캐시 검증
	cargo sqlx prepare --check

logs: ## API 컨테이너 로그
	docker compose logs -f api

clean: ## 빌드 아티팩트 정리
	cargo clean
