//! Swagger UI (DOCS_PATH), OpenAPI 스펙 (OPENAPI_PATH)

use crate::common::{send, send_full, test_app};
use my_first_rust::router::api::{DOCS_PATH, OPENAPI_PATH};

#[tokio::test]
async fn openapi_json_lists_all_routes() {
    let (app, _db) = test_app().await;
    let (status, spec) = send(&app, "GET", OPENAPI_PATH, None).await;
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
    let (_, spec) = send(&app, "GET", OPENAPI_PATH, None).await;
    let user = &spec["components"]["schemas"]["User"]["properties"];
    assert!(user["email"].is_object());
    assert!(user.get("password").is_none(), "{user}");
}

#[tokio::test]
async fn swagger_ui_is_served() {
    let (app, _db) = test_app().await;
    let (status, headers, _) = send_full(&app, "GET", &format!("{DOCS_PATH}/"), None).await;
    assert_eq!(status, 200);
    let content_type = headers["content-type"].to_str().unwrap();
    assert!(content_type.starts_with("text/html"), "{content_type}");

    // 슬래시 없이 들어와도 DOCS_PATH/ 로 보내준다
    let (status, headers, _) = send_full(&app, "GET", DOCS_PATH, None).await;
    assert!((300..400).contains(&status), "{status}");
    assert_eq!(headers["location"], format!("{DOCS_PATH}/").as_str());
}
