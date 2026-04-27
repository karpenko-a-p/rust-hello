use chrono::NaiveDateTime;

#[derive(Clone)]
pub enum Role {
    Admin,
    User,
}

impl Role {
    pub fn to_string(&self) -> String {
        match self {
            Role::Admin => "Admin".to_string(),
            Role::User => "User".to_string(),
        }
    }
}

pub struct User {
    pub id: i64,
    pub email: String,
    pub role: Role,
    pub create_date: NaiveDateTime,
}
