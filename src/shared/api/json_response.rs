use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

/// JSON ответ
pub enum JsonResponse<T: Serialize> {
    Ok(T),
    Created(T),
    BadRequest(T),
    Unauthorized(T),
    Forbidden(T),
    NotFound(T),
    InternalServerError(T),
}

impl<T: Serialize> IntoResponse for JsonResponse<T> {
    fn into_response(self) -> Response {
        match self {
            Self::Ok(payload) => (StatusCode::OK, Json(payload)),
            Self::Created(payload) => (StatusCode::CREATED, Json(payload)),
            Self::BadRequest(payload) => (StatusCode::BAD_REQUEST, Json(payload)),
            Self::Unauthorized(payload) => (StatusCode::UNAUTHORIZED, Json(payload)),
            Self::Forbidden(payload) => (StatusCode::FORBIDDEN, Json(payload)),
            Self::NotFound(payload) => (StatusCode::NOT_FOUND, Json(payload)),
            Self::InternalServerError(payload) => (StatusCode::INTERNAL_SERVER_ERROR, Json(payload)),
        }
        .into_response()
    }
}
