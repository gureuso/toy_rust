use sea_orm::EntityTrait;
use serde_json::json;

use crate::common::{send, send_auth, send_full, send_with, signup, test_app, TEST_SECRET};
use my_first_rust::schema::user;
use my_first_rust::shared::auth::{decode_token, encode_token, Audience};
use my_first_rust::shared::password::verify_password;

#[tokio::test]
async fn create_user_returns_token_and_hashes_password() {
    let (app, db) = test_app().await;

    let (status, body) = send(
        &app,
        "POST",
        "/api/users",
        Some(json!({"email": "a@test.com", "password": "1234"})),
    )
    .await;
    assert_eq!(status, 201);

    // 응답은 {"token": "..."} 하나뿐이고, 토큰에는 만든 유저의 id 가 들어 있다
    assert_eq!(body.as_object().unwrap().len(), 1);
    let claims = decode_token(TEST_SECRET, body["token"].as_str().unwrap(), Audience::User).unwrap();

    // DB 에는 평문이 아니라 해시가 저장돼야 한다
    let saved = user::Entity::find_by_id(claims.id).one(&db).await.unwrap().unwrap();
    assert_eq!(saved.email, "a@test.com");
    let hashed = saved.password.unwrap();
    assert_ne!(hashed, "1234");
    assert!(verify_password(TEST_SECRET, "1234", &hashed));
}

#[tokio::test]
async fn duplicate_email_is_bad_request() {
    let (app, _db) = test_app().await;
    let payload = json!({"email": "a@test.com", "password": "1234"});

    send(&app, "POST", "/api/users", Some(payload.clone())).await;
    let (status, body) = send(&app, "POST", "/api/users", Some(payload)).await;

    assert_eq!(status, 400);
    assert_eq!(body["code"], 40000);
}

#[tokio::test]
async fn list_users_is_wrapped() {
    let (app, _db) = test_app().await;
    let token = signup(&app, "a@test.com").await;

    let (status, body) = send_auth(&app, "GET", "/api/users", None, &token).await;
    assert_eq!(status, 200);
    assert_eq!(body, json!({"users": [{"id": 1, "email": "a@test.com"}]}));
}

#[tokio::test]
async fn get_user() {
    let (app, _db) = test_app().await;
    let token = signup(&app, "a@test.com").await;

    let (status, body) = send_auth(&app, "GET", "/api/users/1", None, &token).await;
    assert_eq!(status, 200);
    assert_eq!(body["user"]["email"], "a@test.com");

    let (status, body) = send_auth(&app, "GET", "/api/users/99", None, &token).await;
    assert_eq!((status, body["code"].as_i64()), (404, Some(40400)));
}

#[tokio::test]
async fn invalid_requests_are_422() {
    let (app, _db) = test_app().await;
    let token = signup(&app, "a@test.com").await;

    let (status, body) = send_auth(&app, "GET", "/api/users/w", None, &token).await;
    assert_eq!((status, body["code"].as_i64()), (422, Some(42200)));

    let (status, body) = send(&app, "POST", "/api/users", Some(json!({"email": 1}))).await;
    assert_eq!((status, body["code"].as_i64()), (422, Some(42200)));
}

#[tokio::test]
async fn unknown_route_is_404() {
    let (app, _db) = test_app().await;
    let (status, body) = send(&app, "GET", "/nope", None).await;
    assert_eq!((status, body["code"].as_i64()), (404, Some(40400)));
}

#[tokio::test]
async fn create_user_sets_token_cookie() {
    let (app, _db) = test_app().await;

    let (status, headers, body) = send_full(
        &app,
        "POST",
        "/api/users",
        Some(json!({"email": "a@test.com", "password": "1234"})),
    )
    .await;
    assert_eq!(status, 201);

    let cookie = headers.get("set-cookie").unwrap().to_str().unwrap();
    let token = body["token"].as_str().unwrap();
    assert!(cookie.starts_with(&format!("x-access-token={token}")), "{cookie}");
    assert!(cookie.contains("HttpOnly"));
    assert!(cookie.contains("Path=/"));
    assert!(cookie.contains("SameSite=Lax"));
    assert!(cookie.contains("Max-Age=604800"));
}

