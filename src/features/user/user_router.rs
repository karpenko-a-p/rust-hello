use super::delete_by_id::delete_by_id;
use super::get_by_id::get_by_id;
use super::login::login;
use super::register::register;
use crate::{
    features::user::{login::LoginDto, register::RegisterDto, user_dto::UserDto},
    shared::{contracts::AppState, extractors::validated_json::ValidationErrors},
};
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
        crate::features::user::login::login::login
    ),
    components(schemas(UserDto, ValidationErrors, RegisterDto, LoginDto)),
    tags((name = "Пользователь", description = "API для работы с пользователями"))
)]
pub struct UserRouterDoc;

/// Роутер для работы с пользователями
pub fn user_router() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/users/{id}", get(get_by_id).delete(delete_by_id))
}
