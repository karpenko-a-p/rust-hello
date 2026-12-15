use serde::{Deserialize, Serialize};

/// Роль пользователя в системе
#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum Role {
    User,
    Admin,
}

impl Role {
    /// Пользователь имеет роль администратора
    pub fn is_admin(&self) -> bool {
        matches!(&self, Self::Admin)
    }
}

/// Данные токена
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Claims {
    pub id: i64,
    pub email: String,
    pub role: Role,
    pub exp: i64,
}
