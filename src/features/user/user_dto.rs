use crate::{features::user::user::User, shared::contracts::Role};
use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;

/// Контракт роли в DTO пользователя
#[derive(Debug, Serialize, ToSchema)]
enum RoleDto {
    Admin,
    User,
}

impl From<Role> for RoleDto {
    fn from(value: Role) -> Self {
        // Преобразование роли DTO из роли модели
        match value {
            Role::Admin => RoleDto::Admin,
            Role::User => RoleDto::User,
        }
    }
}

/// DTO пользователя
#[derive(Debug, Serialize, ToSchema)]
pub struct UserDto {
    id: i64,
    email: String,
    name: String,
    role: RoleDto,
    created_at: DateTime<Utc>,
}

impl From<User> for UserDto {
    fn from(u: User) -> Self {
        // Приведение модели к DTO пользователя
        Self {
            id: u.id,
            email: u.email,
            name: u.name,
            role: u.role.into(),
            created_at: u.created_at,
        }
    }
}
