use super::user::{Role, User};
use crate::infra::{
    db::*,
    repos::cache::{CACHE_HOUR, Cache},
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{PgPool, prelude::FromRow};

/// Репозиторий для работы с пользователями
#[async_trait]
pub trait UserRepo: Send + Sync {
    /// Создание нового пользователя
    async fn create(
        &self,
        email: &str,
        name: &str,
        password: &str,
        role: Role,
    ) -> Result<User, String>;

    /// Получение пользователя по идентификатору
    async fn get_by_id(&self, id: i64) -> Result<Option<User>, String>;

    /// Проверка существования пользователя по email
    async fn check_exists_by_email(&self, email: &str) -> Result<bool, String>;

    /// Получение пароля пользователя
    async fn get_with_password_by_email(
        &self,
        email: &str,
    ) -> Result<Option<(User, String)>, String>;

    /// Удаление пользователя по идентификатору
    async fn delete_by_id(&self, id: i64) -> Result<bool, String>;
}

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

/// Сущность пользователя c паролем в БД
#[derive(FromRow)]
struct DbUserWithPassword {
    #[sqlx(flatten)]
    pub user: DbUser,
    pub password: String,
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

#[async_trait]
impl UserRepo for UserRepoImpl {
    async fn create(
        &self,
        email: &str,
        name: &str,
        password: &str,
        role: Role,
    ) -> Result<User, String> {
        // Создание нового пользователя в БД
        let user = sqlx::query_as::<_, DbUser>(
            "insert into users (email, name, password, role) values ($1, $2, $3, $4)
            returning id, email, name, role, created_at",
        )
        .bind(email)
        .bind(name)
        .bind(password)
        .bind(UserRole::from(role))
        .fetch_one(&self.db)
        .await
        .map(User::from)
        .map_err(|err| err.to_string())?;

        // Сохранение нового пользователя в кэше
        self.cache
            .set(&format!("user:{}", &user.id), CACHE_HOUR, &user)
            .await
            .map_err(|e| e.to_string())?;

        Ok(user)
    }

    async fn get_by_id(&self, id: i64) -> Result<Option<User>, String> {
        let cache_key = format!("user:{}", &id);

        // Получение записи пользователя из кэша
        let user = self
            .cache
            .get::<Option<User>>(&cache_key)
            .await
            .map_err(|e| e.to_string());

        if user.is_ok() {
            return user;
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
        .map(|user| user.map(User::from))
        .map_err(|err| err.to_string())?;

        let Some(user) = user else {
            return Ok(None);
        };

        // Сохранение пользователя в кэше
        self.cache
            .set(&format!("user:{}", &user.id), CACHE_HOUR, &user)
            .await
            .map_err(|e| e.to_string())?;

        Ok(Some(user))
    }

    async fn check_exists_by_email(&self, email: &str) -> Result<bool, String> {
        // Получение флага существования пользователя из БД (без кэширования)
        sqlx::query_scalar("select exists(select 1 from users where email = $1 limit 1)")
            .bind(email)
            .fetch_one(&self.db)
            .await
            .map_err(|err| err.to_string())
    }

    async fn get_with_password_by_email(
        &self,
        email: &str,
    ) -> Result<Option<(User, String)>, String> {
        // Получение пользователя c паролем из БД (без кэширования)
        let user_with_pass = sqlx::query_as::<_, DbUserWithPassword>(
            "select id, email, name, role, created_at, password from users
            where email = $1
            limit 1",
        )
        .bind(email)
        .fetch_optional(&self.db)
        .await
        .map_err(|err| err.to_string());

        let Ok(Some(user_with_pass)) = user_with_pass else {
            return Ok(None);
        };

        let password = user_with_pass.password.clone();

        Ok(Some((User::from(user_with_pass.user), password)))
    }

    async fn delete_by_id(&self, id: i64) -> Result<bool, String> {
        // Удаление пользователя
        sqlx::query("delete from users whehe id = $1")
            .bind(id)
            .execute(&self.db)
            .await
            .map(|r| r.rows_affected() == 1)
            .map_err(|err| err.to_string())
    }
}
