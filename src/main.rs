mod features;
mod infra;
mod setup_app_state;
mod setup_cache;
mod setup_config;
mod setup_db;
mod setup_shutdown_signal;
mod setup_tracing;
mod shared;

use crate::features::todo::todo_router;
use crate::features::user::user_router;
use crate::setup_app_state::setup_app_state;
use crate::setup_cache::setup_cache;
use crate::setup_config::setup_config;
use crate::setup_db::setup_db;
use crate::setup_shutdown_signal::setup_shutdown_signal;
use crate::setup_tracing::setup_tracing;
use axum::{Extension, Router};
use tokio::net::TcpListener;
use tower_http::trace::TraceLayer;

#[tokio::main]
async fn main() {
    let config = setup_config();

    let _guard_must_alive = setup_tracing();

    let pg_pool = setup_db(config.database_url).await;

    let redis = setup_cache(config.cache_url).await;

    let app_state = setup_app_state(
        pg_pool,
        redis,
        config.jwt_secret,
        config.jwt_token_life_time_hours,
    );

    let router = Router::new()
        .nest("/api/v1/auth", user_router(app_state.clone().into()))
        .nest("/api/v1/todos", todo_router(app_state.clone().into()))
        .layer(TraceLayer::new_for_http())
        .layer(Extension(app_state.jwt_service));

    let address = "0.0.0.0:3000";

    let listener = TcpListener::bind(address)
        .await
        .expect(&format!("Адрес {address} уже занят"));

    axum::serve(listener, router)
        .with_graceful_shutdown(setup_shutdown_signal())
        .await
        .inspect(|_| tracing::info!("Приложение запущено {address}"))
        .expect("Не удалось зупустить сервер");
}
