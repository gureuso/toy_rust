//! 관리자 로그인/회원가입/로그아웃 + 쿠키 인증

use crate::common::{
    activate_admin, admin_login, cookie_pair, get_page, location, post_form, test_admin_app,
};
use my_first_rust::router::admin::PREFIX;
use my_first_rust::shared::auth::{encode_token, Audience, ADMIN_TOKEN_COOKIE};

const PASSWORD: &str = "password123";

fn url(path: &str) -> String {
    format!("{PREFIX}{path}")
}

#[tokio::test]
async fn dashboard_redirects_to_signin_when_logged_out() {
    let (app, _db) = test_admin_app().await;
    let (status, headers, _) = get_page(&app, PREFIX, None).await;
    assert_eq!(status, 303);
    assert_eq!(location(&headers), url("/signin"));
}

#[tokio::test]
async fn signin_and_signup_pages_render() {
    let (app, _db) = test_admin_app().await;

    let (status, _, html) = get_page(&app, &url("/signin"), None).await;
    assert_eq!(status, 200);
    assert!(html.contains("<title>로그인 | Admin</title>"));
    assert!(html.contains(&format!(r#"action="{PREFIX}/signin" method="post""#)));
    assert!(html.contains("@tailwindcss/browser@4"));

    let (status, _, html) = get_page(&app, &url("/signup"), None).await;
    assert_eq!(status, 200);
    assert!(html.contains("<title>회원가입 | Admin</title>"));
    assert!(html.contains(&format!(r#"action="{PREFIX}/signup" method="post""#)));
}

#[tokio::test]
async fn signup_then_needs_approval() {
    let (app, _db) = test_admin_app().await;
    let fields = [("email", "admin@test.com"), ("password", PASSWORD)];

    // 가입 → 안내 문구와 함께 로그인 페이지로 (쿠키는 안 줌)
    let (status, headers, _) = post_form(&app, &url("/signup"), &fields, None).await;
    assert_eq!(status, 303);
    assert_eq!(location(&headers), url("/signin?signed_up=1"));
    assert!(cookie_pair(&headers, ADMIN_TOKEN_COOKIE).is_none());

    let (_, _, html) = get_page(&app, &url("/signin?signed_up=1"), None).await;
    assert!(html.contains("가입 신청이 완료됐습니다"));

    // 승인 전에는 로그인 불가
    let (status, headers, html) = post_form(&app, &url("/signin"), &fields, None).await;
    assert_eq!(status, 200);
    assert!(html.contains("승인되지 않은 계정입니다"));
    assert!(cookie_pair(&headers, ADMIN_TOKEN_COOKIE).is_none());
}

#[tokio::test]
async fn approved_admin_can_signin_and_see_dashboard() {
    let (app, db) = test_admin_app().await;
    let fields = [("email", "admin@test.com"), ("password", PASSWORD)];
    post_form(&app, &url("/signup"), &fields, None).await;
    activate_admin(&db, "admin@test.com").await;

    let (status, headers, _) = post_form(&app, &url("/signin"), &fields, None).await;
    assert_eq!(status, 303);
    assert_eq!(location(&headers), PREFIX);
    let set_cookie = headers["set-cookie"].to_str().unwrap();
    assert!(set_cookie.contains("HttpOnly") && set_cookie.contains("SameSite=Lax"), "{set_cookie}");

    let cookie = cookie_pair(&headers, ADMIN_TOKEN_COOKIE).unwrap();
    let (status, _, html) = get_page(&app, PREFIX, Some(&cookie)).await;
    assert_eq!(status, 200);
    assert!(html.contains("admin@test.com"), "상단바에 이메일");
    assert!(html.contains(&format!(r#"href="{PREFIX}/signout""#)));

    // 로그인 상태에서 로그인/가입 페이지는 대시보드로
    for path in ["/signin", "/signup"] {
        let (status, headers, _) = get_page(&app, &url(path), Some(&cookie)).await;
        assert_eq!((status, location(&headers)), (303, PREFIX), "{path}");
    }
}

#[tokio::test]
async fn wrong_password_and_unknown_email_show_same_error() {
    let (app, db) = test_admin_app().await;
    admin_login(&app, &db, "admin@test.com").await;

    let cases = [
        [("email", "admin@test.com"), ("password", "wrong-password")],
        [("email", "nobody@test.com"), ("password", PASSWORD)],
    ];
    for fields in cases {
        let (status, headers, html) = post_form(&app, &url("/signin"), &fields, None).await;
        assert_eq!(status, 200);
        assert!(html.contains("이메일 또는 비밀번호가 올바르지 않습니다."), "{html}");
        assert!(html.contains(&format!(r#"value="{}""#, fields[0].1)), "이메일 다시 채움");
        assert!(cookie_pair(&headers, ADMIN_TOKEN_COOKIE).is_none());
    }
}

#[tokio::test]
async fn signup_validation_errors() {
    let (app, db) = test_admin_app().await;
    admin_login(&app, &db, "admin@test.com").await;

    let cases = [
        ("admin@test.com", PASSWORD, "이미 가입한 이메일입니다."),
        ("new@test.com", "short", "비밀번호는 8자 이상이어야 합니다."),
        ("", PASSWORD, "이메일과 비밀번호를 입력하세요."),
    ];
    for (email, password, message) in cases {
        let fields = [("email", email), ("password", password)];
        let (status, _, html) = post_form(&app, &url("/signup"), &fields, None).await;
        assert_eq!(status, 200);
        assert!(html.contains(message), "{email}: {html}");
    }
}

#[tokio::test]
async fn signout_clears_cookie() {
    let (app, db) = test_admin_app().await;
    let cookie = admin_login(&app, &db, "admin@test.com").await;

    let (status, headers, _) = get_page(&app, &url("/signout"), Some(&cookie)).await;
    assert_eq!(status, 303);
    assert_eq!(location(&headers), url("/signin"));
    let set_cookie = headers["set-cookie"].to_str().unwrap();
    assert!(set_cookie.starts_with(&format!("{ADMIN_TOKEN_COOKIE}=;")), "{set_cookie}");
    assert!(set_cookie.contains("Max-Age=0"), "{set_cookie}");
}

#[tokio::test]
async fn non_admin_tokens_are_rejected() {
    let (app, db) = test_admin_app().await;
    admin_login(&app, &db, "admin@test.com").await; // admin id = 1

    // 같은 id 라도 유저 토큰은 관리자 쿠키로 못 쓴다
    let user_token = encode_token(crate::common::TEST_SECRET, 1, Audience::User).unwrap();
    let wrong_secret = encode_token("other-secret", 1, Audience::Admin).unwrap();

    for token in [user_token.as_str(), wrong_secret.as_str(), "garbage"] {
        let cookie = format!("{ADMIN_TOKEN_COOKIE}={token}");
        let (status, headers, _) = get_page(&app, PREFIX, Some(&cookie)).await;
        assert_eq!((status, location(&headers)), (303, url("/signin").as_str()), "{token}");
    }
}

#[tokio::test]
async fn created_at_is_stored_as_written() {
    use my_first_rust::schema::admin_user;
    use sea_orm::prelude::ChronoDateTime;
    use sea_orm::{ActiveModelTrait, EntityTrait, Set};

    let db = crate::common::test_db().await;
    let at = ChronoDateTime::parse_from_str("2026-12-14 00:00:00", "%Y-%m-%d %H:%M:%S").unwrap();

    let saved = admin_user::ActiveModel {
        email: Set("admin@test.com".into()),
        password: Set("hash".into()),
        is_active: Set(false),
        created_at: Set(at),
        ..Default::default()
    }
    .insert(&db)
    .await
    .unwrap();

    let found = admin_user::Entity::find_by_id(saved.id).one(&db).await.unwrap().unwrap();
    assert_eq!(found.created_at.to_string(), "2026-12-14 00:00:00");
}

#[tokio::test]
async fn deactivated_admin_is_logged_out() {
    use my_first_rust::schema::admin_user;
    use sea_orm::{ActiveModelTrait, EntityTrait, IntoActiveModel, Set};

    let (app, db) = test_admin_app().await;
    let cookie = admin_login(&app, &db, "admin@test.com").await;

    // 로그인 후 승인이 취소되면 쿠키가 있어도 대시보드에 못 들어간다
    let admin = admin_user::Entity::find_by_id(1).one(&db).await.unwrap().unwrap();
    let mut active = admin.into_active_model();
    active.is_active = Set(false);
    active.update(&db).await.unwrap();

    let (status, headers, _) = get_page(&app, PREFIX, Some(&cookie)).await;
    assert_eq!((status, location(&headers)), (303, url("/signin").as_str()));

    // 로그인 페이지도 다시 보인다 (대시보드로 튕기지 않음)
    let (status, _, _) = get_page(&app, &url("/signin"), Some(&cookie)).await;
    assert_eq!(status, 200);
}

#[tokio::test]
async fn deleted_admin_token_is_rejected() {
    let (app, _db) = test_admin_app().await;
    let token = encode_token(crate::common::TEST_SECRET, 42, Audience::Admin).unwrap();
    let cookie = format!("{ADMIN_TOKEN_COOKIE}={token}");
    let (status, headers, _) = get_page(&app, PREFIX, Some(&cookie)).await;
    assert_eq!((status, location(&headers)), (303, url("/signin").as_str()));
}
