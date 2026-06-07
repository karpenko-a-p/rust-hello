use crate::app::services::jwt_service::JwtClaims;
use crate::web::shared::AppState;
use axum::http::header;
use axum::http::request::Parts;

pub enum JwtParseError {
    HeaderNotFound,
    InvalidTokenType,
    ParsingError,
}

const BEARER_PREFIX: &str = "Bearer ";

pub fn parse_jwt_token(parts: &Parts, app: AppState) -> Result<JwtClaims, JwtParseError> {
    let token = parts
        .headers
        .get(header::AUTHORIZATION)
        .and_then(|val| val.to_str().ok())
        .ok_or(JwtParseError::HeaderNotFound)?;

    if !token.starts_with(BEARER_PREFIX) {
        return Err(JwtParseError::InvalidTokenType);
    }

    app.jwt_service
        .decode(token[7..].to_string())
        .map_err(|_| JwtParseError::ParsingError)
}
