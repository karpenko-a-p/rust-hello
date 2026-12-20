use crate::{
    features::{
        auth::{self, UserShortInfo},
        user::{self, User},
    },
    infra::repos::{
        cache::{CACHE_HOUR, Cache},
        db::UserRole,
    },
    shared::contracts::{RepoError, RepoResult, Role},
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{PgPool, prelude::FromRow};

/// Реализация репозитория UserRepo
pub struct UserRepoImpl {
    cache: Cache,
    db: PgPool,
}

impl UserRepoImpl {
    /// Создание репы
    pub fn new(db: PgPool, cache: Cache) -> Self {
        Self { db, cache }
    }
}

/// Role => UserRole
impl From<Role> for UserRole {
    fn from(value: Role) -> Self {
        match value {
            Role::Admin => UserRole::Admin,
            Role::User => UserRole::User,
        }
    }
}

/// UserRole => Role
impl From<UserRole> for Role {
    fn from(value: UserRole) -> Role {
        match value {
            UserRole::Admin => Role::Admin,
            UserRole::User => Role::User,
        }
    }
}

/// Сущность пользователя в БД
#[derive(FromRow)]
struct DbUser {
    pub id: i64,
    pub email: String,
    pub name: String,
    pub role: UserRole,
    pub created_at: DateTime<Utc>,
}

impl From<DbUser> for User {
    /// Маппинг сущности из БД к модели пользователя
    fn from(value: DbUser) -> Self {
        User {
            id: value.id,
            email: value.email,
            name: value.name,
            created_at: value.created_at,
            role: value.role.into(),
        }
    }
}

/// Сущность пользователя в БД (сокращенная)
#[derive(FromRow)]
struct DbUserShortInfo {
    pub id: i64,
    pub email: String,
    pub role: UserRole,
    pub passwrod: String,
}

impl From<DbUserShortInfo> for UserShortInfo {
    /// Маппинг сущности из БД к сокращенным данных пользователя
    fn from(value: DbUserShortInfo) -> Self {
        Self {
            id: value.id,
            email: value.email,
            role: value.role.into(),
            password: value.passwrod,
        }
    }
}

/// Ключ кэшерования
fn user_cache_key(user_id: &i64) -> String {
    format!("user:{}", user_id)
}

#[async_trait]
impl auth::UserRepo for UserRepoImpl {
    async fn create(&self, email: &str, name: &str, password: &str, role: Role) -> RepoResult<i64> {
        // Создание нового пользователя в БД
        let user = sqlx::query_as::<_, DbUser>(
            "insert into users (email, name, password, role)
            values ($1, $2, $3, $4)
            returning id, email, name, role, created_at",
        )
        .bind(email)
        .bind(name)
        .bind(password)
        .bind(UserRole::from(role))
        .fetch_one(&self.db)
        .await
        .map(User::from)?;

        // Сохранение нового пользователя в кэше
        self.cache
            .set(&user_cache_key(&user.id), CACHE_HOUR, &user)
            .await?;

        Ok(user.id)
    }

    async fn check_exists_by_email(&self, email: &str) -> RepoResult<bool> {
        // Получение флага существования пользователя из БД (без кэширования)
        sqlx::query_scalar("select exists(select 1 from users where email = $1 limit 1)")
            .bind(email)
            .fetch_one(&self.db)
            .await
            .map_err(RepoError::Db)
    }

    async fn get_by_email(&self, email: &str) -> RepoResult<Option<UserShortInfo>> {
        // Получение сокращеных данных пользователя из БД (без кэширования)
        sqlx::query_as::<_, DbUserShortInfo>(
            "select id, email, role, password from users
            where email = $1
            limit 1",
        )
        .bind(email)
        .fetch_optional(&self.db)
        .await
        .map(|u| u.map(UserShortInfo::from))
        .map_err(RepoError::Db)
    }

    async fn get_by_id(&self, id: i64) -> RepoResult<Option<UserShortInfo>> {
        // Получение сокращеных данных пользователя из БД по ID (без кэширования)
        sqlx::query_as::<_, DbUserShortInfo>(
            "select id, email, role, password from users
            where id = $1
            limit 1",
        )
        .bind(id)
        .fetch_optional(&self.db)
        .await
        .map(|u| u.map(UserShortInfo::from))
        .map_err(RepoError::Db)
    }
}

#[async_trait]
impl user::UserRepo for UserRepoImpl {
    async fn get_by_id(&self, id: i64) -> RepoResult<Option<User>> {
        let cache_key = &user_cache_key(&id);

        // Получение записи пользователя из кэша
        let user = self.cache.get::<Option<User>>(cache_key).await;

        if let Ok(user) = user {
            return Ok(user);
        }

        // Получение пользователя из БД
        let user = sqlx::query_as::<_, DbUser>(
            "select id, email, name, role, created_at from users
            where id = $1
            limit 1",
        )
        .bind(id)
        .fetch_optional(&self.db)
        .await
        .map(|user| user.map(User::from))?;

        let Some(user) = user else {
            return Ok(None);
        };

        // Сохранение пользователя в кэше
        self.cache.set(cache_key, CACHE_HOUR, &user).await?;

        Ok(Some(user))
    }

    async fn delete_by_id(&self, id: i64) -> RepoResult<bool> {
        // Удаление пользователя
        let rows_deleted = sqlx::query("delete from users where id = $1")
            .bind(id)
            .execute(&self.db)
            .await
            .map(|r| r.rows_affected())?;

        if rows_deleted != 1 {
            return Ok(false);
        }

        self.cache.del(&user_cache_key(&id)).await?;

        Ok(true)
    }
}
