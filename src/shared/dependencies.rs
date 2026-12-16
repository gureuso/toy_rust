//! 핸들러 인자로 받는 공통 의존성 (Python: shared/dependencies.py)

use axum::{
    extract::FromRequestParts,
    http::request::Parts,
    response::{IntoResponse, Redirect, Response},
};
use axum_extra::extract::cookie::CookieJar;

use crate::schema::admin_user::AdminUserEntity;
use crate::schema::user::UserEntity;
use crate::shared::admin::{signin_url, PREFIX};
use crate::shared::auth::{ADMIN_TOKEN_COOKIE, TOKEN_COOKIE};
use crate::shared::error::AppError;
use crate::shared::state::AppState;

// ---------------------------------------------------------------------------
// 인증 추출기 (Python: verify_admin_token)
// ---------------------------------------------------------------------------

/// 로그인한(승인된) 관리자. 아니면 로그인 페이지로 리다이렉트.
///
/// ```ignore
/// async fn page(CurrentAdmin(admin): CurrentAdmin) { ... }
/// ```
pub struct CurrentAdmin(pub AdminUserEntity);

impl FromRequestParts<AppState> for CurrentAdmin {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        match find_admin(parts, state).await {
            Ok(Some(admin)) => Ok(CurrentAdmin(admin)),
            Ok(None) => Err(Redirect::to(&signin_url()).into_response()),
            Err(err) => Err(err.into_response()),
        }
    }
}

/// 로그인하지 않은 사람만 통과. 이미 로그인한 관리자는 대시보드로 리다이렉트.
/// 로그인/회원가입 페이지에 쓴다.
///
/// ```ignore
/// async fn signin_page(_: GuestOnly) { ... }
/// ```
pub struct GuestOnly;

impl FromRequestParts<AppState> for GuestOnly {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        match find_admin(parts, state).await {
            Ok(None) => Ok(GuestOnly),
            Ok(Some(_)) => Err(Redirect::to(PREFIX).into_response()),
            Err(err) => Err(err.into_response()),
        }
    }
}

async fn find_admin(parts: &Parts, state: &AppState) -> Result<Option<AdminUserEntity>, AppError> {
    let jar = CookieJar::from_headers(&parts.headers);
    match jar.get(ADMIN_TOKEN_COOKIE) {
        Some(cookie) => state.admin_auth_service.authenticate(cookie.value()).await,
        None => Ok(None),
    }
}

/// 로그인한 유저 (Python: `current_user = Depends(verify_api_token)`)
///
/// `x-access-token` 쿠키 → `x-access-token` 헤더 순서로 JWT 를 찾고,
/// 없거나 잘못됐거나 유저가 없으면 403 (40300) 으로 응답한다.
///
/// ```ignore
/// async fn handler(CurrentUser(current_user): CurrentUser) { ... }
/// ```
pub struct CurrentUser(pub UserEntity);

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let token = CookieJar::from_headers(&parts.headers)
            .get(TOKEN_COOKIE)
            .map(|cookie| cookie.value().to_owned())
            .or_else(|| {
                parts
                    .headers
                    .get(TOKEN_COOKIE)
                    .and_then(|value| value.to_str().ok())
                    .map(str::to_owned)
            })
            .ok_or(AppError::PermissionDenied)?;

        let user = state.user_service.authenticate(&token).await?;
        Ok(CurrentUser(user))
    }
}
