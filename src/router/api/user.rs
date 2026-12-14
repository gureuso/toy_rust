use axum::{extract::State, http::StatusCode, routing::get, Router};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};

use crate::schema::user::{CreateUser, TokenResponse, UserListResponse, UserResponse};
use crate::shared::auth::{TOKEN_COOKIE, TOKEN_TTL_SECS};
use crate::shared::dependencies::CurrentUser;
use crate::shared::error::AppError;
use crate::shared::extract::{Json, Path};
use crate::shared::state::AppState;

/// prefix: /api/users
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_users).post(create_user))
        .route("/{id}", get(get_user))
}

async fn list_users(
    CurrentUser(current_user): CurrentUser,
    State(state): State<AppState>,
) -> Result<Json<UserListResponse>, AppError> {
    tracing::debug!("list_users by user {}", current_user.id);
    let users = state.user_service.find_all().await?;
    Ok(Json(UserListResponse { users }))
}

async fn get_user(
    CurrentUser(current_user): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<UserResponse>, AppError> {
    tracing::debug!("get_user {id} by user {}", current_user.id);
    let user = state.user_service.find_one_by_id(id).await?;
    Ok(Json(UserResponse { user }))
}

/// 인증 없이 호출 가능 (가입). 가입 후 토큰을 `x-access-token` 쿠키로 내려준다. (바디에도 같은 토큰)
async fn create_user(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(payload): Json<CreateUser>,
) -> Result<(StatusCode, CookieJar, Json<TokenResponse>), AppError> {
    let token = state.user_service.create(payload).await?;

    let cookie = Cookie::build((TOKEN_COOKIE, token.clone()))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .max_age(time::Duration::seconds(TOKEN_TTL_SECS as i64));

    Ok((StatusCode::CREATED, jar.add(cookie), Json(TokenResponse { token })))
}
