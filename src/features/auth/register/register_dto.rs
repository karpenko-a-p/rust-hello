use crate::shared::extractors::validated_json::{Validate, ValidationErrors};
use serde::Deserialize;
use utoipa::ToSchema;

/// Данные для регистрации нового пользователя в системе
#[derive(Deserialize, ToSchema)]
pub struct RegisterDto {
    /// Электронная почта
    #[schema(format = Email, min_length = 5, max_length = 64, example = "user@example.com")]
    pub email: String,

    /// Имя пользователя
    #[schema(max_length = 64)]
    pub name: String,

    /// Пароль
    #[schema(format = Password, min_length = 6,  max_length = 128, example = "qwerty1234")]
    pub password: String,
}

const EMAIL_MIN_LENGTH: usize = 5;
const EMAIL_MAX_LENGTH: usize = 64;
const NAME_MAX_LENGTH: usize = 64;
const PASSWORD_MIN_LENGTH: usize = 6;
const PASSWORD_MAX_LENGTH: usize = 128;

impl Validate for RegisterDto {
    fn validate(&self) -> Result<(), ValidationErrors> {
        let mut errors = ValidationErrors::default();

        // email
        if self.email.is_empty() {
            errors.add_required_error("email");
        } else if self.email.chars().count() < EMAIL_MIN_LENGTH {
            errors.add_min_length_error("email", EMAIL_MIN_LENGTH);
        } else if self.email.chars().count() > EMAIL_MAX_LENGTH {
            errors.add_max_length_error("email", EMAIL_MAX_LENGTH);
        }

        // name
        if self.name.is_empty() {
            errors.add_required_error("name");
        } else if self.name.chars().count() > NAME_MAX_LENGTH {
            errors.add_max_length_error("name", NAME_MAX_LENGTH);
        }

        // password
        if self.password.is_empty() {
            errors.add_required_error("password");
        } else if self.password.chars().count() < PASSWORD_MIN_LENGTH {
            errors.add_min_length_error("password", PASSWORD_MIN_LENGTH);
        } else if self.password.chars().count() > PASSWORD_MAX_LENGTH {
            errors.add_max_length_error("password", PASSWORD_MAX_LENGTH);
        }

        errors.into()
    }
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
    #[case::to_short(&"a".repeat(EMAIL_MIN_LENGTH - 1), false)]
    #[case::min(&"a".repeat(EMAIL_MIN_LENGTH), true)]
    #[case::to_long(&"a".repeat(EMAIL_MAX_LENGTH + 1), false)]
    #[case::max(&"a".repeat(EMAIL_MAX_LENGTH), true)]
    fn email_test(#[case] val: &str, #[case] expect: bool) {
        let mut dto = create_dto();
        dto.email = val.to_string();
        let validation_result = dto.validate();

        assert_eq!(validation_result.is_ok(), expect);

        if let Err(errors) = validation_result {
            assert!(errors.0.iter().any(|e| e.field == "email"));
        }
    }

    #[rstest]
    #[case::empty("", false)]
    #[case::to_long(&"a".repeat(NAME_MAX_LENGTH + 1), false)]
    #[case::max(&"a".repeat(NAME_MAX_LENGTH), true)]
    fn name_test(#[case] val: &str, #[case] expect: bool) {
        let mut dto = create_dto();
        dto.name = val.to_string();
        let validation_result = dto.validate();

        assert_eq!(validation_result.is_ok(), expect);

        if let Err(errors) = validation_result {
            assert!(errors.0.iter().any(|e| e.field == "name"));
        }
    }

    #[rstest]
    #[case::empty("", false)]
    #[case::to_short(&"a".repeat(PASSWORD_MIN_LENGTH - 1), false)]
    #[case::min(&"a".repeat(PASSWORD_MIN_LENGTH), true)]
    #[case::to_long(&"a".repeat(PASSWORD_MAX_LENGTH + 1), false)]
    #[case::max(&"a".repeat(PASSWORD_MAX_LENGTH), true)]
    fn password_test(#[case] val: &str, #[case] expect: bool) {
        let mut dto = create_dto();
        dto.password = val.to_string();
        let validation_result = dto.validate();

        assert_eq!(validation_result.is_ok(), expect);

        if let Err(errors) = validation_result {
            assert!(errors.0.iter().any(|e| e.field == "password"));
        }
    }
}
