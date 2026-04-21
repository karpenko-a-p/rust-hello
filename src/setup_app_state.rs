use crate::web::shared::AppState;
use crate::web::slices::todo::TodoRepo;
use sqlx::PgPool;
use std::sync::Arc;

pub fn setup_app_state(db_pool: &PgPool) -> AppState {
    AppState {
        todo_repo: Arc::new(TodoRepo::new(db_pool.clone())),
    }
}
