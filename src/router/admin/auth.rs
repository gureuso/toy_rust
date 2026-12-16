//! 관리자 로그인/회원가입/로그아웃 페이지 (Python: router/admin/index/router.py signin/signup/signout)

use askama::Template;
use axum::{
    extract::{Query, State},
    response::{Html, IntoResponse, Redirect, Response},
    routing::get,
    Form, Router,
};
use axum_extra::extract::cookie::{Cookie, CookieJar};
use serde::Deserialize;

use crate::schema::admin_user::AdminAuthForm;
use crate::service::admin_auth::{AuthError, MIN_PASSWORD_LEN};
use crate::shared::admin::{signin_url, PREFIX};
use crate::shared::auth::{token_cookie, ADMIN_TOKEN_COOKIE};
use crate::shared::dependencies::GuestOnly;
use crate::shared::error::AppError;
use crate::shared::state::AppState;

/// prefix: PREFIX
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/signin", get(signin_page).post(signin))
        .route("/signup", get(signup_page).post(signup))
        .route("/signout", get(signout))
}

/// templates/admin/signin.html
#[derive(Template)]
#[template(path = "admin/signin.html")]
struct SigninTemplate<'a> {
    prefix: &'static str,
    /// 실패했을 때 입력했던 이메일을 다시 채운다
    email: &'a str,
    error: Option<&'a str>,
    notice: Option<&'static str>,
}

/// templates/admin/signup.html
#[derive(Template)]
#[template(path = "admin/signup.html")]
struct SignupTemplate<'a> {
    prefix: &'static str,
    email: &'a str,
    error: Option<&'a str>,
    min_password_len: usize,
}

#[derive(Deserialize)]
struct SigninQuery {
    /// 가입 직후 리다이렉트면 Some
    signed_up: Option<String>,
}

async fn signin_page(_: GuestOnly, Query(query): Query<SigninQuery>) -> Result<Response, AppError> {
    let notice = query
        .signed_up
        .map(|_| "가입 신청이 완료됐습니다. 승인 후 로그인할 수 있습니다.");
    render(SigninTemplate { prefix: PREFIX, email: "", error: None, notice })
}

async fn signin(
    _: GuestOnly,
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<AdminAuthForm>,
) -> Result<Response, AppError> {
    match state.admin_auth_service.signin(&form.email, &form.password).await {
        Ok(token) => {
            let cookie = token_cookie(ADMIN_TOKEN_COOKIE, token, state.secure_cookie);
            Ok((jar.add(cookie), Redirect::to(PREFIX)).into_response())
        }
        Err(AuthError::Form(error)) => render(SigninTemplate {
            prefix: PREFIX,
            email: &form.email,
            error: Some(&error),
            notice: None,
        }),
        Err(AuthError::App(err)) => Err(err),
    }
}

async fn signup_page(_: GuestOnly) -> Result<Response, AppError> {
    render(SignupTemplate { prefix: PREFIX, email: "", error: None, min_password_len: MIN_PASSWORD_LEN })
}

async fn signup(
    _: GuestOnly,
    State(state): State<AppState>,
    Form(form): Form<AdminAuthForm>,
) -> Result<Response, AppError> {
    match state.admin_auth_service.signup(&form.email, &form.password).await {
        // 승인 전 계정이라 로그인시키지 않고, 안내 문구와 함께 로그인 페이지로
        Ok(_) => Ok(Redirect::to(&format!("{}?signed_up=1", signin_url())).into_response()),
        Err(AuthError::Form(error)) => render(SignupTemplate {
            prefix: PREFIX,
            email: &form.email,
            error: Some(&error),
            min_password_len: MIN_PASSWORD_LEN,
        }),
        Err(AuthError::App(err)) => Err(err),
    }
}

async fn signout(jar: CookieJar) -> impl IntoResponse {
    let jar = jar.remove(Cookie::build(ADMIN_TOKEN_COOKIE).path("/"));
    (jar, Redirect::to(&signin_url()))
}

fn render(page: impl Template) -> Result<Response, AppError> {
    Ok(Html(page.render()?).into_response())
}
