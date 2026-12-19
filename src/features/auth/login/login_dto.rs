use crate::shared::extractors::validated_json::{Validate, ValidationErrors};
use serde::Deserialize;
use utoipa::ToSchema;

/// Данные для авторизации пользователя в системе
#[derive(Deserialize, ToSchema)]
pub struct LoginDto {
    #[schema(format = Email, min_length = 5, max_length = 64, example = "user@example.com")]
    pub email: String,

    #[schema(format = Password, example = "qwerty1234")]
    pub password: String,
}

const EMAIL_MIN_LENGTH: usize = 5;
const EMAIL_MAX_LENGTH: usize = 64;

impl Validate for LoginDto {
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

        errors.into()
    }
}
