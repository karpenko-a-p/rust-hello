use crate::app::repos::todo_repo::TodoRepo;
use crate::app::repos::user_repo::UserRepo;
use crate::app::services::jwt_service::JwtService;
use crate::app::services::password_service::PasswordService;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub todo_repo: Arc<dyn TodoRepo>,
    pub user_repo: Arc<dyn UserRepo>,
    pub jwt_service: Arc<dyn JwtService>,
    pub password_service: Arc<dyn PasswordService>,
}
