//! JWT 발급/검증 (Python: service/admin_auth.py `_encode_token`, shared/dependencies.py `jwt.decode`)
//! HS256, 키는 .env 의 SECRET.

use std::time::{SystemTime, UNIX_EPOCH};

use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

/// 토큰 유효 기간: 7일
pub const TOKEN_TTL_SECS: u64 = 60 * 60 * 24 * 7;

/// 유저 토큰을 담는 쿠키 이름 (Python: request.cookies.get('x-access-token'))
pub const TOKEN_COOKIE: &str = "x-access-token";

/// 관리자 토큰을 담는 쿠키 이름 (Python: request.cookies.get('admin_token'))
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

pub fn encode_token(
    secret: &str,
    id: i64,
    audience: Audience,
) -> Result<String, jsonwebtoken::errors::Error> {
    let claims = Claims {
        id,
        exp: now() + TOKEN_TTL_SECS,
        aud: audience.as_str().to_owned(),
    };
    let key = EncodingKey::from_secret(secret.as_bytes())?;
    encode(&Header::new(Algorithm::HS256), &claims, &key)
}

/// 서명·만료·발급 대상을 검사하고 Claims 를 돌려준다. 실패하면 Err.
pub fn decode_token(
    secret: &str,
    token: &str,
    audience: Audience,
) -> Result<Claims, jsonwebtoken::errors::Error> {
    let key = DecodingKey::from_secret(secret.as_bytes())?;
    let mut validation = Validation::new(Algorithm::HS256);
    validation.set_audience(&[audience.as_str()]);
    decode::<Claims>(token, &key, &validation).map(|data| data.claims)
}
