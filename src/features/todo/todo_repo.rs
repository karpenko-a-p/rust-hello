use super::todo::Todo;

/// Репо для работы с тодушками
#[async_trait::async_trait]
pub trait TodoRepo: Send + Sync {
    /// Создание новой тудушки
    async fn create(title: &str, content: &str, owner_id: i64) -> Result<Todo, String>;
}
