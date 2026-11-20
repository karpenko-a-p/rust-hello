mod app;
mod entities;
mod infra;
mod setup_app_state;
mod setup_cache;
mod setup_config;
mod setup_db;
mod setup_shutdown_signal;
mod setup_tracing;
mod web;

use crate::setup_app_state::setup_app_state;
use crate::setup_cache::setup_cache;
use crate::setup_config::setup_config;
use crate::setup_db::setup_db;
use crate::setup_shutdown_signal::setup_shutdown_signal;
use crate::setup_tracing::setup_tracing;
use crate::web::routers::auth::build_auth_router;
use crate::web::routers::todo::build_todo_router;
use axum::Router;
use tokio::net::TcpListener;
use tower_http::trace::TraceLayer;

#[tokio::main]
async fn main() {
    let config = setup_config();

    let _guard_must_alive = setup_tracing();

    let db_pool = setup_db(config.database_url).await;

    let redis = setup_cache(config.cache_url).await;

    let app_state = setup_app_state(
        db_pool,
        redis,
        config.jwt_secret,
        config.jwt_token_life_time_hours,
    );

    let router = Router::new()
        .nest("/api/v1/auth", build_auth_router(app_state.clone()))
        .nest("/api/v1/todos", build_todo_router(app_state.clone()))
        .layer(TraceLayer::new_for_http());

    let address = "0.0.0.0:3000";

    let listener = TcpListener::bind(address)
        .await
        .expect(format!("Can't listen adress {address}").as_str());

    tracing::info!("Listening on {address}");

    axum::serve(listener, router)
        .with_graceful_shutdown(setup_shutdown_signal())
        .await
        .expect("Can't start server");

    tracing::info!("Application stopped");
}
