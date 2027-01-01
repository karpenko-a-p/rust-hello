use serde::Deserialize;
use utoipa::ToSchema;
use validator::Validate;

/// Данные для регистрации нового пользователя в системе
#[derive(Deserialize, Validate, ToSchema)]
pub struct RegisterDto {
    /// Электронная почта
    #[schema(format = Email, min_length = 5, max_length = 64, example = "user@example.com")]
    #[validate(
        email(message = "Некорректный формат email"),
        length(min = 5, max = 64, message = "Допустима длинна от 5 до 64 символов")
    )]
    pub email: String,

    /// Имя пользователя
    #[schema(max_length = 64)]
    #[validate(length(min = 1, max = 64, message = "Допустима длинна от 1 до 64 символов"))]
    pub name: String,

    /// Пароль
    #[schema(format = Password, min_length = 6,  max_length = 128, example = "qwerty1234")]
    #[validate(length(min = 6, max = 128, message = "Допустима длинна от 6 до 128 символов"))]
    pub password: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    /// Создание правильного мок dto
    fn create_dto() -> RegisterDto {
        RegisterDto {
            email: "email@email.com".to_string(),
            name: "Ivan Ivanov".to_string(),
            password: "me-secret-pass".to_string(),
        }
    }

    #[test]
    fn valid_test() {
        assert!(create_dto().validate().is_ok());
    }

    #[rstest]
    #[case::empty("", false)]
    #[case::to_short("a@aa", false)]
    #[case::min("a@a.a", true)]
    #[case::to_long(&format!("{}@a.a", "a".repeat(61)), false)]
    #[case::max(&format!("{}@a.a", "a".repeat(60)), true)]
    fn email_test(#[case] val: &str, #[case] expect: bool) {
        let mut dto = create_dto();
        dto.email = val.to_string();
        let validation_result = dto.validate();

        assert_eq!(validation_result.is_ok(), expect);

        if let Err(val_errors) = validation_result {
            assert!(val_errors.errors().iter().any(|e| e.0 == "email"));
        }
    }

    #[rstest]
    #[case::empty("", false)]
    #[case::to_long(&"a".repeat(65), false)]
    #[case::max(&"a".repeat(64), true)]
    fn name_test(#[case] val: &str, #[case] expect: bool) {
        let mut dto = create_dto();
        dto.name = val.to_string();
        let validation_result = dto.validate();

        assert_eq!(validation_result.is_ok(), expect);

        if let Err(val_errors) = validation_result {
            assert!(val_errors.errors().iter().any(|e| e.0 == "name"));
        }
    }

    #[rstest]
    #[case::empty("", false)]
    #[case::to_short(&"a".repeat(5), false)]
    #[case::min(&"a".repeat(6), true)]
    #[case::to_long(&"a".repeat(129), false)]
    #[case::max(&"a".repeat(128), true)]
    fn password_test(#[case] val: &str, #[case] expect: bool) {
        let mut dto = create_dto();
        dto.password = val.to_string();
        let validation_result = dto.validate();

        assert_eq!(validation_result.is_ok(), expect);

        if let Err(val_errors) = validation_result {
            assert!(val_errors.errors().iter().any(|e| e.0 == "password"));
        }
    }
}
