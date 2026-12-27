use crate::shared::extractors::validated_json::{Validate, ValidationErrors};
use serde::Deserialize;

/// Данные для создания нового туду
#[derive(Deserialize)]
pub struct RequestDto {
    pub title: String,
    pub content: String,
}

const TITLE_MAX_LENGTH: usize = 255;
const CONTENT_MAX_LENGTH: usize = 1000;

impl Validate for RequestDto {
    fn validate(&self) -> Result<(), ValidationErrors> {
        let mut errors = ValidationErrors::default();

        if self.title.is_empty() {
            errors.add_error("title", "Необходимо заполнить".to_string());
        }

        if self.title.len() > TITLE_MAX_LENGTH {
            errors.add_error("title", format!("Максимальная длиная {TITLE_MAX_LENGTH}",));
        }

        if self.title.is_empty() {
            errors.add_error("content", "Необходимо заполнить".to_string());
        }

        if self.title.len() > CONTENT_MAX_LENGTH {
            errors.add_error("content", format!("Максимальная длиная {CONTENT_MAX_LENGTH}",));
        }

        errors.into()
    }
}
