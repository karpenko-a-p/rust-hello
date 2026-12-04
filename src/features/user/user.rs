use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Роль пользователя в системе
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Role {
    Admin,
    User,
}

impl ToString for Role {
    /// Получение роли в формате строки
    fn to_string(&self) -> String {
        match self {
            Role::Admin => "Admin".to_string(),
            Role::User => "User".to_string(),
        }
    }
}

/// Пользователь системы
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    pub email: String,
    pub name: String,
    pub role: Role,
    pub created_at: DateTime<Utc>,
}
