use super::todo_repo::TodoRepo;
use crate::shared::contracts::AppState;
use axum::extract::FromRef;
use std::sync::Arc;

/// Сервисы и репозитории для фичи тудушеу
#[derive(Clone)]
pub struct TodoState {
    pub todo_repo: Arc<dyn TodoRepo>,
}

impl FromRef<AppState> for TodoState {
    fn from_ref(app_state: &AppState) -> Self {
        Self {
            todo_repo: app_state.repos.todo.clone(),
        }
    }
}
