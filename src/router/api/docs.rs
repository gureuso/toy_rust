//! API 문서 (Python FastAPI 의 /docs, /openapi.json)
//!
//! 핸들러에 `#[utoipa::path]` 를 붙이고 아래 `paths(...)` 에 등록하면 문서에 나온다.

use std::sync::Arc;

use axum::{middleware, Router};
use utoipa::openapi::security::{ApiKey, ApiKeyValue, SecurityScheme};
use utoipa::{Modify, OpenApi};
use utoipa_swagger_ui::SwaggerUi;

use crate::shared::auth::TOKEN_COOKIE;
use crate::shared::basic_auth::{require_basic_auth, BasicCredentials};
use crate::shared::state::AppState;

#[derive(OpenApi)]
#[openapi(
    info(title = "TOY RUST API", description = "유저 API. 인증이 필요한 API 는 `x-access-token` 쿠키나 헤더로 JWT 를 보낸다."),
    paths(
        crate::router::ping,
        super::user::list_users,
        super::user::get_user,
        super::user::create_user,
    ),
    modifiers(&TokenAuth),
    tags(
        (name = "index", description = "상태 확인"),
        (name = "users", description = "유저"),
    ),
)]
pub struct ApiDoc;

/// Swagger 의 Authorize 버튼: `x-access-token` 헤더로 토큰을 보낸다.
/// (브라우저 Swagger 에서는 쿠키를 직접 넣을 수 없어서 헤더 방식으로 등록)
struct TokenAuth;

impl Modify for TokenAuth {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "token",
            SecurityScheme::ApiKey(ApiKey::Header(ApiKeyValue::new(TOKEN_COOKIE))),
        );
    }
}

/// Swagger UI 주소
pub const DOCS_PATH: &str = "/AAA";
/// OpenAPI 스펙 JSON 주소
pub const OPENAPI_PATH: &str = "/AAA.json";

/// GET DOCS_PATH (Swagger UI), GET OPENAPI_PATH. 둘 다 Basic 인증이 필요하다.
pub fn router(credentials: Arc<BasicCredentials>) -> Router<AppState> {
    let swagger: Router<AppState> = SwaggerUi::new(DOCS_PATH).url(OPENAPI_PATH, ApiDoc::openapi()).into();
    swagger.layer(middleware::from_fn_with_state(credentials, require_basic_auth))
}
