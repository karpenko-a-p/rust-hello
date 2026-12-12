use crate::{
    features::user::{user_dto::UserDto, user_state::UserState},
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

/// Параметры из пути запроса
#[derive(Deserialize)]
pub struct Params {
    pub id: i64,
}

/// Получение пользователя по идентификатору
pub async fn get_by_id(
    claims: Claims,
    Path(Params { id: user_id }): Path<Params>,
    State(UserState { user_repo, .. }): State<UserState>,
) -> Result<impl IntoResponse, ErrorResponse> {
    // Проверка что пользователь является владельцем аккаунта
    if user_id != claims.id && !claims.role.is_admin() {
        return Err(ErrorResponse::from((
            StatusCode::FORBIDDEN,
            Json("Недостаточно прав для получения пользователя"),
        )));
    }

    let user = user_repo
        .get_by_id(user_id)
        .await
        .context("[user.get_by_id] Получение пользователя")?;

    // Пользователь не найден
    let Some(user) = user else {
        return Err(ErrorResponse::from((
            StatusCode::NOT_FOUND,
            Json(&format!(
                "Пользователь с идентификатором \"{user_id}\" не найден"
            )),
        )));
    };

    Ok((StatusCode::OK, Json(UserDto::from(user))))
}
