use crate::web::shared::AppState;
use crate::web::todo::TodoRepo;
use sqlx::SqlitePool;
use std::sync::Arc;

pub fn setup_app_state(db_pool: &SqlitePool) -> AppState {
    AppState {
        todo_repo: Arc::new(TodoRepo::new(db_pool.clone())),
    }
}
