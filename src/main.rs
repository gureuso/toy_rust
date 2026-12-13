mod repository;
mod router;
mod schema;
mod service;
mod shared;

use shared::config::Config;
use shared::database;
use shared::state::AppState;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let config = Config::from_env();

    let db = database::connect(&config.database_url)
        .await
        .expect("DB 연결 실패");
    // if config.is_dev() {
    //     database::create_tables(&db).await.expect("테이블 생성 실패");
    // }

    let state = AppState::new(db);
    let app = router::create_app(state);

    let addr = format!("{}:{}", config.app_host, config.app_port);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    tracing::info!("listening on {addr} ({})", config.app_mode);
    axum::serve(listener, app).await.unwrap();
}
