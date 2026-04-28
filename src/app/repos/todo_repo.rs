use crate::app::shared::error_message::ErrorMessage;
use crate::entities::todo::Todo;
use async_trait::async_trait;

#[async_trait]
pub trait TodoRepo: Send + Sync {
    async fn create_todo(&self, owner_id: i64, message: String) -> Result<Todo, ErrorMessage>;

    async fn get_todo_by_id(&self, id: i64) -> Result<Todo, ErrorMessage>;

    async fn delete_todo_by_id(&self, id: i64) -> Result<(), ErrorMessage>;

    async fn get_todo_owner_id(&self, id: i64) -> Result<i64, ErrorMessage>;
}
