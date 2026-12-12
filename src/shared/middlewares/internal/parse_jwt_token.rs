use crate::shared::constants::BEARER_PREFIX;
use crate::shared::contracts::{AppState, Claims};
use crate::shared::ports::JwtError;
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
        .decode(&token[BEARER_PREFIX.len()..])
        .map_err(JwtParseError::Decode)
}
