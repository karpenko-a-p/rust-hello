use crate::shared::contracts::{RepoResult, Role};
use async_trait::async_trait;

/// Сокращенная информация о пользователе
pub struct UserShortInfo {
    pub id: i64,
    pub role: Role,
    pub password: String,
}

#[async_trait]
pub trait UserRepo: Send + Sync {
    /// Создание нового пользователя
    async fn create(&self, email: &str, name: &str, password: &str, role: Role) -> RepoResult<i64>;

    /// Проверка существования пользователя по email
    async fn check_exists_by_email(&self, email: &str) -> RepoResult<bool>;

    /// Получение сокращенных данных пользователя
    async fn get_by_email(&self, email: &str) -> RepoResult<Option<UserShortInfo>>;
}
