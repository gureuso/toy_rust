mod common;

use common::{send, test_admin_app};

#[tokio::test]
async fn admin_index() {
    let (app, _db) = test_admin_app().await;
    let (status, _) = send(&app, "GET", "/admin", None).await;
    assert_eq!(status, 200);
}

#[tokio::test]
async fn admin_does_not_serve_api_routes() {
    let (app, _db) = test_admin_app().await;
    let (status, body) = send(&app, "GET", "/api/users", None).await;
    assert_eq!((status, body["code"].as_i64()), (404, Some(40400)));
}
