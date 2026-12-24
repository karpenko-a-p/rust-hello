use dotenvy::dotenv;
use std::{env, str::FromStr};

/// Переменные окружения (конфиг)
pub struct Config {
    pub port: u16,
    pub database_url: String,
    pub cache_url: String,
    pub jwt_secret: String,
    pub jwt_lifetime_minutes: u8,
}

/// Получение переменной окружения как строки
fn env_string(name: &str) -> String {
    env::var(name).expect(&format!("{name} not set"))
}

/// Получение переменной окружения как числового значения
fn env_number<T>(name: &str) -> T
where
    T: FromStr,
    T::Err: std::fmt::Debug,
{
    env_string(name)
        .parse()
        .expect(&format!("{name} cant parse"))
}

/// Чтение и предустановка переменных окружения
pub fn setup_config() -> Config {
    dotenv().expect("Не удалось загрузить .env файл");

    Config {
        port: env_number("PORT"),
        database_url: env_string("DATABASE_URL"),
        cache_url: env_string("CACHE_URL"),
        jwt_secret: env_string("JWT_SECRET"),
        jwt_lifetime_minutes: env_number("JWT_LIFETIME_MINUTES"),
    }
}
