use chrono::{DateTime, Utc};

// Тудушка пользователя
pub struct Todo {
    pub id: i64,
    pub title: String,
    pub content: String,
    pub completed: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
