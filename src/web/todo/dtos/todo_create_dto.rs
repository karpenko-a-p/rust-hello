use serde::Deserialize;

#[derive(Deserialize)]
pub struct TodoCreateDto {
    pub message: String,
}
