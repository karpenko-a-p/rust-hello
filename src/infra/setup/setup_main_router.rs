use crate::{
    features::{todo::todo_router, user::user_router},
    shared::contracts::AppState,
};
use axum::{Router, http::StatusCode};
use std::time::Duration;
use tower_http::{timeout::TimeoutLayer, trace::TraceLayer};

/// Настройка главного роутера приложения
pub fn setup_main_router(state: AppState) -> Router {
    // Миддлвейр для логирования запросов
    let tracing_layer = TraceLayer::new_for_http();

    // Миддлвейр для таймаута запросов через 30 секундр
    let timeout_layer =
        TimeoutLayer::with_status_code(StatusCode::REQUEST_TIMEOUT, Duration::from_secs(30));

    Router::new()
        .nest("/api/v1/auth", user_router())
        .nest("/api/v1/todos", todo_router())
        .layer(tracing_layer)
        .layer(timeout_layer)
        .with_state(state)
}
