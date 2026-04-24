use crate::entities::todo::Todo;
use async_trait::async_trait;

pub struct TodoError(pub String);

#[async_trait]
pub trait TodoRepo: Send + Sync {
    async fn create_todo(&self, message: String) -> Result<Todo, TodoError>;

    async fn get_todo_by_id(&self, id: i64) -> Result<Todo, TodoError>;

    async fn delete_todo_by_id(&self, id: i64) -> Result<(), TodoError>;
}
