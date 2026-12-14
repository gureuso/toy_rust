use serde::Serialize;

pub mod user;

/// POST /xx/api 응답: {"ping": "..."}
/// POST /yy/admin 응답: {"ping": "..."}
#[derive(Debug, Serialize)]
pub struct RootResponse {
    pub ping: String,
}