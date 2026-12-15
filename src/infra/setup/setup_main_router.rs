use crate::{
    features::{
        todo::todo_router,
        user::{UserRouterDoc, user_router},
    },
    shared::contracts::AppState,
};
use axum::{Router, http::StatusCode};
use std::time::Duration;
use tower_http::{timeout::TimeoutLayer, trace::TraceLayer};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

/// Настройка главного роутера приложения
pub fn setup_main_router(state: AppState) -> Router {
    // Миддлвейр для логирования запросов
    let tracing_layer = TraceLayer::new_for_http();

    // Миддлвейр для таймаута запросов через 30 секундр
    let timeout_layer =
        TimeoutLayer::with_status_code(StatusCode::REQUEST_TIMEOUT, Duration::from_secs(30));

    // Настройка роуетра для отображения сваггера
    let swagger_ui =
        SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", UserRouterDoc::openapi());

    Router::new()
        .nest("/api/v1/users", user_router())
        .nest("/api/v1/todos", todo_router())
        .layer(tracing_layer)
        .layer(timeout_layer)
        .with_state(state)
        .merge(swagger_ui)
}
