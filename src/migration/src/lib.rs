pub use sea_orm_migration::prelude::*;

mod m20261213_000001_create_user_table;
mod m20261214_000001_create_admin_user_table;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261213_000001_create_user_table::Migration),
            Box::new(m20261214_000001_create_admin_user_table::Migration),
        ]
    }
}
