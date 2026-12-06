use crate::{
    features::{
        todo::{TodoRepo, TodoRepoImpl, TodoState},
        user::{UserRepo, UserRepoImpl, UserState},
    },
    infra::{
        repos::cache::Cache,
        services::{JwtService, JwtServiceImpl, PasswordService, PasswordServiceImpl},
    },
};
use redis::aio::ConnectionManager;
use sqlx::PgPool;
use std::sync::Arc;

/// Глобальное состояние хранящее все серввисы и репозитории
#[derive(Clone)]
pub struct AppState {
    pub user_repo: Arc<dyn UserRepo>,
    pub todo_repo: Arc<dyn TodoRepo>,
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

/// AppState => TodoState
impl Into<TodoState> for AppState {
    fn into(self) -> TodoState {
        TodoState {
            todo_repo: self.todo_repo.clone(),
        }
    }
}

/// Установка глобального состояния
pub fn setup_app_state(
    pg_pool: PgPool,
    redis: ConnectionManager,
    jwt_secret: String,
    jwt_token_life_time_hours: u8,
) -> AppState {
    // Сборка всей инфраструктуры
    AppState {
        user_repo: Arc::new(UserRepoImpl::new(
            pg_pool.clone(),
            Cache::new(redis.clone()),
        )),
        todo_repo: Arc::new(TodoRepoImpl::new(pg_pool, Cache::new(redis))),
        jwt_service: Arc::new(JwtServiceImpl::new(jwt_secret, jwt_token_life_time_hours)),
        password_service: Arc::new(PasswordServiceImpl),
    }
}
