use argon2::password_hash::Error;

/// Сервис для работы с паролями
#[cfg_attr(test, mockall::automock)]
pub trait PasswordService: Send + Sync {
    /// Хэширование пароля
    fn hash(&self, password: &str) -> Result<String, Error>;

    /// Сравнение и подтверждение пароля
    fn verify_password(&self, password: &str, hashed_password: &str) -> bool;
}
