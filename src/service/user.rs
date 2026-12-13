use std::sync::Arc;

use crate::repository::UserRepository;
use crate::schema::user::{CreateUser, UserEntity};
use crate::shared::error::AppError;

/// 비즈니스 로직 계층
pub struct UserService {
    user_repository: Arc<UserRepository>,
}

impl UserService {
    pub fn new(user_repository: Arc<UserRepository>) -> Self {
        Self { user_repository }
    }

    pub async fn create(&self, payload: CreateUser) -> Result<UserEntity, AppError> {
        let email = payload.email.trim();
        if email.is_empty() {
            return Err(AppError::BadRequest);
        }
        if self.user_repository.find_one_by_email(email).await?.is_some() {
            return Err(AppError::BadRequest);
        }

        let password = payload.password.trim();
        if password.is_empty() {
            return Err(AppError::BadRequest);
        }
        Ok(self.user_repository.create(payload).await?)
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
