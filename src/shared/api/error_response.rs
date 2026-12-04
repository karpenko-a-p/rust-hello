use axum::{
    Json,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use serde::Serialize;

/// DTO обертка для ошибки (технической/логической)
pub struct ErrorResponse(pub Response);

impl From<anyhow::Error> for ErrorResponse {
    fn from(e: anyhow::Error) -> Self {
        // Логирование технической ошибки
        tracing::error!(error = ?e, "Внутренняя ошибка сервера");
        Self(StatusCode::INTERNAL_SERVER_ERROR.into_response())
    }
}

impl IntoResponse for ErrorResponse {
    fn into_response(self) -> Response {
        // Возвращаем уже сформированный response
        self.0
    }
}

impl From<StatusCode> for ErrorResponse {
    fn from(value: StatusCode) -> Self {
        Self(value.into_response())
    }
}

impl<T: Serialize> From<(StatusCode, Json<T>)> for ErrorResponse {
    fn from(value: (StatusCode, Json<T>)) -> Self {
        Self(value.into_response())
    }
}

impl<T: Serialize> From<(StatusCode, HeaderMap, Json<T>)> for ErrorResponse {
    fn from(value: (StatusCode, HeaderMap, Json<T>)) -> Self {
        Self(value.into_response())
    }
}
