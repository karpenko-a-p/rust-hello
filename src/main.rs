mod features;
mod infra;
mod shared;

use crate::infra::setup;

#[tokio::main]
async fn main() {
    let config = setup::config();

    let _guard_must_alive = setup::tracing();

    let pg_pool = setup::db(config.database_url).await;

    let redis = setup::cache(config.cache_url).await;

    let app_state = setup::app_state(
        pg_pool,
        redis,
        config.jwt_secret,
        config.jwt_lifetime_minutes,
    );

    let router = setup::main_router(app_state);

    let address = format!("127.0.0.1:{}", config.port);

    let listener = tokio::net::TcpListener::bind(address.as_str())
        .await
        .unwrap_or_else(|e| panic!("Ошибка при подключении к \"{address}\": {e}"));

    tracing::info!("Приложение запущено {address}");

    axum::serve(listener, router)
        .with_graceful_shutdown(setup::shutdown_signal())
        .await
        .expect("Не удалось зупустить сервер");
}
