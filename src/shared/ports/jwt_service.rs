use jsonwebtoken::errors::Error;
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
}

/// Сервис для работы с JWT токенами
pub trait JwtService: Send + Sync {
    /// Подпись JWT токена
    fn encode(&self, id: i64, email: String, role: String) -> Result<String, JwtError>;

    /// Расшифровка JWT токена
    fn decode(&self, token: &str) -> Result<Claims, JwtError>;
}
