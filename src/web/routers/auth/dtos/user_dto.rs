use crate::entities::user::{Role, User};
use chrono::NaiveDateTime;
use serde::Serialize;

#[derive(Serialize)]
enum DtoRole {
    Admin,
    User,
}

#[derive(Serialize)]
pub struct UserDto {
    id: i64,
    email: String,
    create_date: NaiveDateTime,
    role: DtoRole,
}

impl UserDto {
    pub fn from_user(user: User) -> Self {
        UserDto {
            id: user.id,
            email: user.email,
            create_date: user.create_date,
            role: match user.role {
                Role::Admin => DtoRole::Admin,
                Role::User => DtoRole::User,
            },
        }
    }
}
