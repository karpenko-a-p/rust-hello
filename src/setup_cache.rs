use redis::Client;
use redis::aio::{ConnectionManager, ConnectionManagerConfig};
use std::time::Duration;

pub async fn setup_cache(cache_url: String) -> ConnectionManager {
    let redis_client = Client::open(cache_url).expect("Cant connect to redis");

    let config = ConnectionManagerConfig::new()
        .set_connection_timeout(Some(Duration::from_millis(200)))
        .set_response_timeout(Some(Duration::from_millis(200)))
        .set_number_of_retries(2)
        .set_min_delay(Duration::from_millis(50))
        .set_max_delay(Duration::from_secs(1))
        .set_exponent_base(2.0);

    ConnectionManager::new_with_config(redis_client, config)
        .await
        .expect("Cant create redis connection pool")
}
