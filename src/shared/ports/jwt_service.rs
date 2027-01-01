use crate::shared::contracts::{Claims, Role};
use jsonwebtoken::errors::Error;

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

/// Сервис для работы с JWT токенами
#[cfg_attr(test, mockall::automock)]
pub trait JwtService: Send + Sync {
    /// Подпись JWT токена
    fn encode(&self, id: i64, email: String, role: Role) -> Result<String, JwtError>;

    /// Расшифровка JWT токена
    fn decode(&self, token: &str) -> Result<Claims, JwtError>;
}
