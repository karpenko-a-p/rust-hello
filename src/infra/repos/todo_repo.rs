use crate::app::repos::todo_repo::TodoRepo as AbstractTodoRepo;
use crate::app::shared::error_message::ErrorMessage;
use crate::entities::todo::Todo;
use async_trait::async_trait;
use redis::aio::ConnectionManager;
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

#[derive(FromRow)]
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
    async fn create_todo(&self, owner_id: i64, message: String) -> Result<Todo, ErrorMessage> {
        let db_todo = sqlx::query_as::<_, DbTodo>(
            "insert into todos (message, owner_id) values ($1, $2) returning *",
        )
        .bind(message)
        .bind(owner_id)
        .fetch_one(&self.db_pool)
        .await
        .map_err(|db_err| db_err.to_string())?;

        Ok(db_todo.map_to_model())
    }

    async fn get_todo_by_id(&self, id: i64) -> Result<Todo, ErrorMessage> {
        sqlx::query_as::<_, DbTodo>("select * from todos where id = $1 limit 1")
            .bind(id)
            .fetch_one(&self.db_pool)
            .await
            .and_then(|db_todo| Ok(db_todo.map_to_model()))
            .map_err(|db_err| db_err.to_string())
    }

    async fn delete_todo_by_id(&self, id: i64) -> Result<(), ErrorMessage> {
        sqlx::query("delete from todos where id = $1")
            .bind(id)
            .execute(&self.db_pool)
            .await
            .map_err(|db_err| db_err.to_string())?;

        Ok(())
    }

    async fn get_todo_owner_id(&self, id: i64) -> Result<i64, ErrorMessage> {
        sqlx::query_scalar("select owner_id from todos where id = $1")
            .bind(id)
            .fetch_one(&self.db_pool)
            .await
            .map_err(|db_err| db_err.to_string())
    }
}
