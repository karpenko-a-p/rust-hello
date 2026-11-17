use redis::AsyncCommands;
use redis::{RedisError, aio::ConnectionManager};
use serde::Serialize;
use serde::de::DeserializeOwned;

/// Минута TTL
pub const CACHE_MINUTE: u64 = 60;

/// Час TTL
pub const CACHE_HOUR: u64 = CACHE_MINUTE * 60;

/// Ошибки при работе с кэшем
#[derive(thiserror::Error, Debug)]
pub enum CacheError {
    #[error("Запись по ключу в кэше не найдена")]
    NotFound,

    #[error("Внутренняя ошибка кэша")]
    Internal(#[from] RedisError),

    #[error("Некорретный формат установленного в кэше значения")]
    Invalid,
}

/// Помощник при работе с кэшем
#[derive(Clone)]
pub struct Cache {
    redis: ConnectionManager,
}

impl Cache {
    /// Создание помощьника для работы с кэшем
    pub fn new(redis: ConnectionManager) -> Cache {
        Self { redis }
    }

    /// Установка в кэш
    pub async fn set<T: Serialize>(
        &self,
        cache_key: &str,
        ttl: u64,
        value: &T,
    ) -> Result<(), CacheError> {
        let mut conn = self.redis.clone();

        let str_val = serde_json::to_string(value).map_err(|_| CacheError::Invalid)?;

        conn.set_ex::<_, _, ()>(cache_key, str_val, ttl).await?;

        Ok(())
    }

    /// Получение данных из кэша
    pub async fn get<T: DeserializeOwned>(&self, cache_key: &str) -> Result<T, CacheError> {
        let mut conn = self.redis.clone();

        let cached_val: Option<String> = conn.get(cache_key).await?;

        // Нет записи в кэше
        let Some(val_str) = cached_val else {
            return Err(CacheError::NotFound);
        };

        let Ok(value) = serde_json::from_str::<T>(&val_str) else {
            // Удаление невалидной записи
            conn.del::<_, ()>(cache_key).await?;
            return Err(CacheError::Invalid);
        };

        Ok(value)
    }

    /// Удаление значения из кэша
    pub async fn del(&self, cache_keys: &[String]) -> Result<(), CacheError> {
        let mut conn = self.redis.clone();

        conn.unlink::<_, ()>(cache_keys).await?;

        Ok(())
    }
}
