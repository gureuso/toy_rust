use askama::Template;
use axum::{extract::State, response::Html, routing::get, Router};

use crate::shared::admin::PREFIX;
use crate::shared::dependencies::CurrentAdmin;
use crate::shared::error::AppError;
use crate::shared::state::AppState;

/// prefix: PREFIX
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(root))
        .route("/ping", get(super::super::ping))
}

/// templates/admin/index.html
#[derive(Template)]
#[template(path = "admin/index.html")]
struct IndexTemplate {
    /// 레이아웃 링크용 URL prefix
    prefix: &'static str,
    /// 사이드바 active 표시용 메뉴 이름
    menu: &'static str,
    /// 상단바에 표시할 로그인한 관리자
    admin_email: String,
    total_users: u64,
}

async fn root(
    CurrentAdmin(admin): CurrentAdmin,
    State(state): State<AppState>,
) -> Result<Html<String>, AppError> {
    let page = IndexTemplate {
        prefix: PREFIX,
        menu: "dashboard",
        admin_email: admin.email,
        total_users: state.user_service.count().await?,
    };
    Ok(Html(page.render()?))
}
