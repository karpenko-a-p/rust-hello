use crate::entities::Todo;
use async_trait::async_trait;

pub struct Error(pub String);

#[async_trait]
pub trait TodoRepo: Send + Sync {
    async fn create_todo(&self, message: String) -> Result<Todo, Error>;

    async fn get_todo_by_id(&self, id: String) -> Result<Todo, Error>;

    async fn delete_todo_by_id(&self, id: String) -> Result<(), Error>;
}
