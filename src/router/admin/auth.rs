//! 관리자 로그인/회원가입/로그아웃 페이지와 쿠키 인증 (Python: router/admin/index/router.py signin/signup/signout)

use askama::Template;
use axum::{
    extract::{FromRequestParts, Query, State},
    http::request::Parts,
    response::{Html, IntoResponse, Redirect, Response},
    routing::get,
    Form, Router,
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use serde::Deserialize;

use super::PREFIX;
use crate::schema::admin_user::{AdminAuthForm, AdminUserEntity};
use crate::service::admin_auth::AuthError;
use crate::shared::auth::{ADMIN_TOKEN_COOKIE, TOKEN_TTL_SECS};
use crate::shared::error::AppError;
use crate::shared::state::AppState;

/// prefix: super::PREFIX
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/signin", get(signin_page).post(signin))
        .route("/signup", get(signup_page).post(signup))
        .route("/signout", get(signout))
}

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

/// 로그인했으면 Some. 로그인 페이지처럼 "이미 로그인했으면 대시보드로" 에 쓴다.
pub struct OptionalAdmin(pub Option<AdminUserEntity>);

impl FromRequestParts<AppState> for OptionalAdmin {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        Ok(OptionalAdmin(find_admin(parts, state).await?))
    }
}

async fn find_admin(parts: &Parts, state: &AppState) -> Result<Option<AdminUserEntity>, AppError> {
    let jar = CookieJar::from_headers(&parts.headers);
    match jar.get(ADMIN_TOKEN_COOKIE) {
        Some(cookie) => state.admin_auth_service.authenticate(cookie.value()).await,
        None => Ok(None),
    }
}

// ---------------------------------------------------------------------------
// 페이지
// ---------------------------------------------------------------------------

/// templates/admin/signin.html
#[derive(Template)]
#[template(path = "admin/signin.html")]
struct SigninTemplate<'a> {
    prefix: &'static str,
    /// 실패했을 때 입력했던 이메일을 다시 채운다
    email: &'a str,
    error: Option<&'static str>,
    notice: Option<&'static str>,
}

/// templates/admin/signup.html
#[derive(Template)]
#[template(path = "admin/signup.html")]
struct SignupTemplate<'a> {
    prefix: &'static str,
    email: &'a str,
    error: Option<&'static str>,
    min_password_len: usize,
}

#[derive(Deserialize)]
struct SigninQuery {
    /// 가입 직후 리다이렉트면 Some
    signed_up: Option<String>,
}

async fn signin_page(
    OptionalAdmin(admin): OptionalAdmin,
    Query(query): Query<SigninQuery>,
) -> Result<Response, AppError> {
    if admin.is_some() {
        return Ok(Redirect::to(PREFIX).into_response());
    }
    let notice = query
        .signed_up
        .map(|_| "가입 신청이 완료됐습니다. 승인 후 로그인할 수 있습니다.");
    render(SigninTemplate { prefix: PREFIX, email: "", error: None, notice })
}

async fn signin(
    OptionalAdmin(admin): OptionalAdmin,
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<AdminAuthForm>,
) -> Result<Response, AppError> {
    if admin.is_some() {
        return Ok(Redirect::to(PREFIX).into_response());
    }
    match state.admin_auth_service.signin(&form.email, &form.password).await {
        Ok(token) => Ok((jar.add(admin_cookie(token)), Redirect::to(PREFIX)).into_response()),
        Err(AuthError::Form(error)) => render(SigninTemplate {
            prefix: PREFIX,
            email: &form.email,
            error: Some(error),
            notice: None,
        }),
        Err(AuthError::App(err)) => Err(err),
    }
}

async fn signup_page(OptionalAdmin(admin): OptionalAdmin) -> Result<Response, AppError> {
    if admin.is_some() {
        return Ok(Redirect::to(PREFIX).into_response());
    }
    render(SignupTemplate {
        prefix: PREFIX,
        email: "",
        error: None,
        min_password_len: crate::service::admin_auth::MIN_PASSWORD_LEN,
    })
}

async fn signup(
    OptionalAdmin(admin): OptionalAdmin,
    State(state): State<AppState>,
    Form(form): Form<AdminAuthForm>,
) -> Result<Response, AppError> {
    if admin.is_some() {
        return Ok(Redirect::to(PREFIX).into_response());
    }
    match state.admin_auth_service.signup(&form.email, &form.password).await {
        // 승인 전 계정이라 로그인시키지 않고, 안내 문구와 함께 로그인 페이지로
        Ok(_) => Ok(Redirect::to(&format!("{}?signed_up=1", signin_url())).into_response()),
        Err(AuthError::Form(error)) => render(SignupTemplate {
            prefix: PREFIX,
            email: &form.email,
            error: Some(error),
            min_password_len: crate::service::admin_auth::MIN_PASSWORD_LEN,
        }),
        Err(AuthError::App(err)) => Err(err),
    }
}

async fn signout(jar: CookieJar) -> impl IntoResponse {
    let jar = jar.remove(Cookie::build(ADMIN_TOKEN_COOKIE).path("/"));
    (jar, Redirect::to(&signin_url()))
}

// ---------------------------------------------------------------------------

fn signin_url() -> String {
    format!("{PREFIX}/signin")
}

fn admin_cookie(token: String) -> Cookie<'static> {
    Cookie::build((ADMIN_TOKEN_COOKIE, token))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .max_age(time::Duration::seconds(TOKEN_TTL_SECS as i64))
        .build()
}

fn render(page: impl Template) -> Result<Response, AppError> {
    Ok(Html(page.render()?).into_response())
}
