use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

/// Создание пула соединенией для БД postgres
pub async fn setup_db(database_url: String) -> PgPool {
    PgPoolOptions::new()
        .max_connections(5)
        .connect(database_url.as_str())
        .await
        .expect(&format!("Ошибка подключения к БД по url: {database_url}"))
}
