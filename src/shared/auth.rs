//! JWT 발급/검증과 토큰 쿠키 (Python: service/admin_auth.py `_encode_token`, shared/dependencies.py `jwt.decode`)
//! HS256, 키는 .env 의 SECRET.

use std::time::{SystemTime, UNIX_EPOCH};

use axum_extra::extract::cookie::{Cookie, SameSite};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

/// 토큰 유효 기간: 7일
pub const TOKEN_TTL_SECS: u64 = 60 * 60 * 24 * 7;

/// 유저 토큰을 담는 쿠키/헤더 이름 (Python: request.cookies.get('x-access-token'))
pub const TOKEN_COOKIE: &str = "x-access-token";

/// 관리자 토큰을 담는 쿠키 이름
pub const ADMIN_TOKEN_COOKIE: &str = "x-admin-token";

/// 토큰을 누구에게 발급했는지 (`aud` 클레임).
/// 유저 id 1 과 관리자 id 1 의 토큰이 서로 통하지 않게 구분한다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Audience {
    User,
    Admin,
}

impl Audience {
    pub fn as_str(self) -> &'static str {
        match self {
            Audience::User => "user",
            Audience::Admin => "admin",
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    /// 유저 id (Python 토큰과 같은 키 이름)
    pub id: i64,
    /// 만료 시각 (unix 초)
    pub exp: u64,
    /// 발급 대상: "user" | "admin"
    pub aud: String,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("시스템 시간이 1970년 이전")
        .as_secs()
}

/// SECRET 으로 만든 서명/검증 키. 앱 시작 때 한 번 만들어 서비스들이 같이 쓴다.
pub struct TokenKeys {
    encoding: EncodingKey,
    decoding: DecodingKey,
}

impl TokenKeys {
    pub fn new(secret: &str) -> Result<Self, jsonwebtoken::errors::Error> {
        Ok(Self {
            encoding: EncodingKey::from_secret(secret.as_bytes())?,
            decoding: DecodingKey::from_secret(secret.as_bytes())?,
        })
    }

    pub fn encode(&self, id: i64, audience: Audience) -> Result<String, jsonwebtoken::errors::Error> {
        let claims = Claims {
            id,
            exp: now() + TOKEN_TTL_SECS,
            aud: audience.as_str().to_owned(),
        };
        encode(&Header::new(Algorithm::HS256), &claims, &self.encoding)
    }

    /// 서명·만료·발급 대상을 검사하고 Claims 를 돌려준다. 실패하면 Err.
    pub fn decode(&self, token: &str, audience: Audience) -> Result<Claims, jsonwebtoken::errors::Error> {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.set_audience(&[audience.as_str()]);
        decode::<Claims>(token, &self.decoding, &validation).map(|data| data.claims)
    }
}

/// 키를 매번 만드는 버전. 테스트나 일회성 발급용.
pub fn encode_token(secret: &str, id: i64, audience: Audience) -> Result<String, jsonwebtoken::errors::Error> {
    TokenKeys::new(secret)?.encode(id, audience)
}

/// 키를 매번 만드는 버전. 테스트나 일회성 검증용.
pub fn decode_token(secret: &str, token: &str, audience: Audience) -> Result<Claims, jsonwebtoken::errors::Error> {
    TokenKeys::new(secret)?.decode(token, audience)
}

/// 토큰 쿠키. 유저/관리자 공통 설정 (HttpOnly, SameSite=Lax, 7일).
/// `secure` 면 HTTPS 에서만 전송된다 (dev 가 아닐 때 켠다).
pub fn token_cookie(name: &'static str, token: String, secure: bool) -> Cookie<'static> {
    Cookie::build((name, token))
        .path("/")
        .http_only(true)
        .secure(secure)
        .same_site(SameSite::Lax)
        .max_age(time::Duration::seconds(TOKEN_TTL_SECS as i64))
        .build()
}
