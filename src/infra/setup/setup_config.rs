use dotenvy::dotenv;
use std::{
    env,
    fmt::{Debug, Display},
    str::FromStr,
};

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
    env::var(name).unwrap_or_else(|e| panic!("Не установлена пременная \"{name}\": {e}"))
}

/// Получение переменной окружения как числового значения
fn env_number<T>(name: &str) -> T
where
    T: FromStr,
    T::Err: Debug + Display,
{
    env_string(name)
        .parse()
        .unwrap_or_else(|e| panic!("Не удалось преобразовать переменную \"{name}\": {e}"))
}

/// Чтение и предустановка переменных окружения
pub fn setup_config() -> Config {
    dotenv()
        .inspect_err(|e| tracing::info!(".env файл не был загружен: {e}"))
        .unwrap_or_default();

    Config {
        port: env_number("PORT"),
        database_url: env_string("DATABASE_URL"),
        cache_url: env_string("CACHE_URL"),
        jwt_secret: env_string("JWT_SECRET"),
        jwt_lifetime_minutes: env_number("JWT_LIFETIME_MINUTES"),
    }
}
