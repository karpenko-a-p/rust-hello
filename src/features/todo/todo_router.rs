use super::create::create;
use super::todo_state::TodoState;
use axum::{Router, routing::post};

/// Роутер для работы с тудушками
pub fn todo_router(state: TodoState) -> Router {
    Router::new().route("/", post(create)).with_state(state)
}
