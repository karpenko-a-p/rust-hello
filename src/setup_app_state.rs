use crate::infra::repos::todo_repo::TodoRepo;
use crate::infra::repos::user_repo::UserRepo;
use crate::infra::services::jwt_service::JwtService;
use crate::infra::services::password_service::PasswordService;
use crate::web::shared::AppState;
use redis::aio::ConnectionManager;
use sqlx::PgPool;
use std::sync::Arc;

pub fn setup_app_state(
    db_pool: PgPool,
    redis: ConnectionManager,
    jwt_secret: String,
    jwt_token_life_time_hours: u8,
) -> AppState {
    AppState {
        todo_repo: Arc::new(TodoRepo::new(db_pool.clone(), redis.clone())),
        user_repo: Arc::new(UserRepo::new(db_pool, redis)),
        jwt_service: Arc::new(JwtService::new(jwt_secret, jwt_token_life_time_hours)),
        password_service: Arc::new(PasswordService),
    }
}
