use my_first_rust::shared::auth::{decode_token, encode_token, Audience, TOKEN_TTL_SECS};
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn encode_then_decode() {
    let token = encode_token("secret", 42, Audience::User).unwrap();
    let claims = decode_token("secret", &token, Audience::User).unwrap();
    assert_eq!(claims.id, 42);
    assert_eq!(claims.aud, "user");

    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    assert!(claims.exp > now && claims.exp <= now + TOKEN_TTL_SECS);
}

#[test]
fn wrong_secret_is_rejected() {
    let token = encode_token("secret", 42, Audience::User).unwrap();
    assert!(decode_token("other-secret", &token, Audience::User).is_err());
}

#[test]
fn wrong_audience_is_rejected() {
    let user_token = encode_token("secret", 1, Audience::User).unwrap();
    let admin_token = encode_token("secret", 1, Audience::Admin).unwrap();
    assert!(decode_token("secret", &user_token, Audience::Admin).is_err());
    assert!(decode_token("secret", &admin_token, Audience::User).is_err());
}

#[test]
fn garbage_token_is_rejected() {
    assert!(decode_token("secret", "a.b.c", Audience::User).is_err());
}

#[test]
fn token_cookie_secure_flag() {
    use my_first_rust::shared::auth::{token_cookie, TOKEN_COOKIE};

    let dev = token_cookie(TOKEN_COOKIE, "t".into(), false).to_string();
    assert!(dev.starts_with("x-access-token=t"), "{dev}");
    assert!(dev.contains("HttpOnly") && dev.contains("SameSite=Lax") && dev.contains("Max-Age=604800"), "{dev}");
    assert!(!dev.contains("Secure"), "{dev}");

    let prod = token_cookie(TOKEN_COOKIE, "t".into(), true).to_string();
    assert!(prod.contains("Secure"), "{prod}");
}

#[test]
fn token_keys_roundtrip() {
    use my_first_rust::shared::auth::TokenKeys;

    let keys = TokenKeys::new("s").unwrap();
    let token = keys.encode(7, Audience::Admin).unwrap();
    assert_eq!(keys.decode(&token, Audience::Admin).unwrap().id, 7);
    assert!(keys.decode(&token, Audience::User).is_err());
    // 자유 함수와 같은 키
    assert_eq!(decode_token("s", &token, Audience::Admin).unwrap().id, 7);
}
