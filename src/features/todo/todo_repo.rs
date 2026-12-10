use super::todo::Todo;
use crate::shared::contracts::RepoResult;
use async_trait::async_trait;

/// Репо для работы с тодушками
#[async_trait]
pub trait TodoRepo: Send + Sync {
    /// Создание новой тудушки
    async fn create(&self, title: &str, content: &str, owner_id: i64) -> RepoResult<Todo>;
}
