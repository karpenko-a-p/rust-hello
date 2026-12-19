use crate::{
    features::{
        auth::{self, TokenRepo},
        todo::TodoRepo,
        user,
    },
    shared::ports::{HashService, JwtService, PasswordService},
};
use std::sync::Arc;

/// Репозитории
#[derive(Clone)]
pub struct Repos {
    pub user: Arc<dyn user::UserRepo>,
    pub auth_user: Arc<dyn auth::UserRepo>,
    pub todo: Arc<dyn TodoRepo>,
    pub token: Arc<dyn TokenRepo>,
}

/// Сервисы
#[derive(Clone)]
pub struct Services {
    pub jwt: Arc<dyn JwtService>,
    pub password: Arc<dyn PasswordService>,
    pub hash: Arc<dyn HashService>,
}

/// Глобальное состояние хранящее все серввисы и репозитории
#[derive(Clone)]
pub struct AppState {
    pub repos: Arc<Repos>,
    pub services: Arc<Services>,
}
