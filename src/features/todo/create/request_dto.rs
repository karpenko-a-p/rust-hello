use serde::Deserialize;

/// Данные для создания нового туду
#[derive(Deserialize)]
pub struct RequestDto {
    pub title: String,
    pub content: String,
}
