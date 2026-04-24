use crate::web::shared::AppState;
use axum::extract::State;
use axum::response::IntoResponse;
use axum::routing::post;
use axum::{Json, Router};
use serde::Deserialize;

#[derive(Deserialize)]
struct UserRegisterDto {
    email: String,
    password: String,
}

async fn register(
    State(app): State<AppState>,
    Json(user_register_dto): Json<UserRegisterDto>,
) -> impl IntoResponse {
    "Auth"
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
