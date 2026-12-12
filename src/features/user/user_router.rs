use super::delete_by_id::delete_by_id;
use super::get_by_id::get_by_id;
use super::login::login;
use super::register::register;
use crate::shared::contracts::AppState;
use axum::{
    Router,
    routing::{get, post},
};

/// Роутер для работы с пользователями
pub fn user_router() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/users/{id}", get(get_by_id).delete(delete_by_id))
}
