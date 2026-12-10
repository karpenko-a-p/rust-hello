use crate::shared::contracts::AppState;
use super::create::create;
use axum::{Router, routing::post};

/// Роутер для работы с тудушками
pub fn todo_router() -> Router<AppState> {
    Router::new().route("/", post(create))
}
