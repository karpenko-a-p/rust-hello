use crate::{
    infra::services::{Claims, JwtError},
    shared::{api::ErrorResponse, state::AppState},
};
use axum::{
    Json,
    extract::FromRequestParts,
    http::{StatusCode, header, request::Parts},
};

/// Префикс авторизационного хедера
const BEARER_PREFIX: &str = "Bearer ";

/// Получение данных пользователя из JWT токена
impl FromRequestParts<AppState> for Claims {
    type Rejection = ErrorResponse;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        // Получение JWT токена из хедеров запроса
        let token = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|val| val.to_str().ok())
            .ok_or(StatusCode::UNAUTHORIZED)?;

        // Проверка типа токена
        if !token.starts_with(BEARER_PREFIX) {
            return Err(ErrorResponse::from((
                StatusCode::UNAUTHORIZED,
                Json("Некорректный формат JWT токена"),
            )));
        }

        // Расшифровка токена
        state.services.jwt.decode(&token[7..]).map_err(|e| match e {
            // Логирование внутренней ошибки при декодировании токена
            JwtError::Internal(e) => {
                tracing::error!(error = ?e, "Внутренняя ошибка сервера");
                ErrorResponse::from(StatusCode::INTERNAL_SERVER_ERROR)
            }
            // В остальных кейсах просто 401
            _ => ErrorResponse::from(StatusCode::UNAUTHORIZED),
        })
    }
}
