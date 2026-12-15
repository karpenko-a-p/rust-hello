use super::delete_by_id::delete_by_id;
use super::get_by_id::get_by_id;
use super::login::login;
use super::register::register;
use crate::shared::contracts::AppState;
use axum::{
    Router,
    routing::{get, post},
};
use utoipa::OpenApi;

/// Документация к API
#[derive(OpenApi)]
#[openapi(
    paths(
        crate::features::user::register::register::register,
        crate::features::user::login::login::login,
        crate::features::user::get_by_id::get_by_id::get_by_id,
        crate::features::user::delete_by_id::delete_by_id::delete_by_id,
    ),
    tags((name = "Пользователь", description = "API для работы с пользователями"))
)]
pub struct UserRouterDoc;

/// Роутер для работы с пользователями
pub fn user_router() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/{id}", get(get_by_id).delete(delete_by_id))
}
