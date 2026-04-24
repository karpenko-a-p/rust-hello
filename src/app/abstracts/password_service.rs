pub struct PasswordError(pub String);

pub trait PasswordService: Send + Sync {
    fn hash(&self, password: String) -> Result<String, PasswordError>;

    fn verify_password(&self, password: String, hashed_password: String) -> bool;
}
