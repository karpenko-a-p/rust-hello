use axum::Router;
use axum::response::IntoResponse;
use axum::routing::get;

async fn greeting() -> impl IntoResponse {
    "Hello, World! Hello Rust!"
}

pub fn build_greeting_router() -> Router {
    Router::new().route("/", get(greeting))
}
