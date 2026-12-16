use axum::{extract::State, http::StatusCode, routing::get, Router};
use axum_extra::extract::cookie::CookieJar;

use crate::schema::user::{CreateUser, TokenResponse, UserListResponse, UserResponse};
use crate::shared::error::ErrorBody;
use crate::shared::auth::{token_cookie, TOKEN_COOKIE};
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

/// 전체 유저 목록 (id 오름차순)
#[utoipa::path(
    get,
    path = "/api/users",
    tag = "users",
    security(("token" = [])),
    responses(
        (status = 200, body = UserListResponse),
        (status = 403, description = "토큰 없음/잘못됨", body = ErrorBody),
    ),
)]
pub(super) async fn list_users(
    CurrentUser(current_user): CurrentUser,
    State(state): State<AppState>,
) -> Result<Json<UserListResponse>, AppError> {
    tracing::debug!("list_users by user {}", current_user.id);
    let users = state.user_service.find_all().await?;
    Ok(Json(UserListResponse { users }))
}

/// 유저 한 명
#[utoipa::path(
    get,
    path = "/api/users/{id}",
    tag = "users",
    security(("token" = [])),
    params(("id" = i64, Path, description = "유저 id")),
    responses(
        (status = 200, body = UserResponse),
        (status = 403, description = "토큰 없음/잘못됨", body = ErrorBody),
        (status = 404, description = "없는 유저", body = ErrorBody),
        (status = 422, description = "id 가 숫자가 아님", body = ErrorBody),
    ),
)]
pub(super) async fn get_user(
    CurrentUser(current_user): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<UserResponse>, AppError> {
    tracing::debug!("get_user {id} by user {}", current_user.id);
    let user = state.user_service.find_one_by_id(id).await?;
    Ok(Json(UserResponse { user }))
}

/// 회원가입 (인증 불필요)
///
/// 가입 후 토큰을 `x-access-token` 쿠키로 내려준다. (바디에도 같은 토큰)
#[utoipa::path(
    post,
    path = "/api/users",
    tag = "users",
    request_body = CreateUser,
    responses(
        (status = 201, description = "가입 성공, `x-access-token` 쿠키도 설정", body = TokenResponse),
        (status = 400, description = "빈 값 또는 이미 가입한 이메일", body = ErrorBody),
        (status = 422, description = "JSON 형식 오류", body = ErrorBody),
    ),
)]
pub(super) async fn create_user(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(payload): Json<CreateUser>,
) -> Result<(StatusCode, CookieJar, Json<TokenResponse>), AppError> {
    let token = state.user_service.create(payload).await?;

    let cookie = token_cookie(TOKEN_COOKIE, token.clone(), state.secure_cookie);

    Ok((StatusCode::CREATED, jar.add(cookie), Json(TokenResponse { token })))
}
