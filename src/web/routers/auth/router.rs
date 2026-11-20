use super::dtos::{UserAuthDto, UserDto};
use crate::entities::user::Role;
use crate::web::shared::AppState;
use crate::web::shared::traits::Validate;
use crate::web::shared::utils::JsonResponse;
use axum::extract::State;
use axum::http::header::AUTHORIZATION;
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::routing::post;
use axum::{Json, Router};

async fn register(
    State(AppState {
        user_repo,
        password_service,
        jwt_service,
        ..
    }): State<AppState>,
    Json(user_auth_dto): Json<UserAuthDto>,
) -> impl IntoResponse {
    if let Err(err) = user_auth_dto.validate() {
        return Err(JsonResponse::BadRequest(err));
    }

    let UserAuthDto { password, email } = user_auth_dto;

    if user_repo.check_user_exists_by_email(email.clone()).await {
        return Err(JsonResponse::BadRequest("User already exists".to_string()));
    }

    let hashed_password = password_service.hash(password).map_err(|err| {
        tracing::error!("Internal password hash error: {err}");
        JsonResponse::InternalServerError("Internal Server error".to_string())
    })?;

    let user = user_repo
        .create_user(email, hashed_password, Role::User)
        .await
        .map_err(|err| {
            tracing::error!("Internal user creating error: {err}");
            JsonResponse::InternalServerError("Cant create new user".to_string())
        })?;

    let token = jwt_service
        .encode(user.id, user.email.clone(), user.role.clone())
        .map_err(|err| {
            tracing::error!("Internal jwt encode error: {err}");
            JsonResponse::InternalServerError("Internal Server error".to_string())
        })?;

    let mut headers = HeaderMap::new();
    headers.insert(AUTHORIZATION, format!("Bearer {token}").parse().unwrap());

    Ok((StatusCode::CREATED, headers, Json(UserDto::from_user(user))))
}

async fn login(
    State(AppState {
        user_repo,
        password_service,
        jwt_service,
        ..
    }): State<AppState>,
    Json(user_auth_dto): Json<UserAuthDto>,
) -> impl IntoResponse {
    if let Err(err) = user_auth_dto.validate() {
        return Err(JsonResponse::BadRequest(err));
    }

    let UserAuthDto { password, email } = user_auth_dto;

    let user = user_repo
        .get_user_by_email(email.clone())
        .await
        .map_err(|_| JsonResponse::NotFound("User or password is incorrect".to_string()))?;

    let db_password = user_repo
        .get_password_by_email(email)
        .await
        .map_err(|_| JsonResponse::NotFound("User or password is incorrect".to_string()))?;

    if !password_service.verify_password(password, db_password) {
        return Err(JsonResponse::NotFound(
            "User or password is incorrect".to_string(),
        ));
    }

    let token = jwt_service
        .encode(user.id, user.email.clone(), user.role.clone())
        .map_err(|err| {
            tracing::error!("Internal jwt encode error: {err}");
            JsonResponse::InternalServerError("Internal Server error".to_string())
        })?;

    let mut headers = HeaderMap::new();
    headers.insert(AUTHORIZATION, format!("Bearer {token}").parse().unwrap());

    Ok((StatusCode::OK, headers, Json(UserDto::from_user(user))))
}

pub fn build_auth_router(app_state: AppState) -> Router {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .with_state(app_state)
}
