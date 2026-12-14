use axum::{routing::get, Router};
use crate::schema::RootResponse;
use crate::shared::error::AppError;
use crate::shared::extract::Json;
use crate::shared::state::AppState;

/// prefix: /admin
pub fn router() -> Router<AppState> {
    Router::new().route("/", get(root))
}

async fn root(
) -> Result<Json<RootResponse>, AppError> {
    Ok(Json(RootResponse { ping: "pong".to_string() }))
}