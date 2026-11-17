use crate::app::shared::error_message::ErrorMessage;
use crate::entities::user::{Role, User};
use async_trait::async_trait;

#[async_trait]
pub trait UserRepo: Send + Sync {
    async fn create_user(
        &self,
        email: String,   
        password: String,
        role: Role,
    ) -> Result<User, ErrorMessage>;

    async fn get_user_by_id(&self, id: i64) -> Result<User, ErrorMessage>;

    async fn get_user_by_email(&self, email: String) -> Result<User, ErrorMessage>;

    async fn update_user_email_by_id(&self, id: i64, new_email: String)
    -> Result<(), ErrorMessage>;

    async fn update_user_password_by_id(
        &self,
        id: i64,
        new_password: String,
    ) -> Result<(), ErrorMessage>;

    async fn delete_user_by_id(&self, id: i64) -> Result<(), ErrorMessage>;

    async fn check_user_exists_by_email(&self, email: String) -> bool;

    async fn get_password_by_email(&self, email: String) -> Result<String, String>;
}
