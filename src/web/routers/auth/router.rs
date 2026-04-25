use super::dtos::{UserDto, UserRegisterDto};
use crate::entities::user::Role;
use crate::web::constants::cookies::JWT_COOKIE_NAME;
use crate::web::shared::AppState;
use crate::web::shared::traits::ToRes;
use crate::web::shared::traits::Validate;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::post;
use axum::{Json, Router};
use log::error;
use tower_cookies::{Cookie, Cookies};

async fn register(
    cookies: Cookies,
    State(app): State<AppState>,
    Json(user_register_dto): Json<UserRegisterDto>,
) -> impl IntoResponse {
    if let Err(err) = user_register_dto.validate() {
        return (StatusCode::BAD_REQUEST, err.to_res());
    }

    let UserRegisterDto { password, email } = user_register_dto;

    if app
        .user_repo
        .check_user_exists_by_email(email.clone())
        .await
    {
        return (StatusCode::BAD_REQUEST, "User already exists".to_res());
    }

    let hashed_password = match app.password_service.hash(password) {
        Ok(hashed_password) => hashed_password,
        Err(error_message) => {
            error!("Internal password hash error: {error_message}");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server error".to_res(),
            );
        }
    };

    let user = match app
        .user_repo
        .create_user(email, hashed_password, Role::User)
        .await
    {
        Ok(user) => user,
        Err(_) => return (StatusCode::BAD_REQUEST, "Cant create new user".to_res()),
    };

    #[rustfmt::skip]
    let token = match app
        .jwt_service
        .encode(user.id.clone(), user.email.clone(), user.role.to_string())
    {
        Ok(token) => token,
        Err(error_message) => {
            error!("Internal jwt encode error: {error_message}");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server error".to_res(),
            );
        }
    };

    // TODO improve with cookie service
    cookies.add(Cookie::new(JWT_COOKIE_NAME, token));

    (StatusCode::CREATED, UserDto::from_user(user).to_res())
}

async fn login() -> impl IntoResponse {}

async fn logout() -> impl IntoResponse {}

pub fn build_auth_router(app_state: AppState) -> Router {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/logout", post(logout))
        .with_state(app_state)
}
