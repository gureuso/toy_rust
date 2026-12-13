use axum::{routing::get, Router};

use crate::shared::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/", get(root))
}

async fn root() -> &'static str {
    "Hello, World!"
}
