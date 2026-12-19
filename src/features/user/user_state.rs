use super::user_repo::UserRepo;
use crate::shared::contracts::AppState;
use axum::extract::FromRef;
use std::sync::Arc;

/// Сервисы и репозитории для фичи пользователей
#[derive(Clone)]
pub struct UserState {
    pub user_repo: Arc<dyn UserRepo>,
}

impl FromRef<AppState> for UserState {
    fn from_ref(app_state: &AppState) -> Self {
        Self {
            user_repo: app_state.repos.user.clone(),
        }
    }
}
