use super::todo_repo::TodoRepo;
use std::sync::Arc;

/// Сервисы и репозитории для фичи тудушеу
#[derive(Clone)]
pub struct TodoState {
    pub todo_repo: Arc<dyn TodoRepo>,
}
