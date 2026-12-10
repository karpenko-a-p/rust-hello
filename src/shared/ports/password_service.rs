use argon2::password_hash::Error;
use async_trait::async_trait;

/// Сервис для работы с паролями
#[async_trait]
pub trait PasswordService: Send + Sync {
    /// Хэширование пароля
    fn hash(&self, password: &str) -> Result<String, Error>;

    /// Сравнение и подтверждение пароля
    fn verify_password(&self, password: &str, hashed_password: &str) -> bool;
}
