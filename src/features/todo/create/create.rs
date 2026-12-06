use crate::{
    features::todo::{create::request_dto::RequestDto, todo_dto::TodoDto, todo_state::TodoState},
    infra::services::Claims,
    shared::{api::ErrorResponse, extractors::validated_json::ValidatedJson},
};
use anyhow::Context;
use axum::{Extension, Json, extract::State, http::StatusCode, response::IntoResponse};

/// Создание нового туду
pub async fn create(
    State(TodoState { todo_repo }): State<TodoState>,
    Extension(claims): Extension<Claims>,
    ValidatedJson(dto): ValidatedJson<RequestDto>,
) -> Result<impl IntoResponse, ErrorResponse> {
    let todo = todo_repo
        .create(&dto.title, &dto.content, claims.id)
        .await
        .context("[todo.create] Создание новой записи")?;

    Ok((StatusCode::CREATED, Json(TodoDto::from(todo))))
}
