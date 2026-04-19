use crate::entities::Todo;
use serde::Serialize;

#[derive(Serialize)]
pub struct TodoResponseDto {
    pub id: String,
    pub message: String,
}

impl TodoResponseDto {
    pub fn map_from_model(todo_model: Todo) -> TodoResponseDto {
        Self {
            id: todo_model.id.clone(),
            message: todo_model.message.clone(),
        }
    }
}
