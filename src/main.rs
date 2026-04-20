mod app;
mod setup_config;
mod db;
mod entities;
mod web;

use crate::setup_config::setup_config;
use crate::db::create_db_pool;
use crate::web::greeting::build_greeting_router;
use crate::web::todo::{TodoRepo, build_todo_router};
use axum::Router;
use std::sync::Arc;
use tokio::net::TcpListener;
use web::shared::AppState;

#[tokio::main]
async fn main() {
    let config = setup_config();

    let db_pool = create_db_pool(config.database_url).await;

    let app_state = AppState {
        todo_repo: Arc::new(TodoRepo::new(db_pool.clone())),
    };

    let router = Router::new()
        .nest("/api/v1/greetings", build_greeting_router())
        .nest("/api/v1/todos", build_todo_router(app_state.clone()));

    let address = "0.0.0.0:3000";

    let listener = TcpListener::bind(address)
        .await
        .expect(format!("Can't listen adress {address}").as_str());

    println!("Listening on {address}");

    axum::serve(listener, router)
        .await
        .expect("Can't start server");
}
