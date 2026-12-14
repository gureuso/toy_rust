use axum::{routing::get, Router};

use crate::shared::state::AppState;

/// prefix: /admin
pub fn router() -> Router<AppState> {
    Router::new().route("/", get(root))
}

async fn root() -> &'static str {
    "Hello, Admin!"
}
