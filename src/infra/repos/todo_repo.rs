use crate::app::repos::shared::RepoError;
use crate::app::repos::todo_repo::TodoRepo as AbstractTodoRepo;
use crate::entities::todo::Todo;
use async_trait::async_trait;
use redis::AsyncCommands;
use redis::aio::ConnectionManager;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

pub struct TodoRepo {
    db_pool: PgPool,
    redis: ConnectionManager,
}

impl TodoRepo {
    pub fn new(db_pool: PgPool, redis: ConnectionManager) -> TodoRepo {
        TodoRepo { db_pool, redis }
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

    async fn get_todo_by_id(&self, id: i64) -> Result<Todo, RepoError> {
        let mut conn = self.redis.clone();

        let cache_key = format!("todo:{}", id);

        let db_todo = conn
            .get::<_, String>(cache_key.clone())
            .await
            .map_err(|err| RepoError::CacheErr(err.to_string()));

        if db_todo.is_ok() {
            return Ok(serde_json::from_str::<DbTodo>(&db_todo?)
                .map_err(|err| RepoError::CacheErr(err.to_string()))?
                .map_to_model());
        }

        let db_todo = sqlx::query_as::<_, DbTodo>("select * from todos where id = $1 limit 1")
            .bind(id)
            .fetch_one(&self.db_pool)
            .await
            .map_err(|err| RepoError::DbErr(err.to_string()))?;

        let db_todo_clone = db_todo.clone();

        tokio::spawn(async move {
            let todo_str = serde_json::to_string(&db_todo_clone);

            if todo_str.is_ok() {
                conn.set_ex::<_, _, ()>(cache_key, todo_str.unwrap(), 60 * 60)
                    .await
                    .unwrap();
            }
        });

        Ok(db_todo.map_to_model())
    }

    async fn delete_todo_by_id(&self, id: i64) -> Result<(), RepoError> {
        sqlx::query("delete from todos where id = $1")
            .bind(id)
            .execute(&self.db_pool)
            .await
            .map_err(|err| RepoError::DbErr(err.to_string()))?;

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
