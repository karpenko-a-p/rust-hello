use chrono::NaiveDateTime;

pub enum Role {
    Admin,
    User,
}

pub struct User {
    pub id: i64,
    pub email: String,
    pub role: Role,
    pub create_date: NaiveDateTime,
}
