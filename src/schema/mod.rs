use serde::Serialize;
use utoipa::ToSchema;

pub mod admin_user;
pub mod user;

/// GET /api/ping, GET {admin PREFIX}/ping 응답: {"ping": "pong"}
#[derive(Debug, Serialize, ToSchema)]
pub struct RootResponse {
    #[schema(example = "pong")]
    pub ping: &'static str,
}