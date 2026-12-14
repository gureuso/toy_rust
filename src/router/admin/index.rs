use askama::Template;
use axum::{extract::State, response::Html, routing::get, Router};

use crate::schema::RootResponse;
use crate::shared::error::AppError;
use crate::shared::extract::Json;
use crate::shared::state::AppState;

/// prefix: super::PREFIX
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(root))
        .route("/ping", get(ping))
}

/// templates/admin/index.html
#[derive(Template)]
#[template(path = "admin/index.html")]
struct IndexTemplate {
    /// 레이아웃 링크용 URL prefix
    prefix: &'static str,
    /// 사이드바 active 표시용 메뉴 이름
    menu: &'static str,
    total_users: usize,
}

async fn root(State(state): State<AppState>) -> Result<Html<String>, AppError> {
    let total_users = state.user_service.find_all().await?.len();
    let page = IndexTemplate {
        prefix: super::PREFIX,
        menu: "dashboard",
        total_users,
    };
    Ok(Html(page.render()?))
}

async fn ping() -> Result<Json<RootResponse>, AppError> {
    Ok(Json(RootResponse { ping: "pong".to_string() }))
}
