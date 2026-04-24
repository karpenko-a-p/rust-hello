use crate::app::abstracts::jwt_service::JwtService;
use crate::app::abstracts::password_service::PasswordService;
use crate::app::abstracts::todo_repo::TodoRepo;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub todo_repo: Arc<dyn TodoRepo>,
    pub jwt_service: Arc<dyn JwtService>,
    pub password_service: Arc<dyn PasswordService>,
}
