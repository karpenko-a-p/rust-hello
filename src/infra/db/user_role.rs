/// Роль пользователя в БД
#[derive(sqlx::Type)]
#[sqlx(type_name = "user_role")]
pub enum UserRole {
    Admin,
    User,
}
