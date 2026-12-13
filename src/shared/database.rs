use std::time::Duration;

use sea_orm::{ConnectOptions, Database, DatabaseConnection, DbErr};

/// DB 연결 (Python: shared/mysql.py)
pub async fn connect(database_url: &str) -> Result<DatabaseConnection, DbErr> {
    let mut opt = ConnectOptions::new(database_url);
    opt.max_connections(10)
        .connect_timeout(Duration::from_secs(5))
        .sqlx_logging(false);
    Database::connect(opt).await
}
