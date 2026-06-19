// UserService 포트의 구현체. 트랜잭션 관리와 비즈니스 로직 담당.
use std::sync::Arc;

use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use async_trait::async_trait;
use chrono::Duration;

use crate::{
    domain::user::{Error, User, UserRepository, UserService},
    infrastructure::{database::postgres::TransactionManager, jwt::JwtAdapter},
};

pub struct UserServiceImpl {
    // UserRepository trait을 구현한 저장소 객체를 주입받는다.
    // dyn을 사용해서 PgUserRepository 같은 실제 구현체에 직접 의존하지 않고,
    // 테스트용 MockRepository 등으로 쉽게 교체할 수 있다.
    // Arc는 여러 서비스/비동기 작업에서 같은 repository 인스턴스를 안전하게 공유하기 위해 사용한다.
    user_repo: Arc<dyn UserRepository>,

    // DB 트랜잭션 시작/커밋/롤백을 담당하는 매니저.
    // 여러 서비스에서 같은 TransactionManager를 공유할 수 있도록 Arc로 감싼다.
    tx_manager: Arc<TransactionManager>,

    // JWT 토큰 생성/검증을 담당하는 어댑터.
    // 상태를 공유하거나 여러 곳에서 재사용할 수 있도록 Arc로 감싼다.
    jwt: Arc<JwtAdapter>,
}

impl UserServiceImpl {
    pub fn new(
        user_repo: Arc<dyn UserRepository>,
        tx_manager: Arc<TransactionManager>,
        jwt: Arc<JwtAdapter>,
    ) -> Self {
        Self {
            user_repo,
            tx_manager,
            jwt,
        }
    }

    // Argon2id: PHC 우승 알고리즘. bcrypt보다 GPU/ASIC 공격에 강함.
    fn hash_password(password: &str) -> Result<String, Error> {
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|h| h.to_string())
            .map_err(|e| Error::PasswordHash(e.to_string()))
    }

    fn verify_password(password: &str, hash: &str) -> Result<bool, Error> {
        let parsed = PasswordHash::new(hash).map_err(|e| Error::PasswordHash(e.to_string()))?;
        Ok(Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok())
    }
}

#[async_trait]
impl UserService for UserServiceImpl {
    async fn create_user(&self, email: String, password: String) -> Result<User, Error> {
        let hash = Self::hash_password(&password)?;
        let mut tx = self.tx_manager.begin().await.map_err(Error::Database)?;

        let result: Result<User, Error> = async {
            let user = self.user_repo.create(&mut *tx, &email, &hash).await?;
            self.user_repo.record_login(&mut *tx, user.id).await?;
            Ok(user)
        }
        .await;

        match result {
            Ok(user) => {
                tx.commit().await.map_err(Error::Database)?;
                Ok(user)
            }
            Err(e) => {
                let _ = tx.rollback().await;
                Err(e)
            }
        }
    }

    async fn find_by_email(&self, email: String) -> Result<User, Error> {
        // 단순 조회는 트랜잭션 불필요 → 풀에서 직접 커넥션 획득
        let mut conn = self
            .tx_manager
            .pool()
            .acquire()
            .await
            .map_err(Error::Database)?;
        self.user_repo.find_by_email(&mut conn, &email).await
    }

    async fn login(&self, email: String, password: String) -> Result<(User, String), Error> {
        let mut tx = self.tx_manager.begin().await.map_err(Error::Database)?;

        let result: Result<(User, String), Error> = async {
            let user = self.user_repo.find_by_email(&mut *tx, &email).await?;

            if !Self::verify_password(&password, &user.password_hash)? {
                return Err(Error::InvalidCredentials);
            }

            self.user_repo.record_login(&mut *tx, user.id).await?;

            let token = self
                .jwt
                .generate(user.id, "user", Duration::hours(1))
                .map_err(|e| Error::Internal(e.to_string()))?;

            Ok((user, token))
        }
        .await;

        match result {
            Ok(pair) => {
                tx.commit().await.map_err(Error::Database)?;
                Ok(pair)
            }
            Err(e) => {
                let _ = tx.rollback().await;
                Err(e)
            }
        }
    }
}
