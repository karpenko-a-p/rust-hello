use crate::shared::ports::PasswordService;
use argon2::password_hash::Error;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};

/// Реализация сервиса
pub struct PasswordServiceImpl;

impl PasswordService for PasswordServiceImpl {
    fn hash(&self, password: &str) -> Result<String, Error> {
        Argon2::default()
            .hash_password(password.as_bytes())
            .map(|pass| pass.to_string())
    }

    fn verify_password(&self, password: &str, hashed_password: &str) -> bool {
        let Ok(parsed_hash) = PasswordHash::new(hashed_password) else {
            return false;
        };

        Argon2::default()
            .verify_password(password.as_bytes(), &parsed_hash)
            .is_ok()
    }
}
