use crate::{
    features::auth::{TokenRepo, UserRepo},
    shared::{
        contracts::AppState,
        ports::{HashService, JwtService, PasswordService},
    },
};
use axum::extract::FromRef;
use std::sync::Arc;

/// Стейт для фичи авторизации
#[derive(Clone)]
pub struct AuthState {
    pub jwt_service: Arc<dyn JwtService>,
    pub password_service: Arc<dyn PasswordService>,
    pub hash_service: Arc<dyn HashService>,
    pub user_repo: Arc<dyn UserRepo>,
    pub token_repo: Arc<dyn TokenRepo>,
}

impl FromRef<AppState> for AuthState {
    fn from_ref(app_state: &AppState) -> Self {
        Self {
            jwt_service: app_state.services.jwt.clone(),
            password_service: app_state.services.password.clone(),
            hash_service: app_state.services.hash.clone(),
            user_repo: app_state.repos.auth_user.clone(),
            token_repo: app_state.repos.token.clone(),
        }
    }
}
