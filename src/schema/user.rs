use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/// `user` 테이블 (Python: user_table + UserEntity)
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize)]
#[sea_orm(table_name = "user")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    #[sea_orm(unique, column_type = "String(StringLen::N(50))")]
    pub email: String,
    /// 응답 JSON 에는 절대 포함하지 않는다.
    #[serde(skip_serializing)]
    #[sea_orm(column_type = "String(StringLen::N(255))")]
    pub password: Option<String>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

/// 다른 계층에서 쓰기 편하도록 붙인 별칭
pub type UserEntity = Model;

/// POST /api/users 요청 바디
#[derive(Debug, Deserialize)]
pub struct CreateUser {
    pub email: String,
    pub password: String,
}

/// POST /api/users 응답: {"token": "..."}
#[derive(Debug, Serialize)]
pub struct TokenResponse {
    pub token: String,
}

/// GET /api/users 응답: {"users": [...]}
#[derive(Debug, Serialize)]
pub struct UserListResponse {
    pub users: Vec<UserEntity>,
}

/// GET /api/users/:id 응답: {"user": [...]}
#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub user: UserEntity,
}
