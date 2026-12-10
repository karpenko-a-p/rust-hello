use super::delete::delete as delete_user;
use super::login::login;
use super::register::register;
use crate::shared::contracts::AppState;
use axum::{
    Router,
    routing::{delete, post},
};

/// Роутер для работы с пользователями
pub fn user_router() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/users/{id}", delete(delete_user))
}
