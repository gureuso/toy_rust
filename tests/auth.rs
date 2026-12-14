use my_first_rust::shared::auth::{decode_token, encode_token, TOKEN_TTL_SECS};
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn encode_then_decode() {
    let token = encode_token("secret", 42).unwrap();
    let claims = decode_token("secret", &token).unwrap();
    assert_eq!(claims.id, 42);

    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    assert!(claims.exp > now && claims.exp <= now + TOKEN_TTL_SECS);
}

#[test]
fn wrong_secret_is_rejected() {
    let token = encode_token("secret", 42).unwrap();
    assert!(decode_token("other-secret", &token).is_err());
}

#[test]
fn garbage_token_is_rejected() {
    assert!(decode_token("secret", "a.b.c").is_err());
}
