use crate::web::shared::traits::Validate;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct TodoCreateDto {
    pub message: String,
}

impl Validate for TodoCreateDto {
    type Error = String;

    fn validate(&self) -> Result<(), Self::Error> {
        if self.message.is_empty() {
            return Err("Field 'message' must not be empty".to_string());
        }

        if self.message.len() > 1000 {
            return Err("Field 'message' must be less than or equal 1000".to_string());
        }

        Ok(())
    }
}
