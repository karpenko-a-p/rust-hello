use super::dtos::{TodoCreateDto, TodoResponseDto};
use crate::app::services::jwt_service::JwtClaims;
use crate::web::middlewares::require_auth;
use crate::web::shared::AppState;
use crate::web::shared::dtos::ErrorDto;
use crate::web::shared::traits::JsonSerialize;
use crate::web::shared::traits::Validate;
use crate::web::shared::utils::JsonResponse;
use axum::extract::State;
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Extension, Json, Router, extract::Path, middleware};

async fn create_todo(
    State(AppState { todo_repo, .. }): State<AppState>,
    Extension(jwt_claims): Extension<JwtClaims>,
    Json(query_dto): Json<TodoCreateDto>,
) -> impl IntoResponse {
    if let Err(err) = query_dto.validate() {
        return Err(JsonResponse::BadRequest(err));
    }

    todo_repo
        .create_todo(jwt_claims.id, query_dto.message)
        .await
        .map(|todo| Ok(JsonResponse::Created(TodoResponseDto::map_from_model(todo))))
        .map_err(|_| {
            let error_dto = ErrorDto::from_message("Cant create todo".to_string()).serialize();
            JsonResponse::InternalServerError(error_dto)
        })?
}

async fn get_todo_by_id(
    Path(todo_id): Path<i64>,
    State(AppState { todo_repo, .. }): State<AppState>,
    Extension(jwt_claims): Extension<JwtClaims>,
) -> impl IntoResponse {
    let todo = todo_repo.get_todo_by_id(todo_id).await.map_err(|_| {
        let error_dto = ErrorDto::from_message("Internal error".to_string()).serialize();
        JsonResponse::InternalServerError(error_dto)
    })?;

    let Some(todo) = todo else {
        let error_dto = ErrorDto::from_message("Todo not found".to_string()).serialize();
        return Err(JsonResponse::NotFound(error_dto));
    };

    if todo.owner_id != jwt_claims.id {
        return Err(JsonResponse::Forbidden("You dont have access".to_string()));
    }

    Ok(JsonResponse::Ok(TodoResponseDto::map_from_model(todo)))
}

async fn delete_todo_by_id(
    Path(todo_id): Path<i64>,
    State(AppState { todo_repo, .. }): State<AppState>,
    Extension(jwt_claims): Extension<JwtClaims>,
) -> impl IntoResponse {
    let owner_id = todo_repo.get_todo_owner_id(todo_id).await.map_err(|_| {
        let error_dto = ErrorDto::from_message("Todo not found".to_string());
        JsonResponse::NotFound(error_dto)
    })?;

    if owner_id != jwt_claims.id {
        let error_dto = ErrorDto::from_message("You dont have access".to_string());
        return Err(JsonResponse::NotFound(error_dto));
    }

    todo_repo
        .delete_todo_by_id(todo_id.clone())
        .await
        .map(|_| {
            let message = format!("todo with id {} deleted", todo_id);
            Ok(JsonResponse::Ok(message))
        })
        .map_err(|_| {
            let error_dto = ErrorDto::from_message("Cant delete todo".to_string());
            JsonResponse::InternalServerError(error_dto)
        })?
}

#[rustfmt::skip]
pub fn build_todo_router(app_state: AppState) -> Router {
    Router::new()
        .route("/", post(create_todo))
        .route("/{id}", get(get_todo_by_id).delete(delete_todo_by_id))
        .layer(middleware::from_fn_with_state(app_state.clone(), require_auth))
        .with_state(app_state)
}
