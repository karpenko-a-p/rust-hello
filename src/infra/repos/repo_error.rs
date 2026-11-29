use super::cache::CacheError;

/// Базовые возможные ошибки в репозитории
#[derive(thiserror::Error, Debug)]
pub enum RepoError {
    #[error("Внутренняя ошибка БД: {0}")]
    Db(#[from] sqlx::Error),

    #[error("Ошибка кэш: {0}")]
    Cache(#[from] CacheError),
}
