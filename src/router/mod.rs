mod api;
mod index;

use axum::Router;
use tower_http::trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer};
use tracing::Level;

use crate::shared::error::AppError;
use crate::shared::state::AppState;

/// 모든 라우터를 합쳐 앱을 만든다. (Python: APIRouterRegister)
pub fn create_app(state: AppState) -> Router {
    Router::new()
        .merge(index::router())
        .nest("/api", api::router())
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
