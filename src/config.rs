// 환경변수를 읽어 Config 구조체로 타입화. main.rs가 가장 먼저 호출.
use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub stage: String,
    pub api_port: String,
    pub api_secret_key: String,
    pub db_host: String,
    pub db_port: String,
    pub db_user: String,
    pub db_password: String,
    pub db_name: String,
    pub swagger_id: String,
    pub swagger_password: String,
    pub redis_host: String,
    pub redis_port: String,
}

impl Config {
    pub fn load() -> Self {
        let _ = dotenvy::dotenv();
        Self {
            stage: env::var("STAGE").unwrap_or_else(|_| "dev".into()),
            api_port: env::var("API_PORT").unwrap_or_else(|_| "8080".into()),
            api_secret_key: env::var("API_SECRET_KEY").expect("API_SECRET_KEY is required"),
            db_host: env::var("DB_HOST").unwrap_or_else(|_| "localhost".into()),
            db_port: env::var("DB_PORT").unwrap_or_else(|_| "5432".into()),
            db_user: env::var("DB_USER").unwrap_or_else(|_| "postgres".into()),
            db_password: env::var("DB_PASSWORD").unwrap_or_else(|_| "postgres".into()),
            db_name: env::var("DB_NAME").unwrap_or_else(|_| "rust_template".into()),
            swagger_id: env::var("SWAGGER_ID").unwrap_or_else(|_| "admin".into()),
            swagger_password: env::var("SWAGGER_PASSWORD").unwrap_or_else(|_| "secret".into()),
            redis_host: env::var("REDIS_HOST").unwrap_or_else(|_| "localhost".into()),
            redis_port: env::var("REDIS_PORT").unwrap_or_else(|_| "6379".into()),
        }
    }

    pub fn is_dev(&self) -> bool {
        self.stage == "dev"
    }

    // Redis URL 조합. redis://host:port 형식.
    pub fn redis_url(&self) -> String {
        format!("redis://{}:{}", self.redis_host, self.redis_port)
    }

    pub fn database_url(&self) -> String {
        let ssl = if self.is_dev() { "disable" } else { "require" };
        format!(
            "postgres://{}:{}@{}:{}/{}?sslmode={}",
            self.db_user, self.db_password, self.db_host, self.db_port, self.db_name, ssl
        )
    }
}
