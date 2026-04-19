use std::sync::Arc;
use crate::app::abstracts::TodoRepo;

#[derive(Clone)]
pub struct AppState {
    pub todo_repo: Arc<dyn TodoRepo>,
}
