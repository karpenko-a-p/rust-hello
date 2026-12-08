use dotenvy::dotenv;
use std::env;

/// Переменные окружения (конфиг)
pub struct Config {
    pub port: u16,
    pub database_url: String,
    pub cache_url: String,
    pub jwt_secret: String,
    pub jwt_token_life_time_hours: u8,
}

/// Чтение и предустановка переменных окружения
pub fn setup_config() -> Config {
    dotenv().expect("Не удалось загрузить .env файл");

    Config {
        port: env::var("PORT")
            .expect("PORT not set")
            .parse()
            .expect("PORT cant parse"),
        database_url: env::var("DATABASE_URL").expect("DATABASE_URL not set"),
        cache_url: env::var("CACHE_URL").expect("CACHE_URL not set"),
        jwt_secret: env::var("JWT_SECRET").expect("JWT_SECRET not set"),
        jwt_token_life_time_hours: env::var("JWT_TOKEN_LIFETIME_HOURS")
            .expect("JWT_TOKEN_LIFETIME_HOURS not set")
            .parse()
            .expect("JWT_TOKEN_LIFETIME_HOURS cant parse"),
    }
}
