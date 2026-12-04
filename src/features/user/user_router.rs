use super::login::login;
use super::register::register;
use super::user_state::UserState;
use axum::{Router, routing::post};

/// Роутер для работы с пользователями
pub fn user_router(user_state: UserState) -> Router {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .with_state(user_state)
}
