use super::todo::Todo;
use chrono::{DateTime, Utc};
use serde::Serialize;

/// DTO тудшки
#[derive(Debug, Serialize)]
pub struct TodoDto {
    id: i64,
    title: String,
    content: String,
    completed: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<Todo> for TodoDto {
    fn from(value: Todo) -> Self {
        // Приведение модели к DTO
        Self {
            id: value.id,
            title: value.title,
            content: value.content,
            completed: value.completed,
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}
