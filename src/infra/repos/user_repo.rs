use crate::app::repos::user_repo::UserRepo as AbstractUserRepo;
use crate::app::shared::error_message::ErrorMessage;
use crate::entities::user::{Role, User};
use async_trait::async_trait;
use chrono::NaiveDateTime;
use redis::aio::ConnectionManager;
use sqlx::PgPool;

pub struct UserRepo {
    db_pool: PgPool,
    redis: ConnectionManager,
}

impl UserRepo {
    pub fn new(db_pool: PgPool, redis: ConnectionManager) -> Self {
        Self { db_pool, redis }
    }
}

#[derive(sqlx::Type)]
#[sqlx(type_name = "user_role")]
enum DbRole {
    Admin,
    User,
}

impl DbRole {
    fn from_user_role(role: Role) -> Self {
        match role {
            Role::Admin => DbRole::Admin,
            Role::User => DbRole::User,
        }
    }

    fn to_user_role(self) -> Role {
        match self {
            DbRole::Admin => Role::Admin,
            DbRole::User => Role::User,
        }
    }
}

#[derive(sqlx::FromRow)]
struct DbUser {
    pub id: i64,
    pub email: String,
    pub role: DbRole,
    pub create_date: NaiveDateTime,
}

impl DbUser {
    fn to_user(self) -> User {
        User {
            id: self.id,
            email: self.email,
            create_date: self.create_date,
            role: self.role.to_user_role(),
        }
    }
}

#[async_trait]
impl AbstractUserRepo for UserRepo {
    async fn create_user(
        &self,
        email: String,
        password: String,
        role: Role,
    ) -> Result<User, ErrorMessage> {
        sqlx::query_as::<_, DbUser>(
            "insert into users (email, password, role) values ($1, $2, $3)
            returning id, email, role, create_date",
        )
        .bind(email)
        .bind(password)
        .bind(DbRole::from_user_role(role))
        .fetch_one(&self.db_pool)
        .await
        .and_then(|created_db_user| Ok(created_db_user.to_user()))
        .map_err(|err| err.to_string())
    }

    async fn get_user_by_id(&self, id: i64) -> Result<User, ErrorMessage> {
        sqlx::query_as::<_, DbUser>(
            "select id, email, role, create_date from users where id = $1 limit 1",
        )
        .bind(id)
        .fetch_one(&self.db_pool)
        .await
        .and_then(|db_user| Ok(db_user.to_user()))
        .map_err(|err| err.to_string())
    }

    async fn get_user_by_email(&self, email: String) -> Result<User, ErrorMessage> {
        sqlx::query_as::<_, DbUser>(
            "select id, email, role, create_date from users where email = $1 limit 1",
        )
        .bind(email)
        .fetch_one(&self.db_pool)
        .await
        .and_then(|db_user| Ok(db_user.to_user()))
        .map_err(|err| err.to_string())
    }

    async fn update_user_email_by_id(
        &self,
        id: i64,
        new_email: String,
    ) -> Result<(), ErrorMessage> {
        sqlx::query("update users set email = $1 where id = $2")
            .bind(new_email)
            .bind(id)
            .execute(&self.db_pool)
            .await
            .and_then(|_| Ok(()))
            .map_err(|err| err.to_string())
    }

    async fn update_user_password_by_id(
        &self,
        id: i64,
        new_password: String,
    ) -> Result<(), ErrorMessage> {
        sqlx::query("update users set password = $1 where id = $2")
            .bind(new_password)
            .bind(id)
            .execute(&self.db_pool)
            .await
            .and_then(|_| Ok(()))
            .map_err(|err| err.to_string())
    }

    async fn delete_user_by_id(&self, id: i64) -> Result<(), ErrorMessage> {
        sqlx::query("delete from users where id = $1")
            .bind(id)
            .execute(&self.db_pool)
            .await
            .and_then(|_| Ok(()))
            .map_err(|err| err.to_string())
    }

    async fn check_user_exists_by_email(&self, email: String) -> bool {
        sqlx::query_scalar::<_, bool>("select 1::bool from users where email = $1 limit 1")
            .bind(email)
            .fetch_one(&self.db_pool)
            .await
            .unwrap_or(false)
    }

    async fn get_password_by_email(&self, email: String) -> Result<String, String> {
        sqlx::query_scalar::<_, String>("select password from users where email = $1 limit 1")
            .bind(email)
            .fetch_one(&self.db_pool)
            .await
            .map_err(|err| err.to_string())
    }
}
