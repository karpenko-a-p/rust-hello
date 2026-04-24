use crate::app::repos::todo_repo::TodoRepo as AbstractTodoRepo;
use crate::app::shared::error_message::ErrorMessage;
use crate::entities::todo::Todo;
use async_trait::async_trait;
use sqlx::{FromRow, PgPool};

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
    id: i64,
    message: String,
}

impl DbTodo {
    fn map_to_model(&self) -> Todo {
        Todo {
            id: self.id,
            message: self.message.clone(),
        }
    }
}

#[async_trait]
impl AbstractTodoRepo for TodoRepo {
    async fn create_todo(&self, message: String) -> Result<Todo, ErrorMessage> {
        let db_todo =
            sqlx::query_as::<_, DbTodo>("insert into todos (message) values ($1) returning *")
                .bind(message)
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
}
