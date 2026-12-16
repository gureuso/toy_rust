//! 서비스 API 앱 (Python: router/api)

mod docs;
mod index;
mod user;

pub use docs::{ApiDoc, DOCS_PATH, OPENAPI_PATH};

use axum::Router;

use crate::shared::state::AppState;

/// `cargo run --bin api`
pub fn create_app(state: AppState) -> Router {
    let mut router = Router::new()
        .nest("/api", index::router())
        .nest("/api/users", user::router());
    // DOCS_USERNAME / DOCS_PASSWORD 가 없으면 문서는 404 (비밀번호 없이 열리지 않게)
    match state.docs_credentials.clone() {
        Some(credentials) => router = router.merge(docs::router(credentials)),
        None => tracing::warn!("DOCS_USERNAME / DOCS_PASSWORD 가 없어 API 문서를 띄우지 않습니다"),
    }
    super::finish(router, state)
}
