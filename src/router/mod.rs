//! 앱별 라우터. 앱마다 `create_app` 이 있고, 실행 파일(src/bin/*)이 하나씩 골라 띄운다.
//! (Python: router/api/main.py, router/admin/main.py)

pub mod admin;
pub mod api;

use axum::Router;
use tower_http::trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer};
use tracing::Level;

use crate::schema::RootResponse;
use crate::shared::error::AppError;
use crate::shared::extract::Json;
use crate::shared::state::AppState;

/// 서버 살아있는지 확인 (api, admin 공통)
#[utoipa::path(
    get,
    path = "/api/ping",
    tag = "index",
    responses((status = 200, body = RootResponse)),
)]
async fn ping() -> Json<RootResponse> {
    Json(RootResponse { ping: "pong" })
}

/// 모든 앱에 공통으로 붙는 것: 404 JSON, 접근 로그, 상태 주입
fn finish(router: Router<AppState>, state: AppState) -> Router {
    router
        // 없는 경로는 공통 404 JSON (Python: exception_handler(404))
        .fallback(|| async { AppError::NotFound })
        // 요청마다 "메서드 경로 → 상태코드, 걸린 시간" 로그 (uvicorn 접근 로그 역할)
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
        .with_state(state)
}
