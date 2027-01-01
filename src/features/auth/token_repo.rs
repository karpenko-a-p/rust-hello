use crate::{features::auth::refresh_token::RefreshToken, shared::contracts::RepoResult};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Данные для созданяи нового токена
pub struct CreateRefreshToken {
    pub user_id: i64,
    pub family_id: Option<Uuid>,
    pub token_hash: String,
    pub expires_at: DateTime<Utc>,
}

/// Репо для работы с токенами
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait TokenRepo: Send + Sync {
    /// Создание записи с рефреш токеном
    async fn create(&self, dto: CreateRefreshToken) -> RepoResult<RefreshToken>;

    /// Получение токена по его хэшу
    async fn get_by_hash(&self, token_hash: &str) -> RepoResult<Option<RefreshToken>>;

    /// Отзыв всех токенов по текущей серии
    async fn revoke_family(&self, family_id: Uuid) -> RepoResult<u64>;

    /// Отзыв токена по хэшу
    async fn revoke_by_hash(&self, token_hash: &str) -> RepoResult<u64>;
}