#[tokio::test]
async fn failed_create_sets_no_cookie() {
    let (app, _db) = test_app().await;
    let (status, headers, _) =
        send_full(&app, "POST", "/api/users", Some(json!({"email": "", "password": "1234"}))).await;
    assert_eq!(status, 400);
    assert!(headers.get("set-cookie").is_none());
}

// ---- 인증 (CurrentUser) ----

#[tokio::test]
async fn protected_routes_need_token() {
    let (app, _db) = test_app().await;
    signup(&app, "a@test.com").await;

    for uri in ["/api/users", "/api/users/1", "/api/users/w"] {
        let (status, body) = send(&app, "GET", uri, None).await;
        assert_eq!((status, body["code"].as_i64()), (403, Some(40300)), "{uri}");
    }
}

#[tokio::test]
async fn token_in_cookie_works() {
    let (app, _db) = test_app().await;
    let token = signup(&app, "a@test.com").await;

    let cookie = format!("x-access-token={token}");
    let (status, _, body) =
        send_with(&app, "GET", "/api/users/1", None, &[("cookie", &cookie)]).await;
    assert_eq!(status, 200);
    assert_eq!(body["user"]["id"], 1);
}

#[tokio::test]
async fn invalid_tokens_are_403() {
    let (app, _db) = test_app().await;
    signup(&app, "a@test.com").await;

    let wrong_secret = encode_token("other-secret", 1, Audience::User).unwrap();
    let missing_user = encode_token(TEST_SECRET, 999, Audience::User).unwrap();
    // 관리자 토큰은 유저 API 에서 통하지 않는다 (id 가 같아도)
    let admin_token = encode_token(TEST_SECRET, 1, Audience::Admin).unwrap();

    for token in ["garbage", &wrong_secret, &missing_user, &admin_token] {
        let (status, body) = send_auth(&app, "GET", "/api/users", None, token).await;
        assert_eq!((status, body["code"].as_i64()), (403, Some(40300)), "{token}");
    }
}

#[tokio::test]
async fn create_user_needs_no_token() {
    let (app, _db) = test_app().await;
    let (status, _) =
        send(&app, "POST", "/api/users", Some(json!({"email": "a@test.com", "password": "1234"}))).await;
    assert_eq!(status, 201);
}

#[tokio::test]
async fn empty_password_is_bad_request() {
    let (app, _db) = test_app().await;
    for password in ["", "   "] {
        let (status, headers, body) =
            send_full(&app, "POST", "/api/users", Some(json!({"email": "a@test.com", "password": password}))).await;
        assert_eq!((status, body["code"].as_i64()), (400, Some(40000)), "{password:?}");
        assert!(headers.get("set-cookie").is_none());
    }
}

#[tokio::test]
async fn email_is_trimmed() {
    let (app, db) = test_app().await;
    let (status, _) =
        send(&app, "POST", "/api/users", Some(json!({"email": "  a@test.com ", "password": "1234"}))).await;
    assert_eq!(status, 201);
    let saved = user::Entity::find_by_id(1).one(&db).await.unwrap().unwrap();
    assert_eq!(saved.email, "a@test.com");

    // 공백만 다른 같은 이메일은 중복
    let (status, _) =
        send(&app, "POST", "/api/users", Some(json!({"email": "a@test.com", "password": "1234"}))).await;
    assert_eq!(status, 400);
}

#[tokio::test]
async fn cookie_takes_priority_over_header() {
    let (app, _db) = test_app().await;
    let token = signup(&app, "a@test.com").await;

    // 쿠키가 맞으면 헤더가 틀려도 통과
    let cookie = format!("x-access-token={token}");
    let (status, _, _) = send_with(
        &app, "GET", "/api/users", None,
        &[("cookie", &cookie), ("x-access-token", "garbage")],
    ).await;
    assert_eq!(status, 200);

    // 쿠키가 틀리면 헤더가 맞아도 거부
    let (status, _, _) = send_with(
        &app, "GET", "/api/users", None,
        &[("cookie", "x-access-token=garbage"), ("x-access-token", &token)],
    ).await;
    assert_eq!(status, 403);
}

#[tokio::test]
async fn error_body_shape() {
    let (app, _db) = test_app().await;
    let (_, body) = send(&app, "GET", "/nope", None).await;
    let obj = body.as_object().unwrap();
    let mut keys: Vec<_> = obj.keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(keys, ["code", "message", "status_code"]);
    assert_eq!(body["status_code"], 404);
    assert!(body["message"].is_string());
}
