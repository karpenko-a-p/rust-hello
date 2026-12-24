use crate::{
    infra::{
        repos::{TodoRepoImpl, TokenRepoImpl, UserRepoImpl, cache::Cache},
        services::{HashServiceImpl, JwtServiceImpl, PasswordServiceImpl},
    },
    shared::contracts::{AppState, Repos, Services},
};
use redis::aio::ConnectionManager;
use sqlx::PgPool;
use std::sync::Arc;

/// Установка глобального состояния
pub fn setup_app_state(
    pg_pool: PgPool,
    redis: ConnectionManager,
    jwt_secret: String,
    jwt_lifetime_minutes: u8,
) -> AppState {
    let user_repo = Arc::new(UserRepoImpl::new(
        pg_pool.clone(),
        Cache::new(redis.clone()),
    ));

    // Сборка репозиториев
    let repos = Arc::new(Repos {
        user: user_repo.clone(),
        auth_user: user_repo,
        todo: Arc::new(TodoRepoImpl::new(pg_pool.clone(), Cache::new(redis))),
        token: Arc::new(TokenRepoImpl::new(pg_pool)),
    });

    // Сборка сервисов
    let services = Arc::new(Services {
        jwt: Arc::new(JwtServiceImpl::new(jwt_secret, jwt_lifetime_minutes)),
        password: Arc::new(PasswordServiceImpl),
        hash: Arc::new(HashServiceImpl),
    });

    // Сборка всей инфраструктуры
    AppState { repos, services }
}
