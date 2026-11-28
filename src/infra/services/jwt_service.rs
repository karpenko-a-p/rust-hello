use chrono::{Duration, Utc};
use jsonwebtoken::{
    DecodingKey, EncodingKey, Header, Validation,
    errors::{Error, ErrorKind},
};
use serde::{Deserialize, Serialize};

/// Ошибка при работе с токеном
#[derive(thiserror::Error, Debug)]
pub enum JwtError {
    #[error("Внутренняя ошибка при работе с JWT токеном: {0}")]
    Internal(#[from] Error),

    #[error("Невалидный JWT токен")]
    Invalid,

    #[error("Истек срок жизни JWT токена")]
    Expired,
}

/// Данные токена
#[derive(Clone, Serialize, Deserialize)]
pub struct Claims {
    pub id: i64,
    pub email: String,
    pub role: String,
    pub exp: i64,
    // pub aud: String,
    // pub iat: usize,
    // pub iss: String,
    // pub nbf: usize,
    // pub sub: String,
}

/// Сервис для работы с JWT токенами
pub trait JwtService: Send + Sync {
    /// Подпись JWT токена
    fn encode(&self, id: i64, email: String, role: String) -> Result<String, JwtError>;

    /// Расшифровка JWT токена
    fn decode(&self, token: &str) -> Result<Claims, JwtError>;
}

/// реализация сервиса JwtService
pub struct JwtServiceImpl {
    jwt_secret: String,
    jwt_token_life_time_hours: u8,
}

impl JwtServiceImpl {
    /// Создания нового сервиса
    pub fn new(jwt_secret: String, jwt_token_life_time_hours: u8) -> Self {
        Self {
            jwt_secret,
            jwt_token_life_time_hours,
        }
    }
}

impl JwtService for JwtServiceImpl {
    fn encode(&self, id: i64, email: String, role: String) -> Result<String, JwtError> {
        let exp = (Utc::now() + Duration::hours(self.jwt_token_life_time_hours as i64)).timestamp();

        jsonwebtoken::encode(
            &Header::default(),
            &Claims {
                id,
                email,
                role,
                exp,
            },
            &EncodingKey::from_secret(self.jwt_secret.as_ref()),
        )
        .map_err(JwtError::Internal)
    }

    fn decode(&self, token: &str) -> Result<Claims, JwtError> {
        jsonwebtoken::decode::<Claims>(
            &token,
            &DecodingKey::from_secret(self.jwt_secret.as_ref()),
            &Validation::default(),
        )
        .map(|token| token.claims)
        .map_err(|e| match e.kind() {
            ErrorKind::ExpiredSignature => JwtError::Expired,
            ErrorKind::InvalidSignature
            | ErrorKind::InvalidToken
            | ErrorKind::Base64(_)
            | ErrorKind::Json(_)
            | ErrorKind::Utf8(_) => JwtError::Invalid,
            _ => JwtError::Internal(e),
        })
    }
}
