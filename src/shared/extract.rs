//! axum 기본 추출기를 감싸서, 실패하면 공통 에러(AppError::InvalidRequest)로 응답한다.
//! (Python: RequestValidationError → 422 / 42200)

use axum::{
    extract::{FromRequest, FromRequestParts, Request},
    http::request::Parts,
    response::{IntoResponse, Response},
};
use serde::{de::DeserializeOwned, Serialize};

use crate::shared::error::AppError;

/// URL 경로 파라미터. `/api/users/w` 처럼 타입이 안 맞으면 422.
pub struct Path<T>(pub T);

impl<S, T> FromRequestParts<S> for Path<T>
where
    T: DeserializeOwned + Send,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        axum::extract::Path::<T>::from_request_parts(parts, state)
            .await
            .map(|axum::extract::Path(value)| Path(value))
            .map_err(|err| {
                tracing::warn!("invalid path: {err}");
                AppError::InvalidRequest
            })
    }
}

/// JSON 요청 바디 / 응답. 바디가 잘못되면 422.
pub struct Json<T>(pub T);

impl<S, T> FromRequest<S> for Json<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        axum::Json::<T>::from_request(req, state)
            .await
            .map(|axum::Json(value)| Json(value))
            .map_err(|err| {
                tracing::warn!("invalid json body: {err}");
                AppError::InvalidRequest
            })
    }
}

impl<T: Serialize> IntoResponse for Json<T> {
    fn into_response(self) -> Response {
        axum::Json(self.0).into_response()
    }
}
