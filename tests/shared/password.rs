use my_first_rust::shared::password::{hash_password, verify_password};

#[test]
fn hash_and_verify() {
    let hashed = hash_password("secret", "1234");
    assert_eq!(hashed.len(), 64);
    assert!(verify_password("secret", "1234", &hashed));
    assert!(!verify_password("secret", "12345", &hashed));
    assert!(!verify_password("other-secret", "1234", &hashed));
}

#[test]
fn known_vector() {
    // RFC 4231 테스트 케이스 2
    assert_eq!(
        hash_password("Jefe", "what do ya want for nothing?"),
        "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
    );
}

#[test]
fn invalid_hash_is_rejected() {
    assert!(!verify_password("secret", "1234", "not-hex"));
}
