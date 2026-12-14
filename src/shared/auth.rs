//! JWT 발급/검증 (Python: service/admin_auth.py `_encode_token`, shared/dependencies.py `jwt.decode`)
//! HS256, 키는 .env 의 SECRET.

use std::time::{SystemTime, UNIX_EPOCH};

use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

/// 토큰 유효 기간: 7일
pub const TOKEN_TTL_SECS: u64 = 60 * 60 * 24 * 7;

/// 토큰을 담는 쿠키 이름 (Python: request.cookies.get('x-access-token'))
pub const TOKEN_COOKIE: &str = "x-access-token";

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    /// 유저 id (Python 토큰과 같은 키 이름)
    pub id: i64,
    /// 만료 시각 (unix 초)
    pub exp: u64,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("시스템 시간이 1970년 이전")
        .as_secs()
}

pub fn encode_token(secret: &str, user_id: i64) -> Result<String, jsonwebtoken::errors::Error> {
    let claims = Claims {
        id: user_id,
        exp: now() + TOKEN_TTL_SECS,
    };
    let key = EncodingKey::from_secret(secret.as_bytes())?;
    encode(&Header::new(Algorithm::HS256), &claims, &key)
}

/// 서명·만료를 검사하고 Claims 를 돌려준다. 실패하면 Err.
pub fn decode_token(secret: &str, token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
    let key = DecodingKey::from_secret(secret.as_bytes())?;
    decode::<Claims>(token, &key, &Validation::new(Algorithm::HS256)).map(|data| data.claims)
}
