use sqlx::SqlitePool;
use sqlx::sqlite::SqliteConnectOptions;

pub async fn create_db_pool(database_url: String) -> SqlitePool {
    let db_connect_options = SqliteConnectOptions::new()
        .filename(database_url)
        .create_if_missing(true);

    let db_pool = SqlitePool::connect_with(db_connect_options)
        .await
        .expect("Couldn't connect to SQLite database");

    sqlx::query(
        "create table if not exists todos (
            id text primary key,
            message text not null
        );",
    )
    .execute(&db_pool)
    .await
    .expect("Couldn't create tables");

    db_pool
}
