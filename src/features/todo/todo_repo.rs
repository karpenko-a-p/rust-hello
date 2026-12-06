use super::todo::Todo;
use crate::infra::repos::{
    cache::{CACHE_HOUR, Cache},
    repo_error::RepoResult,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;

/// Репо для работы с тодушками
#[async_trait]
pub trait TodoRepo: Send + Sync {
    /// Создание новой тудушки
    async fn create(&self, title: &str, content: &str, owner_id: i64) -> RepoResult<Todo>;
}

/// Реализация репозитория TodoRepo
pub struct TodoRepoImpl {
    cache: Cache,
    db: PgPool,
}

impl TodoRepoImpl {
    /// Создание репы
    pub fn new(db: PgPool, cache: Cache) -> Self {
        Self { db, cache }
    }
}

/// Сущность туду в БД
#[derive(sqlx::FromRow)]
struct DbTodo {
    id: i64,
    title: String,
    content: String,
    completed: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<DbTodo> for Todo {
    /// Маппинг сущности из БД к модели туду
    fn from(value: DbTodo) -> Self {
        Self {
            id: value.id,
            title: value.title,
            content: value.content,
            completed: value.completed,
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}

/// Ключ кэшерования
fn todo_cache_key(id: &i64) -> String {
    format!("todo:{}", id)
}

#[async_trait]
impl TodoRepo for TodoRepoImpl {
    async fn create(&self, title: &str, content: &str, owner_id: i64) -> RepoResult<Todo> {
        let todo = sqlx::query_as::<_, DbTodo>(
            "insert into todos (owner_id, title, content)
            values ($1, $2, $3)
            returning id, owner_id, title, content, completed, created_at, updated_at",
        )
        .bind(owner_id)
        .bind(title)
        .bind(content)
        .fetch_one(&self.db)
        .await
        .map(Todo::from)?;

        self.cache
            .set(&todo_cache_key(&todo.id), CACHE_HOUR, &todo)
            .await?;

        Ok(todo)
    }
}
