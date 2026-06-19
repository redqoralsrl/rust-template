// HS256 JWT 생성/검증 어댑터. Claims에 user_id, role 포함.
use chrono::{Duration, Utc};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,
    pub user_id: Uuid,
    pub role: String,
    pub exp: i64,
    pub iat: i64,
}

pub struct JwtAdapter {
    encoding_key: EncodingKey, // 서명과 검증 키를 미리 파싱 → 요청마다 파싱 비용 없음
    decoding_key: DecodingKey,
}

impl JwtAdapter {
    pub fn new(secret: &str) -> Self {
        Self {
            encoding_key: EncodingKey::from_secret(secret.as_bytes()),
            decoding_key: DecodingKey::from_secret(secret.as_bytes()),
        }
    }

    pub fn generate(
        &self,
        user_id: Uuid,
        role: &str,
        duration: Duration,
    ) -> Result<String, jsonwebtoken::errors::Error> {
        let now = Utc::now();
        let claims = Claims {
            sub: user_id.to_string(),
            user_id,
            role: role.to_string(),
            iat: now.timestamp(),
            exp: (now + duration).timestamp(),
        };
        encode(&Header::default(), &claims, &self.encoding_key)
    }

    pub fn validate(&self, token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
        let data = decode::<Claims>(token, &self.decoding_key, &Validation::default())?;
        Ok(data.claims)
    }
}
