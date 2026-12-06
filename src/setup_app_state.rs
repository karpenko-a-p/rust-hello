use crate::{
    features::{todo::TodoRepoImpl, user::UserRepoImpl},
    infra::{
        repos::cache::Cache,
        services::{JwtServiceImpl, PasswordServiceImpl},
    },
    shared::state::{AppState, Repos, Services},
};
use redis::aio::ConnectionManager;
use sqlx::PgPool;
use std::sync::Arc;

/// Установка глобального состояния
pub fn setup_app_state(
    pg_pool: PgPool,
    redis: ConnectionManager,
    jwt_secret: String,
    jwt_token_life_time_hours: u8,
) -> AppState {
    // Сборка репозиториев
    let repos = Arc::new(Repos {
        user: Arc::new(UserRepoImpl::new(
            pg_pool.clone(),
            Cache::new(redis.clone()),
        )),
        todo: Arc::new(TodoRepoImpl::new(pg_pool, Cache::new(redis))),
    });

    // Сборка сервисов
    let services = Arc::new(Services {
        jwt: Arc::new(JwtServiceImpl::new(jwt_secret, jwt_token_life_time_hours)),
        password: Arc::new(PasswordServiceImpl),
    });

    // Сборка всей инфраструктуры
    AppState { repos, services }
}
