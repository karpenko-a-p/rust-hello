use crate::{
    features::user::{UserRepo, UserRepoImpl, UserState},
    infra::{
        repos::cache::Cache,
        services::{JwtService, JwtServiceImpl, PasswordService, PasswordServiceImpl},
    },
};
use redis::aio::ConnectionManager;
use sqlx::PgPool;
use std::sync::Arc;

/// Глобальное состояние хранящее все серввисы и репозитории
pub struct AppState {
    pub user_repo: Arc<dyn UserRepo>,
    pub jwt_service: Arc<dyn JwtService>,
    pub password_service: Arc<dyn PasswordService>,
}

/// AppState => UserState
impl Into<UserState> for AppState {
    fn into(self) -> UserState {
        UserState {
            user_repo: self.user_repo.clone(),
            jwt_service: self.jwt_service.clone(),
            password_service: self.password_service.clone(),
        }
    }
}

/// Установка глобального состояния
pub fn setup_app_state(
    db_pool: PgPool,
    redis: ConnectionManager,
    jwt_secret: String,
    jwt_token_life_time_hours: u8,
) -> AppState {
    // Сборка всей инфраструктуры
    AppState {
        user_repo: Arc::new(UserRepoImpl::new(db_pool.clone(), Cache::new(redis))),
        jwt_service: Arc::new(JwtServiceImpl::new(jwt_secret, jwt_token_life_time_hours)),
        password_service: Arc::new(PasswordServiceImpl),
    }
}
