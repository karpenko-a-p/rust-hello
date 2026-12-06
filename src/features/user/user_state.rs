use super::user_repo::UserRepo;
use crate::infra::services::{JwtService, PasswordService};
use std::sync::Arc;

/// Сервисы и репозитории для фичи пользователей
#[derive(Clone)]
pub struct UserState {
    pub user_repo: Arc<dyn UserRepo>,
    pub jwt_service: Arc<dyn JwtService>,
    pub password_service: Arc<dyn PasswordService>,
}
