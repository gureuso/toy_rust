//! 서비스 API 앱 (Python: router/api)

mod index;
mod user;

use axum::Router;

use crate::shared::state::AppState;

/// `cargo run --bin api`
pub fn create_app(state: AppState) -> Router {
    let router = Router::new()
        .nest("/api", index::router())
        .nest("/api/users", user::router());
    super::finish(router, state)
}
