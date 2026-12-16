use axum::{routing::get, Router};

use crate::shared::state::AppState;

/// prefix: /api
pub fn router() -> Router<AppState> {
    Router::new().route("/ping", get(super::super::ping))
}
