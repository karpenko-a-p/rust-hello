use crate::app::shared::error_message::ErrorMessage;

pub trait PasswordService: Send + Sync {
    fn hash(&self, password: String) -> Result<String, ErrorMessage>;

    fn verify_password(&self, password: String, hashed_password: String) -> bool;
}
