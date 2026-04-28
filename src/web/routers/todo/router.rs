use super::dtos::{TodoCreateDto, TodoResponseDto};
use crate::app::services::jwt_service::JwtClaims;
use crate::web::middlewares::require_auth;
use crate::web::shared::AppState;
use crate::web::shared::dtos::ErrorDto;
use crate::web::shared::traits::ToJsonRes;
use crate::web::shared::traits::Validate;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Extension, Json, Router, extract::Path, middleware};

async fn create_todo(
    State(app): State<AppState>,
    Extension(jwt_claims): Extension<JwtClaims>,
    Json(query_dto): Json<TodoCreateDto>,
) -> impl IntoResponse {
    if let Err(error_message) = query_dto.validate() {
        return (
            StatusCode::BAD_REQUEST,
            ErrorDto::message(error_message).to_json_res(),
        );
    }

    match app
        .todo_repo
        .create_todo(jwt_claims.id, query_dto.message)
        .await
    {
        Ok(todo) => {
            let response_dto = TodoResponseDto::map_from_model(todo);
            (StatusCode::CREATED, response_dto.to_json_res())
        }
        Err(error_message) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            ErrorDto::message(error_message).to_json_res(),
        ),
    }
}

async fn get_todo_by_id(
    Path(todo_id): Path<i64>,
    State(app): State<AppState>,
    Extension(jwt_claims): Extension<JwtClaims>,
) -> impl IntoResponse {
    let todo = match app.todo_repo.get_todo_by_id(todo_id).await {
        Ok(todo) => todo,
        Err(error_message) => {
            return (
                StatusCode::NOT_FOUND,
                ErrorDto::message(error_message).to_json_res(),
            );
        }
    };

    if todo.owner_id != jwt_claims.id {
        return (
            StatusCode::FORBIDDEN,
            ErrorDto::message("You dont have access".to_string()).to_json_res(),
        );
    }

    let response_dto = TodoResponseDto::map_from_model(todo);

    (StatusCode::OK, response_dto.to_json_res())
}

async fn delete_todo_by_id(
    Path(todo_id): Path<i64>,
    State(app): State<AppState>,
    Extension(jwt_claims): Extension<JwtClaims>,
) -> impl IntoResponse {
    let owner_id = match app.todo_repo.get_todo_owner_id(todo_id).await {
        Ok(id) => id,
        Err(_) => {
            return (
                StatusCode::NOT_FOUND,
                ErrorDto::message("Todo not found".to_string()).to_json_res(),
            );
        }
    };

    if owner_id != jwt_claims.id {
        return (
            StatusCode::FORBIDDEN,
            ErrorDto::message("You dont have access".to_string()).to_json_res(),
        );
    }

    match app.todo_repo.delete_todo_by_id(todo_id.clone()).await {
        Ok(_) => (
            StatusCode::OK,
            format!("todo with id {} deleted", todo_id).to_json_res(),
        ),
        Err(error_message) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            ErrorDto::message(error_message).to_json_res(),
        ),
    }
}

#[rustfmt::skip]
pub fn build_todo_router(app_state: AppState) -> Router {
    Router::new()
        .route("/", post(create_todo))
        .route("/{id}", get(get_todo_by_id).delete(delete_todo_by_id))
        .layer(middleware::from_fn_with_state(app_state.clone(), require_auth))
        .with_state(app_state)
}
