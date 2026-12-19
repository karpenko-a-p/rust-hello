use super::user::User;
use crate::shared::contracts::RepoResult;
use async_trait::async_trait;

/// Репозиторий для работы с пользователями
#[async_trait]
pub trait UserRepo: Send + Sync {
    /// Получение пользователя по идентификатору
    async fn get_by_id(&self, id: i64) -> RepoResult<Option<User>>;

    /// Удаление пользователя по идентификатору
    async fn delete_by_id(&self, id: i64) -> RepoResult<bool>;
}
