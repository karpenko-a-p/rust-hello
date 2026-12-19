use super::delete_by_id::delete_by_id;
use super::get_by_id::get_by_id;
use crate::shared::contracts::AppState;
use axum::{Router, routing::get};
use utoipa::OpenApi;

/// Документация к API
#[derive(OpenApi)]
#[openapi(
    paths(
        crate::features::user::get_by_id::get_by_id::get_by_id,
        crate::features::user::delete_by_id::delete_by_id::delete_by_id,
    ),
    tags((name = "Пользователь", description = "API для работы с пользователями"))
)]
pub struct UserRouterDoc;

/// Роутер для работы с пользователями
pub fn user_router() -> Router<AppState> {
    Router::new().route("/{id}", get(get_by_id).delete(delete_by_id))
}
