//! Swagger UI (DOCS_PATH), OpenAPI 스펙 (OPENAPI_PATH) + Basic 인증

use axum::Router;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::Value;

use crate::common::{
    send_with, test_app, test_config, test_db, TEST_DOCS_PASSWORD, TEST_DOCS_USERNAME,
};
use my_first_rust::router::api::{create_app, DOCS_PATH, OPENAPI_PATH};
use my_first_rust::shared::state::AppState;

fn basic(username: &str, password: &str) -> String {
    format!("Basic {}", STANDARD.encode(format!("{username}:{password}")))
}

/// 올바른 계정으로 GET
async fn get_docs(app: &Router, uri: &str) -> (u16, axum::http::HeaderMap, Value) {
    let auth = basic(TEST_DOCS_USERNAME, TEST_DOCS_PASSWORD);
    send_with(app, "GET", uri, None, &[("authorization", &auth)]).await
}

#[tokio::test]
async fn docs_need_basic_auth() {
    let (app, _db) = test_app().await;
    let docs_page = format!("{DOCS_PATH}/");
    let wrong_user = basic("nope", TEST_DOCS_PASSWORD);
    let wrong_pass = basic(TEST_DOCS_USERNAME, "nope");

    for uri in [OPENAPI_PATH, DOCS_PATH, docs_page.as_str()] {
        for headers in [
            vec![],
            vec![("authorization", wrong_user.as_str())],
            vec![("authorization", wrong_pass.as_str())],
            vec![("authorization", "Basic !!!")],
            vec![("authorization", "Bearer abc")],
        ] {
            let (status, res_headers, _) = send_with(&app, "GET", uri, None, &headers).await;
            assert_eq!(status, 401, "{uri} {headers:?}");
            // 브라우저가 로그인 창을 띄우도록
            let challenge = res_headers["www-authenticate"].to_str().unwrap();
            assert!(challenge.starts_with("Basic "), "{challenge}");
        }
    }
}

#[tokio::test]
async fn docs_disabled_without_credentials() {
    let mut config = test_config();
    config.docs_password = None;
    let app = create_app(AppState::new(test_db().await, &config));

    let (status, _, body) = get_docs(&app, OPENAPI_PATH).await;
    assert_eq!((status, body["code"].as_i64()), (404, Some(40400)));
}

#[tokio::test]
async fn basic_auth_does_not_affect_api() {
    // 문서 인증은 문서에만: 일반 API 는 Basic 없이 그대로
    let (app, _db) = test_app().await;
    let (status, _, body) = send_with(&app, "GET", "/api/ping", None, &[]).await;
    assert_eq!((status, body["ping"].as_str()), (200, Some("pong")));
}

#[tokio::test]
async fn openapi_json_lists_all_routes() {
    let (app, _db) = test_app().await;
    let (status, _, spec) = get_docs(&app, OPENAPI_PATH).await;
    assert_eq!(status, 200);

    let paths = spec["paths"].as_object().unwrap();
    let mut keys: Vec<_> = paths.keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(keys, ["/api/ping", "/api/users", "/api/users/{id}"]);
    assert!(paths["/api/users"]["get"].is_object());
    assert!(paths["/api/users"]["post"].is_object());

    // 인증 방식: x-access-token 헤더
    let scheme = &spec["components"]["securitySchemes"]["token"];
    assert_eq!((scheme["in"].as_str(), scheme["name"].as_str()), (Some("header"), Some("x-access-token")));
    // 가입은 인증 불필요, 목록은 필요
    assert!(paths["/api/users"]["post"].get("security").is_none());
    assert!(paths["/api/users"]["get"]["security"].is_array());
}

#[tokio::test]
async fn password_is_not_in_user_schema() {
    let (app, _db) = test_app().await;
    let (_, _, spec) = get_docs(&app, OPENAPI_PATH).await;
    let user = &spec["components"]["schemas"]["User"]["properties"];
    assert!(user["email"].is_object());
    assert!(user.get("password").is_none(), "{user}");
}

#[tokio::test]
async fn swagger_ui_is_served() {
    let (app, _db) = test_app().await;
    let (status, headers, _) = get_docs(&app, &format!("{DOCS_PATH}/")).await;
    assert_eq!(status, 200);
    let content_type = headers["content-type"].to_str().unwrap();
    assert!(content_type.starts_with("text/html"), "{content_type}");

    // 슬래시 없이 들어와도 DOCS_PATH/ 로 보내준다
    let (status, headers, _) = get_docs(&app, DOCS_PATH).await;
    assert!((300..400).contains(&status), "{status}");
    assert_eq!(headers["location"], format!("{DOCS_PATH}/").as_str());
}
