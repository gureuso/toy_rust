//! 비밀번호 해시: HMAC-SHA256(key = .env 의 SECRET) → 16진수 64자

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

fn mac(secret: &str, password: &str) -> HmacSha256 {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC 은 모든 길이의 키를 받는다");
    mac.update(password.as_bytes());
    mac
}

/// 평문 비밀번호 → 저장용 해시
pub fn hash_password(secret: &str, password: &str) -> String {
    hex::encode(mac(secret, password).finalize().into_bytes())
}

/// 로그인 시 비교. 상수 시간 비교라 타이밍 공격에 안전하다.
pub fn verify_password(secret: &str, password: &str, hashed: &str) -> bool {
    match hex::decode(hashed) {
        Ok(expected) => mac(secret, password).verify_slice(&expected).is_ok(),
        Err(_) => false,
    }
}
