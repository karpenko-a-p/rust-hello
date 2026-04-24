use crate::entities::user::{Role, User};
use async_trait::async_trait;

pub struct UserError(pub String);

#[async_trait]
pub trait UserRepo: Send + Sync {
    async fn create_user(
        &self,
        email: String,
        password: String,
        role: Role,
    ) -> Result<User, UserError>;

    async fn get_user_by_id(&self, id: i64) -> Result<User, UserError>;

    async fn update_user_email_by_id(&self, id: i64, new_email: String) -> Result<(), UserError>;

    async fn update_user_password_by_id(
        &self,
        id: i64,
        new_password: String,
    ) -> Result<(), UserError>;

    async fn delete_user_by_id(&self, id: i64) -> Result<(), UserError>;
}
