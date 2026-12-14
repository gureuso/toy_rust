use sea_orm::entity::prelude::*;
use serde::Deserialize;

/// `admin_user` 테이블 (Python: admin_user_table + AdminUserEntity)
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "admin_user")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    #[sea_orm(unique, column_type = "String(StringLen::N(255))")]
    pub email: String,
    /// HMAC-SHA256 해시
    #[sea_orm(column_type = "String(StringLen::N(255))")]
    pub password: String,
    /// 승인된 관리자만 로그인 가능
    pub is_active: bool,
    /// DATETIME 컬럼 ("2026-12-14 00:00:00", 시간대 없음).
    /// DB 기본값(CURRENT_TIMESTAMP)으로 채워진다.
    pub created_at: DateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

pub type AdminUserEntity = Model;

/// 로그인/회원가입 폼 (application/x-www-form-urlencoded)
#[derive(Debug, Deserialize)]
pub struct AdminAuthForm {
    pub email: String,
    pub password: String,
}
