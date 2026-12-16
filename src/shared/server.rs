//! 실행 파일 공통 부트스트랩: 로그 → 설정 → DB → 앱 → 서버
//! (Python: router/*/run.py)

use axum::Router;

use crate::shared::config::Config;
use crate::shared::database;
use crate::shared::state::AppState;

pub async fn run(name: &str, port: fn(&Config) -> u16, create_app: fn(AppState) -> Router) {
    tracing_subscriber::fmt::init();

    let config = Config::from_env();
    let db = database::connect(&config.database_url)
        .await
        .expect("DB 연결 실패");

    let app = create_app(AppState::new(db, &config));

    let addr = format!("{}:{}", config.app_host, port(&config));
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|err| panic!("{addr} 바인드 실패 (포트 사용 중?): {err}"));
    tracing::info!("[{name}] listening on {addr} ({})", config.app_mode);
    axum::serve(listener, app).await.expect("서버 실행 중 에러");
}
