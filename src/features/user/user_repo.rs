use super::user::{Role, User};
use crate::shared::contracts::RepoResult;
use async_trait::async_trait;

/// Репозиторий для работы с пользователями
#[async_trait]
pub trait UserRepo: Send + Sync {
    /// Создание нового пользователя
    async fn create(&self, email: &str, name: &str, password: &str, role: Role)
    -> RepoResult<User>;

    /// Получение пользователя по идентификатору
    async fn get_by_id(&self, id: i64) -> RepoResult<Option<User>>;

    /// Проверка существования пользователя по email
    async fn check_exists_by_email(&self, email: &str) -> RepoResult<bool>;

    /// Получение пароля пользователя
    async fn get_with_password_by_email(&self, email: &str) -> RepoResult<Option<(User, String)>>;

    /// Удаление пользователя по идентификатору
    async fn delete_by_id(&self, id: i64) -> RepoResult<bool>;
}
