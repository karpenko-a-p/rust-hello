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
        config.jwt_token_life_time_hours,
    );

    let router = setup::main_router(app_state);

    let address = format!("0.0.0.0:{}", config.port);

    let listener = tokio::net::TcpListener::bind(address.as_str())
        .await
        .expect(&format!("Адрес {address} уже занят"));

    axum::serve(listener, router)
        .with_graceful_shutdown(setup::shutdown_signal())
        .await
        .inspect(|_| tracing::info!("Приложение запущено {address}"))
        .expect("Не удалось зупустить сервер");
}
