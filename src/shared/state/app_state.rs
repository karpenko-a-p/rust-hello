use crate::{
    features::{todo::TodoRepo, user::UserRepo},
    infra::services::{JwtService, PasswordService},
};
use std::sync::Arc;

/// Репозитории
#[derive(Clone)]
pub struct Repos {
    pub user: Arc<dyn UserRepo>,
    pub todo: Arc<dyn TodoRepo>,
}

/// Сервисы
#[derive(Clone)]
pub struct Services {
    pub jwt: Arc<dyn JwtService>,
    pub password: Arc<dyn PasswordService>,
}

/// Глобальное состояние хранящее все серввисы и репозитории
#[derive(Clone)]
pub struct AppState {
    pub repos: Arc<Repos>,
    pub services: Arc<Services>,
}
