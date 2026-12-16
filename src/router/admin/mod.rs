//! 관리자 앱 (Python: router/admin)

mod auth;
mod index;

use axum::Router;
use tower_http::services::ServeDir;

use crate::shared::state::AppState;

pub use crate::shared::admin::PREFIX;

/// `cargo run --bin admin`
pub fn create_app(state: AppState) -> Router {
    let router = Router::new()
        .nest(PREFIX, index::router().merge(auth::router()))
        // CSS/JS/이미지 (Python: app.mount('/static', StaticFiles(...)))
        .nest_service("/static", ServeDir::new("static"));
    super::finish(router, state)
}
