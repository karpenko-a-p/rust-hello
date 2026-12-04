use crate::shared::extractors::validated_json::{Validate, ValidationErrors};
use serde::Deserialize;

/// Данные для создания нового пользователя в системе
#[derive(Deserialize)]
pub struct RequestDto {
    pub email: String,
    pub name: String,
    pub password: String,
}

const EMAIL_MIN_LENGTH: usize = 5;
const EMAIL_MAX_LENGTH: usize = 64;
const NAME_MAX_LENGTH: usize = 64;

impl Validate for RequestDto {
    fn validate(&self) -> Result<(), ValidationErrors> {
        let mut errors = ValidationErrors::default();

        if self.email.is_empty() {
            errors.push("email", "Необходимо заполнить".to_string());
        }

        if self.email.len() < EMAIL_MIN_LENGTH {
            errors.push("email", format!("Минимальная длиная {EMAIL_MIN_LENGTH}",));
        }

        if self.email.len() > EMAIL_MAX_LENGTH {
            errors.push("email", format!("Максимальная длиная {EMAIL_MAX_LENGTH}",));
        }

        if self.name.is_empty() {
            errors.push("name", "Необходимо заполнить".to_string());
        }

        if self.name.len() > NAME_MAX_LENGTH {
            errors.push("name", format!("Максимальная длиная {NAME_MAX_LENGTH}",));
        }

        errors.into()
    }
}
