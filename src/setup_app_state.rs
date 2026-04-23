use crate::infra::repos::todo_repo::TodoRepo;
use crate::web::shared::AppState;
use sqlx::PgPool;
use std::sync::Arc;

pub fn setup_app_state(db_pool: &PgPool) -> AppState {
    AppState {
        todo_repo: Arc::new(TodoRepo::new(db_pool.clone())),
    }
}
