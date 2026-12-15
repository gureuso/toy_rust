use serde_json::json;

use crate::common::{admin_login, get_page, send, test_admin_app};
use my_first_rust::router::admin::PREFIX;

#[tokio::test]
async fn admin_index_renders_layout() {
    let (app, db) = test_admin_app().await;
    let cookie = admin_login(&app, &db, "admin@test.com").await;
    let (status, headers, html) = get_page(&app, PREFIX, Some(&cookie)).await;

    assert_eq!(status, 200);
    assert!(headers["content-type"].to_str().unwrap().starts_with("text/html"));
    // 레이아웃
    assert!(html.contains("<title>대시보드 | Admin</title>"));
    assert!(html.contains("@tailwindcss/browser@4"));
    // 링크가 PREFIX 를 따라가는지
    assert!(html.contains(&format!(r#"href="{PREFIX}""#)));
    // 사이드바 (현재 메뉴 active)
    assert!(html.contains(r#"bg-blue-50 font-semibold text-blue-600">대시보드"#), "{html}");
    // 본문
    assert!(html.contains(r#"id="total-users" class="mt-1 text-3xl font-bold">0</div>"#), "{html}");
}

#[tokio::test]
async fn admin_index_shows_user_count() {
    let (app, db) = test_admin_app().await;
    let cookie = admin_login(&app, &db, "admin@test.com").await;
    // 같은 DB 를 쓰는 api 앱으로 유저 2명 가입
    let api = crate::common::api_app_with(db).await;
    crate::common::signup(&api, "a@test.com").await;
    crate::common::signup(&api, "b@test.com").await;

    let (_, _, html) = get_page(&app, PREFIX, Some(&cookie)).await;
    assert!(html.contains(r#"id="total-users" class="mt-1 text-3xl font-bold">2</div>"#), "{html}");
}

#[tokio::test]
async fn admin_ping() {
    let (app, _db) = test_admin_app().await;
    let (status, body) = send(&app, "GET", &format!("{PREFIX}/ping"), None).await;
    assert_eq!((status, body), (200, json!({"ping": "pong"})));
}

#[tokio::test]
async fn admin_does_not_serve_api_routes() {
    let (app, _db) = test_admin_app().await;
    let (status, body) = send(&app, "GET", "/api/users", None).await;
    assert_eq!((status, body["code"].as_i64()), (404, Some(40400)));
}
