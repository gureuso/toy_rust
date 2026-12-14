//! 핸들러 인자로 받는 공통 의존성 (Python: shared/dependencies.py)

use axum::{extract::FromRequestParts, http::request::Parts};
use axum_extra::extract::cookie::CookieJar;

use crate::schema::user::UserEntity;
use crate::shared::auth::TOKEN_COOKIE;
use crate::shared::error::AppError;
use crate::shared::state::AppState;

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
