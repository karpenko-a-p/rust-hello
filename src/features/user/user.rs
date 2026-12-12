use crate::shared::contracts::Role;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Пользователь системы
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    pub email: String,
    pub name: String,
    pub role: Role,
    pub created_at: DateTime<Utc>,
}
