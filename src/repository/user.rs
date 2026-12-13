use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, DbErr, EntityTrait, QueryFilter,
    QueryOrder, Set,
};

use crate::schema::user::{self, CreateUser, UserEntity};

/// 데이터 접근 계층 (SeaORM)
pub struct UserRepository {
    db: DatabaseConnection,
}

impl UserRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    pub async fn create(&self, create_user: CreateUser) -> Result<UserEntity, DbErr> {
        user::ActiveModel {
            email: Set(create_user.email.to_string()),
            password: Set(Some(create_user.password)),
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
