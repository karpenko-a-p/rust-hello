use super::dtos::{TodoCreateDto, TodoResponseDto};
use crate::app::abstracts::Error;
use crate::web::shared::AppState;
use crate::web::shared::dtos::ErrorDto;
use crate::web::shared::traits::Validate;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router, extract::Path};
use serde_json::json;

async fn create_todo(
    State(AppState { todo_repo }): State<AppState>,
    Json(query_dto): Json<TodoCreateDto>,
) -> impl IntoResponse {
    if let Err(error_message) = query_dto.validate() {
        return (StatusCode::BAD_REQUEST, Json(json!(error_message)));
    }

    match todo_repo.create_todo(query_dto.message).await {
        Ok(todo) => {
            let response_dto = TodoResponseDto::map_from_model(todo);
            (StatusCode::CREATED, Json(json!(response_dto)))
        }
        Err(Error(error_message)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!(ErrorDto::<()>::new(error_message.to_string(), None))),
        ),
    }
}

async fn get_todo_by_id(
    Path(todo_id): Path<i64>,
    State(AppState { todo_repo }): State<AppState>,
) -> impl IntoResponse {
    match todo_repo.get_todo_by_id(todo_id).await {
        Ok(todo) => {
            let response_dto = TodoResponseDto::map_from_model(todo);
            (StatusCode::OK, Json(json!(response_dto)))
        }
        Err(Error(error_message)) => (
            StatusCode::NOT_FOUND,
            Json(json!(ErrorDto::<()>::new(error_message.to_string(), None))),
        ),
    }
}

async fn delete_todo_by_id(
    Path(todo_id): Path<i64>,
    State(AppState { todo_repo }): State<AppState>,
) -> impl IntoResponse {
    match todo_repo.delete_todo_by_id(todo_id.clone()).await {
        Ok(_) => (
            StatusCode::OK,
            Json(json!(format!("todo with id {} deleted", todo_id))),
        ),
        Err(Error(error_message)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!(ErrorDto::<()>::new(error_message.to_string(), None))),
        ),
    }
}

pub fn build_todo_router(app_state: AppState) -> Router {
    Router::new()
        .route("/", post(create_todo))
        .route("/{id}", get(get_todo_by_id).delete(delete_todo_by_id))
        .with_state(app_state)
}
