use std::sync::Arc;

use crate::repository::UserRepository;
use crate::schema::user::{CreateUser, UserEntity};
use crate::shared::auth::{decode_token, encode_token, Audience};
use crate::shared::error::AppError;
use crate::shared::password::hash_password;

/// 비즈니스 로직 계층
pub struct UserService {
    user_repository: Arc<UserRepository>,
    secret: String,
}

impl UserService {
    pub fn new(user_repository: Arc<UserRepository>, secret: String) -> Self {
        Self { user_repository, secret }
    }

    /// 유저를 만들고 그 유저의 JWT 를 돌려준다. (Python: AdminAuthService.signup)
    pub async fn create(&self, payload: CreateUser) -> Result<String, AppError> {
        let email = payload.email.trim();
        if email.is_empty() {
            return Err(AppError::BadRequest);
        }
        if self.user_repository.find_one_by_email(email).await?.is_some() {
            return Err(AppError::BadRequest);
        }

        if payload.password.trim().is_empty() {
            return Err(AppError::BadRequest);
        }

        let password_hash = hash_password(&self.secret, &payload.password);
        let user = self
            .user_repository
            .create(email.to_string(), password_hash)
            .await?;

        encode_token(&self.secret, user.id, Audience::User).map_err(|err| {
            tracing::error!("jwt encode error: {err}");
            AppError::Internal
        })
    }

    /// JWT 를 검증하고 토큰 주인을 돌려준다. 실패하면 403.
    /// (Python: verify_api_token 의 jwt.decode + find_one_by_id)
    pub async fn authenticate(&self, token: &str) -> Result<UserEntity, AppError> {
        let claims = decode_token(&self.secret, token, Audience::User).map_err(|err| {
            tracing::debug!("invalid token: {err}");
            AppError::PermissionDenied
        })?;

        self.user_repository
            .find_one_by_id(claims.id)
            .await?
            .ok_or(AppError::PermissionDenied)
    }

    pub async fn find_all(&self) -> Result<Vec<UserEntity>, AppError> {
        Ok(self.user_repository.find_all().await?)
    }

    pub async fn find_one_by_id(&self, id: i64) -> Result<UserEntity, AppError> {
        self.user_repository
            .find_one_by_id(id)
            .await?
            .ok_or(AppError::NotFound)
    }
}
