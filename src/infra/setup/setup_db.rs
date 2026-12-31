use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

/// Создание пула соединенией для БД postgres
pub async fn setup_db(database_url: String) -> PgPool {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(database_url.as_str())
        .await
        .unwrap_or_else(|e| panic!("Ошибка подключения к БД  \"{database_url}\": {e}"));

    // Обновление БД
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Ошибка при выполнении миграции");

    pool
}
