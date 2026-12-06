use super::user_repo::UserRepo;
use crate::{
    infra::services::{JwtService, PasswordService},
    shared::state::AppState,
};
use axum::extract::FromRef;
use std::sync::Arc;

/// Сервисы и репозитории для фичи пользователей
#[derive(Clone)]
pub struct UserState {
    pub user_repo: Arc<dyn UserRepo>,
    pub jwt_service: Arc<dyn JwtService>,
    pub password_service: Arc<dyn PasswordService>,
}

impl FromRef<AppState> for UserState {
    fn from_ref(app_state: &AppState) -> Self {
        Self {
            user_repo: app_state.repos.user.clone(),
            jwt_service: app_state.services.jwt.clone(),
            password_service: app_state.services.password.clone(),
        }
    }
}
