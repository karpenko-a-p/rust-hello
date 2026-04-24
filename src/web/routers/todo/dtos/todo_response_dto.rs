use crate::entities::todo::Todo;
use serde::Serialize;

#[derive(Serialize)]
pub struct TodoResponseDto {
    pub id: i64,
    pub message: String,
}

impl TodoResponseDto {
    pub fn map_from_model(todo_model: Todo) -> TodoResponseDto {
        Self {
            id: todo_model.id,
            message: todo_model.message.clone(),
        }
    }
}
