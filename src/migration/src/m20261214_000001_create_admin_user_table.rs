use sea_orm_migration::prelude::*;

/// `admin_user` 테이블 생성 (Python: AdminUser)
/// 가입하면 is_active = false 로 만들어지고, 승인(true)돼야 로그인할 수 있다.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(AdminUser::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(AdminUser::Id)
                            .big_integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(AdminUser::Email)
                            .string_len(255)
                            .not_null()
                            .unique_key(),
                    )
                    .col(ColumnDef::new(AdminUser::Password).string_len(255).not_null())
                    .col(
                        ColumnDef::new(AdminUser::IsActive)
                            .boolean()
                            .not_null()
                            .default(false),
                    )
                    .col(
                        // DATETIME: "2026-12-14 00:00:00" 처럼 시간대 변환 없이 그대로 저장한다.
                        // 엔티티는 DateTime(chrono NaiveDateTime) 으로 읽는다.
                        ColumnDef::new(AdminUser::CreatedAt)
                            .date_time()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(AdminUser::Table).if_exists().to_owned())
            .await
    }
}

/// AdminUser::Table → "admin_user"
#[derive(DeriveIden)]
enum AdminUser {
    Table,
    Id,
    Email,
    Password,
    IsActive,
    CreatedAt,
}
