//! HTTP Basic 인증 (API 문서 보호용).
//! 브라우저가 아이디/비밀번호 입력창을 띄운다.

use std::sync::Arc;

use axum::{
    extract::{Request, State},
    http::{header, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use base64::{engine::general_purpose::STANDARD, Engine};
use sha2::{Digest, Sha256};

/// Basic 인증 아이디/비밀번호 (.env 의 DOCS_USERNAME / DOCS_PASSWORD)
#[derive(Clone)]
pub struct BasicCredentials {
    pub username: String,
    pub password: String,
}

impl BasicCredentials {
    /// 둘 다 있고 비어 있지 않을 때만 Some
    pub fn from_parts(username: Option<String>, password: Option<String>) -> Option<Self> {
        match (username, password) {
            (Some(username), Some(password)) if !username.is_empty() && !password.is_empty() => {
                Some(Self { username, password })
            }
            _ => None,
        }
    }

    /// `Authorization: Basic base64(id:pw)` 헤더 값이 맞는지
    fn matches(&self, header_value: &str) -> bool {
        let Some(encoded) = header_value.strip_prefix("Basic ") else {
            return false;
        };
        let Ok(decoded) = STANDARD.decode(encoded.trim()) else {
            return false;
        };
        let Ok(decoded) = String::from_utf8(decoded) else {
            return false;
        };
        let Some((username, password)) = decoded.split_once(':') else {
            return false;
        };
        // 길이·내용에 따라 비교 시간이 달라지지 않게 해시끼리 비교 (둘 다 항상 검사)
        let user_ok = same(username, &self.username);
        let pass_ok = same(password, &self.password);
        user_ok & pass_ok
    }
}

fn same(a: &str, b: &str) -> bool {
    let (a, b) = (Sha256::digest(a.as_bytes()), Sha256::digest(b.as_bytes()));
    a.iter().zip(b.iter()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// 미들웨어: 맞으면 통과, 아니면 401 + `WWW-Authenticate` (브라우저 로그인 창)
pub async fn require_basic_auth(
    State(credentials): State<Arc<BasicCredentials>>,
    request: Request,
    next: Next,
) -> Response {
    let authorized = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| credentials.matches(value));

    if authorized {
        next.run(request).await
    } else {
        (
            StatusCode::UNAUTHORIZED,
            [(header::WWW_AUTHENTICATE, r#"Basic realm="API docs", charset="UTF-8""#)],
        )
            .into_response()
    }
}
