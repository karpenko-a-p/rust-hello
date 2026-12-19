use crate::{
    features::auth::{login::login, register::register},
    shared::contracts::AppState,
};
use axum::{Router, routing::post};
use utoipa::OpenApi;

/// Документация для API авторизации
#[derive(OpenApi)]
#[openapi(
    paths(
        crate::features::auth::register::register::register,
        crate::features::auth::login::login::login,
    ),
    tags((name = "Авторизация", description = "API для работы с авторизациекй"))
)]
pub struct AuthRouterDoc;

/// Роутер для работы с авторизацией
pub fn auth_router() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
}
