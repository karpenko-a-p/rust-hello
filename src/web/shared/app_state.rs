use crate::app::abstracts::{JwtService, TodoRepo};
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub todo_repo: Arc<dyn TodoRepo>,
    pub jwt_service: Arc<dyn JwtService>,
}
