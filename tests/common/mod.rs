//! 테스트 공통 준비 코드 (Python: tests/conftest.py)

// tests/ 의 파일마다 이 모듈을 따로 컴파일해서, 그 파일이 안 쓰는 함수는 경고가 난다
#![allow(dead_code)]

use axum::{
    body::Body,
    http::{HeaderMap, Request},
    Router,
};
use migration::{Migrator, MigratorTrait};
use sea_orm::{ConnectOptions, Database, DatabaseConnection};
use serde_json::Value;
use tower::ServiceExt;

use my_first_rust::router;
use my_first_rust::shared::config::Config;
use my_first_rust::shared::state::AppState;

pub const TEST_SECRET: &str = "test-secret";
pub const TEST_DOCS_USERNAME: &str = "docs";
pub const TEST_DOCS_PASSWORD: &str = "docs-pass";

/// 테스트마다 새 SQLite 메모리 DB + 마이그레이션 적용. 운영 DB 는 건드리지 않는다.
pub async fn test_db() -> DatabaseConnection {
    let mut opt = ConnectOptions::new("sqlite::memory:");
    // 메모리 DB 는 연결마다 따로 생기므로 연결 1개로 고정
    opt.max_connections(1).sqlx_logging(false);
    let db = Database::connect(opt).await.unwrap();
    Migrator::up(&db, None).await.unwrap();
    db
}

pub fn test_config() -> Config {
    Config {
        app_mode: "test".to_string(),
        app_host: "127.0.0.1".to_string(),
        api_port: 0,
        admin_port: 0,
        database_url: "sqlite::memory:".to_string(),
        secret: TEST_SECRET.to_string(),
        docs_username: Some(TEST_DOCS_USERNAME.to_string()),
        docs_password: Some(TEST_DOCS_PASSWORD.to_string()),
    }
}

/// api 앱 + 그 앱이 쓰는 DB
pub async fn test_app() -> (Router, DatabaseConnection) {
    let db = test_db().await;
    (api_app_with(db.clone()).await, db)
}

/// 이미 있는 DB 로 api 앱을 만든다. (admin 테스트에서 데이터 준비용)
pub async fn api_app_with(db: DatabaseConnection) -> Router {
    router::api::create_app(AppState::new(db, &test_config()))
}

/// admin 앱 + 그 앱이 쓰는 DB
pub async fn test_admin_app() -> (Router, DatabaseConnection) {
    let db = test_db().await;
    let app = router::admin::create_app(AppState::new(db.clone(), &test_config()));
    (app, db)
}

/// 서버를 띄우지 않고 요청 하나를 보낸다. (상태코드, JSON 바디)
pub async fn send(app: &Router, method: &str, uri: &str, body: Option<Value>) -> (u16, Value) {
    let (status, _headers, json) = send_full(app, method, uri, body).await;
    (status, json)
}

/// `send` + 응답 헤더 (쿠키 확인용)
pub async fn send_full(
    app: &Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
) -> (u16, HeaderMap, Value) {
    send_with(app, method, uri, body, &[]).await
}

/// 요청 헤더까지 지정해서 보낸다. 예: `&[("x-access-token", &token)]`
pub async fn send_with(
    app: &Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
    headers: &[(&str, &str)],
) -> (u16, HeaderMap, Value) {
    let mut req = Request::builder().method(method).uri(uri);
    for (name, value) in headers {
        req = req.header(*name, *value);
    }
    let body = match body {
        Some(json) => {
            req = req.header("content-type", "application/json");
            Body::from(json.to_string())
        }
        None => Body::empty(),
    };
    let res = app.clone().oneshot(req.body(body).unwrap()).await.unwrap();
    let status = res.status().as_u16();
    let headers = res.headers().clone();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX).await.unwrap();
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, headers, json)
}

/// 토큰을 `x-access-token` 헤더로 실어 보낸다.
pub async fn send_auth(
    app: &Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
    token: &str,
) -> (u16, Value) {
    let (status, _headers, json) =
        send_with(app, method, uri, body, &[("x-access-token", token)]).await;
    (status, json)
}

/// 가입하고 토큰을 돌려준다.
pub async fn signup(app: &Router, email: &str) -> String {
    let (status, body) = send(
        app,
        "POST",
        "/api/users",
        Some(serde_json::json!({"email": email, "password": "1234"})),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    body["token"].as_str().unwrap().to_owned()
}

// ---- 관리자 페이지 (HTML 폼 + 쿠키) ----

/// 쿠키를 실어 GET. (상태코드, 헤더, 바디 문자열)
pub async fn get_page(app: &Router, uri: &str, cookie: Option<&str>) -> (u16, HeaderMap, String) {
    let mut req = Request::builder().uri(uri);
    if let Some(cookie) = cookie {
        req = req.header("cookie", cookie);
    }
    read_text(app, req.body(Body::empty()).unwrap()).await
}

/// HTML 폼 POST (application/x-www-form-urlencoded)
pub async fn post_form(
    app: &Router,
    uri: &str,
    fields: &[(&str, &str)],
    cookie: Option<&str>,
) -> (u16, HeaderMap, String) {
    let mut req = Request::builder()
        .method("POST")
        .uri(uri)
        .header("content-type", "application/x-www-form-urlencoded");
    if let Some(cookie) = cookie {
        req = req.header("cookie", cookie);
    }
    let body = serde_urlencoded::to_string(fields).unwrap();
    read_text(app, req.body(Body::from(body)).unwrap()).await
}

async fn read_text(app: &Router, req: Request<Body>) -> (u16, HeaderMap, String) {
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status().as_u16();
    let headers = res.headers().clone();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX).await.unwrap();
    (status, headers, String::from_utf8(bytes.to_vec()).unwrap())
}

/// 응답의 Location 헤더
pub fn location(headers: &HeaderMap) -> &str {
    headers["location"].to_str().unwrap()
}

/// set-cookie 에서 `name=value` 부분만 (다음 요청의 cookie 헤더로 쓴다)
pub fn cookie_pair(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get_all("set-cookie")
        .iter()
        .filter_map(|v| v.to_str().ok())
        .find(|v| v.starts_with(&format!("{name}=")))
        .map(|v| v.split(';').next().unwrap().to_owned())
}

/// DB 에서 관리자 승인 (is_active = true)
pub async fn activate_admin(db: &DatabaseConnection, email: &str) {
    use my_first_rust::schema::admin_user;
    use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, IntoActiveModel, QueryFilter, Set};

    let admin = admin_user::Entity::find()
        .filter(admin_user::Column::Email.eq(email))
        .one(db)
        .await
        .unwrap()
        .expect("가입된 관리자가 없음");
    let mut active = admin.into_active_model();
    active.is_active = Set(true);
    active.update(db).await.unwrap();
}

/// 가입 → 승인 → 로그인 후 `<ADMIN_TOKEN_COOKIE>=...` 쿠키를 돌려준다.
pub async fn admin_login(app: &Router, db: &DatabaseConnection, email: &str) -> String {
    use my_first_rust::router::admin::PREFIX;

    let fields = [("email", email), ("password", "password123")];
    post_form(app, &format!("{PREFIX}/signup"), &fields, None).await;
    activate_admin(db, email).await;
    let (status, headers, body) = post_form(app, &format!("{PREFIX}/signin"), &fields, None).await;
    assert_eq!(status, 303, "{body}");
    let name = my_first_rust::shared::auth::ADMIN_TOKEN_COOKIE;
    cookie_pair(&headers, name).unwrap_or_else(|| panic!("{name} 쿠키 없음"))
}
