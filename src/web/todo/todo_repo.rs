use crate::app::abstracts::{Error, TodoRepo as AbstractTodoRepo};
use crate::entities::Todo;
use async_trait::async_trait;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

pub struct TodoRepo {
    db_pool: PgPool,
}

impl TodoRepo {
    pub fn new(db_pool: PgPool) -> TodoRepo {
        TodoRepo { db_pool }
    }
}

#[derive(FromRow)]
struct DbTodo {
    id: String, // fixme: in DB its a big serial (error)
    message: String,
}

impl DbTodo {
    fn map_to_model(&self) -> Todo {
        Todo {
            id: self.id.clone(),
            message: self.message.clone(),
        }
    }
}

#[async_trait]
impl AbstractTodoRepo for TodoRepo {
    async fn create_todo(&self, message: String) -> Result<Todo, Error> {
        let db_todo = sqlx::query_as::<_, DbTodo>(
            "insert into todos (id, message) values ($1, $2) returning *",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(message)
        .fetch_one(&self.db_pool)
        .await
        .map_err(|db_err| Error(db_err.to_string()))?;

        Ok(db_todo.map_to_model())
    }

    async fn get_todo_by_id(&self, id: String) -> Result<Todo, Error> {
        sqlx::query_as::<_, DbTodo>("select * from todos where id = $1 limit 1")
            .bind(id)
            .fetch_one(&self.db_pool)
            .await
            .and_then(|db_todo| Ok(db_todo.map_to_model()))
            .map_err(|db_err| Error(db_err.to_string()))
    }

    async fn delete_todo_by_id(&self, id: String) -> Result<(), Error> {
        sqlx::query("delete from todos where id = $1")
            .bind(id)
            .execute(&self.db_pool)
            .await
            .map_err(|db_err| Error(db_err.to_string()))?;

        Ok(())
    }
}
