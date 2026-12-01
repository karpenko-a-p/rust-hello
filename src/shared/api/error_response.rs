use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

/// Ошибочный ответ
#[derive(Debug, thiserror::Error)]
pub enum ErrorResponse {
    #[error(transparent)]
    Internal(#[from] anyhow::Error),

    #[error("Bad Request")]
    BadRequest(serde_json::Value),
}

impl IntoResponse for ErrorResponse {
    fn into_response(self) -> Response {
        match self {
            ErrorResponse::Internal(e) => {
                tracing::error!(error = ?e, "Внутренняя ошибка сервера");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!("Внутренняя ошибка сервера")),
                )
            }
            ErrorResponse::BadRequest(val) => (StatusCode::BAD_REQUEST, Json(val)),
            // Другие статусы...
        }
        .into_response()
    }
}
