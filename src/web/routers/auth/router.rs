use super::dtos::{UserAuthDto, UserDto};
use crate::entities::user::Role;
use crate::web::shared::AppState;
use crate::web::shared::traits::{ToJsonString, Validate};
use axum::extract::State;
use axum::http::header::AUTHORIZATION;
use axum::http::{Response, StatusCode};
use axum::response::IntoResponse;
use axum::routing::post;
use axum::{Json, Router};
use log::error;

#[axum::debug_handler]
async fn register(
    State(app): State<AppState>,
    Json(user_auth_dto): Json<UserAuthDto>,
) -> impl IntoResponse {
    if let Err(err) = user_auth_dto.validate() {
        return Response::builder()
            .status(StatusCode::BAD_REQUEST)
            .body(err.to_json_string())
            .unwrap();
    }

    let UserAuthDto { password, email } = user_auth_dto;

    if app
        .user_repo
        .check_user_exists_by_email(email.clone())
        .await
    {
        return Response::builder()
            .status(StatusCode::BAD_REQUEST)
            .body("User already exists".to_json_string())
            .unwrap();
    }

    let hashed_password = match app.password_service.hash(password) {
        Ok(hashed_password) => hashed_password,
        Err(error_message) => {
            error!("Internal password hash error: {error_message}");

            return Response::builder()
                .status(StatusCode::INTERNAL_SERVER_ERROR)
                .body("Internal Server error".to_json_string())
                .unwrap();
        }
    };

    let user = match app
        .user_repo
        .create_user(email, hashed_password, Role::User)
        .await
    {
        Ok(user) => user,
        Err(error_message) => {
            error!("Internal user creating error: {error_message}");

            return Response::builder()
                .status(StatusCode::INTERNAL_SERVER_ERROR)
                .body("Cant create new user".to_json_string())
                .unwrap();
        }
    };

    #[rustfmt::skip]
    let token = match app
        .jwt_service
        .encode(user.id, user.email.clone(), user.role.to_string())
    {
        Ok(token) => token,
        Err(error_message) => {
            error!("Internal jwt encode error: {error_message}");

            return Response::builder()
                .status(StatusCode::INTERNAL_SERVER_ERROR)
                .body("Internal Server error".to_json_string())
                .unwrap();
        }
    };

    Response::builder()
        .status(StatusCode::CREATED)
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .body(UserDto::from_user(user).to_json_string())
        .unwrap()
}

async fn login(
    State(app): State<AppState>,
    Json(user_auth_dto): Json<UserAuthDto>,
) -> impl IntoResponse {
    if let Err(err) = user_auth_dto.validate() {
        return Response::builder()
            .status(StatusCode::BAD_REQUEST)
            .body(err.to_json_string())
            .unwrap();
    }

    let UserAuthDto { password, email } = user_auth_dto;

    let user = match app.user_repo.get_user_by_email(email.clone()).await {
        Ok(user) => user,
        Err(_) => {
            return Response::builder()
                .status(StatusCode::NOT_FOUND)
                .body("User or password is incorrect".to_json_string())
                .unwrap();
        }
    };

    let db_password = match app.user_repo.get_password_by_email(email).await {
        Ok(password) => password,
        Err(_) => {
            return Response::builder()
                .status(StatusCode::NOT_FOUND)
                .body("User or password is incorrect".to_json_string())
                .unwrap();
        }
    };

    if !app.password_service.verify_password(password, db_password) {
        return Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body("User or password is incorrect".to_json_string())
            .unwrap();
    }

    #[rustfmt::skip]
    let token = match app
        .jwt_service
        .encode(user.id, user.email.clone(), user.role.to_string())
    {
        Ok(token) => token,
        Err(error_message) => {
            error!("Internal jwt encode error: {error_message}");

            return Response::builder()
                .status(StatusCode::INTERNAL_SERVER_ERROR)
                .body("Internal Server error".to_json_string())
                .unwrap();
        }
    };

    Response::builder()
        .status(StatusCode::CREATED)
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .body(UserDto::from_user(user).to_json_string())
        .unwrap()
}

pub fn build_auth_router(app_state: AppState) -> Router {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .with_state(app_state)
}
