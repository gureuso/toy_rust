mod user;

use axum::Router;

use crate::shared::state::AppState;

/// prefix: /api
pub fn router() -> Router<AppState> {
    Router::new().nest("/users", user::router())
}
