use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, DbErr, EntityTrait, PaginatorTrait,
    QueryFilter, QueryOrder, Set,
};

use crate::schema::user::{self, UserEntity};

/// 데이터 접근 계층 (SeaORM)
pub struct UserRepository {
    db: DatabaseConnection,
}

impl UserRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    /// `password_hash` 는 service 에서 해시한 값이어야 한다.
    pub async fn create(&self, email: String, password_hash: String) -> Result<UserEntity, DbErr> {
        user::ActiveModel {
            email: Set(email),
            password: Set(Some(password_hash)),
            ..Default::default()
        }
        .insert(&self.db)
        .await
    }

    pub async fn find_all(&self) -> Result<Vec<UserEntity>, DbErr> {
        user::Entity::find()
            .order_by_asc(user::Column::Id)
            .all(&self.db)
            .await
    }

    /// SELECT COUNT(*)
    pub async fn count(&self) -> Result<u64, DbErr> {
        user::Entity::find().count(&self.db).await
    }

    pub async fn find_one_by_id(&self, id: i64) -> Result<Option<UserEntity>, DbErr> {
        user::Entity::find_by_id(id).one(&self.db).await
    }

    pub async fn find_one_by_email(&self, email: &str) -> Result<Option<UserEntity>, DbErr> {
        user::Entity::find()
            .filter(user::Column::Email.eq(email))
            .one(&self.db)
            .await
    }
}
