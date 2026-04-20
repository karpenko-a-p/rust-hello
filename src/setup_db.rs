use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

pub async fn setup_db(database_url: String) -> PgPool {
    PgPoolOptions::new()
        .max_connections(5)
        .connect(database_url.as_str())
        .await
        .expect("Couldn't connect to postgres database")
}
