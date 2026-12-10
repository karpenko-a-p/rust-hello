use crate::shared::ports::{Claims, JwtError};
use crate::shared::contracts::AppState;
use axum::http::header;
use axum::http::request::Parts;

/// Варианты ошибок при парсинге JWT токена
#[derive(thiserror::Error, Debug)]
pub enum JwtParseError {
    #[error("Не установлен авторизационный хедер")]
    HeaderNotFound,

    #[error("Неверный тип JWT токена")]
    InvalidTokenType,

    #[error("Ошибка расшифровки JWT токена")]
    Decode(JwtError),
}

/// Префикс авторизационного хедера
const BEARER_PREFIX: &str = "Bearer ";

/// Парсинг JWT токена из запроса
pub fn parse_jwt_token(parts: &Parts, app: AppState) -> Result<Claims, JwtParseError> {
    // Получение JWT токена из хедеров запроса
    let token = parts
        .headers
        .get(header::AUTHORIZATION)
        .and_then(|val| val.to_str().ok())
        .ok_or(JwtParseError::HeaderNotFound)?;

    // Проверка типа токена
    if !token.starts_with(BEARER_PREFIX) {
        return Err(JwtParseError::InvalidTokenType);
    }

    // Расшифровка токена
    app.services
        .jwt
        .decode(&token[7..])
        .map_err(JwtParseError::Decode)
}
