use redis::Client;
use redis::aio::ConnectionManager;

pub async fn setup_cache(cache_url: String) -> ConnectionManager {
    let redis_client = Client::open(cache_url).expect("Cant connect to redis");

    ConnectionManager::new(redis_client)
        .await
        .expect("Cant create redis connection pool")
}
