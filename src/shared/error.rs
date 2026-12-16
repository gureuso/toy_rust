use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use sea_orm::DbErr;
use serde::Serialize;
use utoipa::ToSchema;

/// 공통 에러 (Python: shared/exceptions.py + exception_handler)
#[derive(Debug)]
pub enum AppError {
    BadRequest,
    PermissionDenied,
    NotFound,
    InvalidRequest,
    Internal,
}

/// 모든 에러 응답 바디 (API 문서용으로 공개)
#[derive(Serialize, ToSchema)]
#[schema(as = Error)]
pub struct ErrorBody {
    #[schema(example = 403)]
    pub status_code: u16,
    /// 40000 / 40300 / 40400 / 42200 / 50000
    #[schema(example = 40300)]
    pub code: u32,
    #[schema(example = "Forbidden")]
    pub message: &'static str,
}

impl AppError {
    fn parts(&self) -> (StatusCode, u32, &'static str) {
        match self {
            AppError::BadRequest => (StatusCode::BAD_REQUEST, 40000, "Bad Request"),
            AppError::PermissionDenied => (StatusCode::FORBIDDEN, 40300, "Forbidden"),
            AppError::NotFound => (StatusCode::NOT_FOUND, 40400, "Not Found"),
            AppError::InvalidRequest => (StatusCode::UNPROCESSABLE_ENTITY, 42200, "Invalid Request"),
            AppError::Internal => (
                StatusCode::INTERNAL_SERVER_ERROR,
                50000,
                "Internal Server Error",
            ),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message) = self.parts();
        (status, Json(ErrorBody { status_code: status.as_u16(), code, message })).into_response()
    }
}

/// DB 에러는 로그를 남기고 500 으로 응답한다. (`?` 로 자동 변환)
impl From<DbErr> for AppError {
    fn from(err: DbErr) -> Self {
        tracing::error!("database error: {err}");
        AppError::Internal
    }
}

/// JWT 발급/키 생성 실패는 서버 문제라 500 으로 응답한다.
impl From<jsonwebtoken::errors::Error> for AppError {
    fn from(err: jsonwebtoken::errors::Error) -> Self {
        tracing::error!("jwt error: {err}");
        AppError::Internal
    }
}

/// 템플릿 렌더링 실패는 로그를 남기고 500 으로 응답한다.
impl From<askama::Error> for AppError {
    fn from(err: askama::Error) -> Self {
        tracing::error!("template error: {err}");
        AppError::Internal
    }
}
