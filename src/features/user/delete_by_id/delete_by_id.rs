use crate::{
    features::user::user_state::UserState,
    shared::contracts::{Claims, ErrorResponse},
};
use anyhow::Context;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde::Deserialize;
use utoipa::IntoParams;

/// Параметры из пути запроса
#[derive(Deserialize, IntoParams)]
pub struct Params {
    pub id: i64,
}

/// Удаление пользователя по идентификатору
#[utoipa::path(
    delete,
    path = "/api/v1/users/{id}",
    tag = "Пользователь",
    params(Params),
    security(("bearer_auth" = [])),
    responses (
        (status = 200, description = "Пользователь удален"),
        (status = 401, description = "Необходимо авторизоваться"),
        (status = 403, description = "Недостаточно прав", body = String),
        (status = 404, description = "Не удален", body = String),
    )
)]
pub async fn delete_by_id(
    claims: Claims,
    State(UserState { user_repo, .. }): State<UserState>,
    Path(Params { id: user_id }): Path<Params>,
) -> Result<impl IntoResponse, ErrorResponse> {
    // Проверка что пользователь является владельцем аккаунта
    if user_id != claims.id && !claims.role.is_admin() {
        return Err(ErrorResponse::from((
            StatusCode::FORBIDDEN,
            Json("Недостаточно прав для удаления пользователя"),
        )));
    }

    let deleted = user_repo
        .delete_by_id(user_id)
        .await
        .context("[user.delete_by_id] Удаление аккаунта пользователя")?;

    if !deleted {
        return Err(ErrorResponse::from((
            StatusCode::NOT_FOUND,
            Json("Пользователь не существует или уже удален"),
        )));
    }

    Ok(StatusCode::OK)
}
