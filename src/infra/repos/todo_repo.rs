use crate::app::repos::todo_repo::TodoRepo as AbstractTodoRepo;
use crate::entities::todo::Todo;
use crate::infra::repos::cache::Cache;
use crate::{app::repos::shared::RepoError, infra::repos::cache::CACHE_HOUR};
use async_trait::async_trait;
use redis::aio::ConnectionManager;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

pub struct TodoRepo {
    db_pool: PgPool,
    cache: Cache,
}

impl TodoRepo {
    pub fn new(db_pool: PgPool, redis: ConnectionManager) -> TodoRepo {
        TodoRepo {
            db_pool,
            cache: Cache::new(redis),
        }
    }
}

#[derive(FromRow, Deserialize, Serialize, Clone)]
struct DbTodo {
    id: i64,
    owner_id: i64,
    message: String,
}

impl DbTodo {
    fn map_to_model(&self) -> Todo {
        Todo {
            id: self.id,
            owner_id: self.owner_id,
            message: self.message.clone(),
        }
    }
}

#[async_trait]
impl AbstractTodoRepo for TodoRepo {
    async fn create_todo(&self, owner_id: i64, message: String) -> Result<Todo, RepoError> {
        let db_todo = sqlx::query_as::<_, DbTodo>(
            "insert into todos (message, owner_id) values ($1, $2) returning *",
        )
        .bind(message)
        .bind(owner_id)
        .fetch_one(&self.db_pool)
        .await
        .map_err(|err| RepoError::DbErr(err.to_string()))?;

        Ok(db_todo.map_to_model())
    }

    async fn get_todo_by_id(&self, id: i64) -> Result<Option<Todo>, RepoError> {
        let cache_key = format!("todo:{}", id);

        let db_todo = self.cache.get::<Option<DbTodo>>(&cache_key).await;

        if let Ok(db_todo) = db_todo {
            return Ok(db_todo.map(|db_todo| db_todo.map_to_model()));
        }

        let db_todo = sqlx::query_as::<_, DbTodo>("select * from todos where id = $1 limit 1")
            .bind(id)
            .fetch_optional(&self.db_pool)
            .await
            .map_err(|err| RepoError::DbErr(err.to_string()))?;

        let db_todo_clone = db_todo.clone();
        let cache = self.cache.clone();

        tokio::spawn(async move {
            cache.set(&cache_key, CACHE_HOUR, &db_todo_clone).await.unwrap_or_else(|e| {
                tracing::warn!(error = %e, "[get_todo_by_id] Не удалось сохранить запись в кэш");
            });
        });

        Ok(db_todo.map(|db_todo| db_todo.map_to_model()))
    }

    async fn delete_todo_by_id(&self, id: i64) -> Result<(), RepoError> {
        sqlx::query("delete from todos where id = $1")
            .bind(id)
            .execute(&self.db_pool)
            .await
            .map_err(|err| RepoError::DbErr(err.to_string()))?;

        self.cache
            .del(&[format!("todo:{}", id)])
            .await
            .unwrap_or_else(|e| {
                tracing::warn!(error = %e, "[delete_todo_by_id] Не удалось удалить запись из кэша");
            });

        Ok(())
    }

    async fn get_todo_owner_id(&self, id: i64) -> Result<i64, RepoError> {
        sqlx::query_scalar("select owner_id from todos where id = $1")
            .bind(id)
            .fetch_one(&self.db_pool)
            .await
            .map_err(|db_err| RepoError::DbErr(db_err.to_string()))
    }
}
