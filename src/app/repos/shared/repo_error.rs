use thiserror::Error;

#[derive(Error, Debug)]
pub enum RepoError {
    #[error("Cache err: {0}")]
    CacheErr(#[from] redis::RedisError),

    #[error("Database err: {0}")]
    DbErr(String),

    #[error("Serder err: {0}")]
    SerdeErr(#[from] serde_json::Error),
}
