use crate::web::shared::traits::Validate;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct UserRegisterDto {
    pub email: String,
    pub password: String,
}

impl Validate for UserRegisterDto {
    type Error = String;

    fn validate(&self) -> Result<(), Self::Error> {
        if self.email.len() < 5 {
            return Err("Field 'email' is invalid".to_string());
        }

        if self.password.len() < 6 {
            return Err("Field 'password' is invalid".to_string());
        }

        Ok(())
    }
}
