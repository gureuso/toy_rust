use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, DbErr, EntityTrait, QueryFilter, Set};

use crate::schema::admin_user::{self, AdminUserEntity};

pub struct AdminUserRepository {
    db: DatabaseConnection,
}

impl AdminUserRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    /// 승인 전(is_active = false) 상태로 만든다. `password_hash` 는 해시한 값.
    pub async fn create(&self, email: String, password_hash: String) -> Result<AdminUserEntity, DbErr> {
        admin_user::ActiveModel {
            email: Set(email),
            password: Set(password_hash),
            is_active: Set(false),
            ..Default::default()
        }
        .insert(&self.db)
        .await
    }

    pub async fn find_one_by_id(&self, id: i64) -> Result<Option<AdminUserEntity>, DbErr> {
        admin_user::Entity::find_by_id(id).one(&self.db).await
    }

    pub async fn find_one_by_email(&self, email: &str) -> Result<Option<AdminUserEntity>, DbErr> {
        admin_user::Entity::find()
            .filter(admin_user::Column::Email.eq(email))
            .one(&self.db)
            .await
    }
}
