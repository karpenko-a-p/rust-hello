use crate::app::services::password_service::PasswordService as AbstractPasswordService;
use crate::app::shared::error_message::ErrorMessage;
use argon2::password_hash::SaltString;
use argon2::password_hash::rand_core::OsRng;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};

pub struct PasswordService;

impl AbstractPasswordService for PasswordService {
    fn hash(&self, password: String) -> Result<String, ErrorMessage> {
        let salt = SaltString::generate(&mut OsRng);

        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .and_then(|pass| Ok(pass.to_string()))
            .map_err(|err| err.to_string())
    }

    fn verify_password(&self, password: String, hashed_password: String) -> bool {
        let parsed_hash = match PasswordHash::new(hashed_password.as_str()) {
            Ok(parsed_hash) => parsed_hash,
            _ => return false,
        };

        Argon2::default()
            .verify_password(password.as_bytes(), &parsed_hash)
            .is_ok()
    }
}
