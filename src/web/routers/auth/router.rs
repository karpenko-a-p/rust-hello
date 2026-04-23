use crate::web::shared::AppState;
use axum::Router;
use axum::response::IntoResponse;
use axum::routing::post;

async fn register() -> impl IntoResponse {}
async fn login() -> impl IntoResponse {}
async fn logout() -> impl IntoResponse {}

pub fn build_auth_router(app_state: AppState) -> Router {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/logout", post(logout))
        .with_state(app_state)
}
