use super::login::login;
use super::register::register;
use crate::shared::contracts::AppState;
use axum::{Router, routing::post};

/// Роутер для работы с пользователями
pub fn user_router() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
}
