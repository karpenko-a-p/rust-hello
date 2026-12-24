use crate::{
    features::auth::{CreateRefreshToken, RefreshToken, TokenRepo},
    shared::contracts::{RepoError, RepoResult},
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

/// Реализация репы TokenRepo
pub struct TokenRepoImpl {
    db: PgPool,
}

impl TokenRepoImpl {
    /// Создание репы
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}

/// Сущность рефреш токена хранимая в БД
#[derive(sqlx::FromRow)]
struct DbRefreshToken {
    id: i64,
    user_id: i64,
    family_id: Uuid,
    token_hash: String,
    revoked_at: Option<DateTime<Utc>>,
    expires_at: DateTime<Utc>,
    created_at: DateTime<Utc>,
}

impl From<DbRefreshToken> for RefreshToken {
    /// Маппинг сущности из БД к модели токена
    fn from(value: DbRefreshToken) -> Self {
        Self {
            id: value.id,
            user_id: value.user_id,
            family_id: value.family_id,
            hash: value.token_hash,
            revoked_at: value.revoked_at,
            expires_at: value.expires_at,
            created_at: value.created_at,
        }
    }
}

#[async_trait]
impl TokenRepo for TokenRepoImpl {
    async fn create(&self, dto: CreateRefreshToken) -> RepoResult<RefreshToken> {
        // Начало транзакциии
        let mut tx = self.db.begin().await?;

        // Если есть идентификатор серии, то нужно удалить предыдущие активвные токены
        if let Some(family_id) = dto.family_id {
            sqlx::query(
                "update refresh_tokens
                set revoked_at = now()
                where family_id = $1
                and revoked_at is null",
            )
            .bind(family_id)
            .execute(&mut *tx)
            .await?;
        }

        // Создание нового рефреш токена в БД (не кэшируем)
        let created_token = sqlx::query_as::<_, DbRefreshToken>(
            "insert into refresh_tokens (user_id, family_id, token_hash, expires_at)
            values ($1, coalesce($2, uuidv7()), $3, $4)
            returning id, user_id, family_id, token_hash, revoked_at, expires_at, created_at",
        )
        .bind(dto.user_id)
        .bind(dto.family_id)
        .bind(dto.token_hash)
        .bind(dto.expires_at)
        .fetch_one(&mut *tx)
        .await
        .map(RefreshToken::from)?;

        tx.commit().await?;

        Ok(created_token)
    }

    async fn get_by_hash(&self, token_hash: &str) -> RepoResult<Option<RefreshToken>> {
        // Создание рефреш токена по его хэшу (не кэшируем)
        sqlx::query_as::<_, DbRefreshToken>(
            "select id, user_id, family_id, token_hash, revoked_at, expires_at, created_at
             from refresh_tokens
             where token_hash = $1
             limit 1",
        )
        .bind(token_hash)
        .fetch_optional(&self.db)
        .await
        .map(|rt| rt.map(RefreshToken::from))
        .map_err(RepoError::Db)
    }

    async fn revoke_family(&self, family_id: Uuid) -> RepoResult<u64> {
        // Установка временеми отзыва по условию
        sqlx::query(
            "update refresh_tokens
            set revoked_at = now()
            where family_id = $1
            and revoked_at is null
            and expires_at > now()",
        )
        .bind(family_id)
        .execute(&self.db)
        .await
        .map(|r| r.rows_affected())
        .map_err(RepoError::Db)
    }

    async fn revoke_by_hash(&self, token_hash: &str) -> RepoResult<u64> {
        // Отзыв по хэшу
        sqlx::query(
            "update refresh_tokens
            set revoked_at = now()
            where token_hash = $1 and revoked_at is null",
        )
        .bind(token_hash)
        .execute(&self.db)
        .await
        .map(|r| r.rows_affected())
        .map_err(RepoError::Db)
    }
}
