//! 관리자 앱 (Python: router/admin)

mod auth;
mod index;

pub use auth::CurrentAdmin;

use axum::Router;
use tower_http::services::ServeDir;

use crate::shared::state::AppState;

/// 관리자 페이지 URL prefix. 바꿀 때는 여기만 바꾸면 템플릿 링크도 따라간다.
pub const PREFIX: &str = "/zxcv";

/// `cargo run --bin admin`
pub fn create_app(state: AppState) -> Router {
    let router = Router::new()
        .nest(PREFIX, index::router().merge(auth::router()))
        // CSS/JS/이미지 (Python: app.mount('/static', StaticFiles(...)))
        .nest_service("/static", ServeDir::new("static"));
    super::finish(router, state)
}
