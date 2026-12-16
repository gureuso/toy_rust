//! 서비스 API 앱 (Python: router/api)

mod docs;
mod index;
mod user;

pub use docs::{ApiDoc, DOCS_PATH, OPENAPI_PATH};

use axum::Router;

use crate::shared::state::AppState;

/// `cargo run --bin api`
pub fn create_app(state: AppState) -> Router {
    let router = Router::new()
        .nest("/api", index::router())
        .nest("/api/users", user::router())
        .merge(docs::router());
    super::finish(router, state)
}
