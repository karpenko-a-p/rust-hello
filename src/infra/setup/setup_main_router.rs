use crate::{
    features::{
        auth::{AuthRouterDoc, auth_router},
        todo::todo_router,
        user::{UserRouterDoc, user_router},
    },
    shared::contracts::AppState,
};
use axum::{Router, http::StatusCode};
use std::time::Duration;
use tower_http::{timeout::TimeoutLayer, trace::TraceLayer};
use utoipa::{
    Modify, OpenApi,
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
};
use utoipa_swagger_ui::SwaggerUi;

/// Аддон для авториазации в сваггере через Bearer JWT токен
struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            );
        }
    }
}

/// Главная настройка для openapi
#[derive(OpenApi)]
#[openapi(
     info(
         title = "Rust enterprise CRUD template",
         description = "Реализованы блоки для работы с пользователями и их тудушками, с базовой авторизацией через JWT и поддержкой access и refresh токенов",
         version = "1.0.0",
     ),
     modifiers(&SecurityAddon)
)]
struct MainOpenApiDoc;

/// Настройка главного роутера приложения
pub fn setup_main_router(state: AppState) -> Router {
    // Миддлвейр для логирования запросов
    let tracing_layer = TraceLayer::new_for_http();

    // Миддлвейр для таймаута запросов через 30 секундр
    let timeout_layer =
        TimeoutLayer::with_status_code(StatusCode::REQUEST_TIMEOUT, Duration::from_secs(30));

    // Настройка роуетра для отображения сваггера
    let mut openapi = MainOpenApiDoc::openapi();
    openapi.merge(UserRouterDoc::openapi());
    openapi.merge(AuthRouterDoc::openapi());
    let swagger_ui = SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", openapi);

    Router::new()
        .nest("/api/v1/auth", auth_router())
        .nest("/api/v1/users", user_router())
        .nest("/api/v1/todos", todo_router())
        .layer(tracing_layer)
        .layer(timeout_layer)
        .with_state(state)
        .merge(swagger_ui)
}
