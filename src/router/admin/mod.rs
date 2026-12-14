//! 관리자 앱 (Python: router/admin)

mod index;

use axum::Router;

use crate::shared::state::AppState;

/// `cargo run --bin admin`
pub fn create_app(state: AppState) -> Router {
    let router = Router::new().nest("/admin", index::router());
    super::finish(router, state)
}
