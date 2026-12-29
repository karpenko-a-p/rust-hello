use serde::Serialize;
use std::{
    borrow::Cow,
    collections::{BTreeMap, HashMap},
    ops::Deref,
};
use utoipa::ToSchema;

/// Сущность ошибки (Упарщенный аналог validator::ValidationErrorsKind)
#[derive(Serialize, ToSchema)]
#[serde(untagged)]
pub enum ValidationErrorKind {
    /// Поле с ошибкой
    #[schema(example = json!(["Некорректный формат email"]))]
    Field(Vec<Cow<'static, str>>),

    /// Структура с ошибками
    #[schema(no_recursion)]
    Struct(ValidationErrors),

    /// Массив с ошибками
    #[schema(no_recursion)]
    List(BTreeMap<usize, ValidationErrors>),
}

/// Ошибки валидации
#[derive(Serialize, ToSchema)]
#[schema(
    example = json!({
        "email": ["Некорректный формат email"],
        "address": {
            "street": ["Минимум 3 символа"]
        },
        "items": {
            "0": {
                "quantity": ["Должно быть больше 0"]
            }
        }
    })
)]
pub struct ValidationErrors(HashMap<Cow<'static, str>, ValidationErrorKind>);

// Доступ к вложенному исходному массиву ошибок
impl Deref for ValidationErrors {
    type Target = HashMap<Cow<'static, str>, ValidationErrorKind>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

// Маппинг ошибок из крейта validator для скрытия лишних полей
impl From<validator::ValidationErrors> for ValidationErrors {
    fn from(value: validator::ValidationErrors) -> Self {
        // Создание dto с зарезервированным кол-во ошибок
        let mut dto = ValidationErrors(HashMap::with_capacity(value.errors().len()));

        // Итерация по элементам мапы ошибок
        for (field, kind) in value.into_errors() {
            let kind = match kind {
                // Обработка поля с ошибкой
                validator::ValidationErrorsKind::Field(field) => {
                    let error_messages = field
                        .into_iter()
                        .map(|e| e.message.unwrap_or(e.code))
                        .collect();

                    ValidationErrorKind::Field(error_messages)
                }
                // Обработка вложенной структуры с ошибками
                validator::ValidationErrorsKind::Struct(nested) => {
                    ValidationErrorKind::Struct(ValidationErrors::from(*nested))
                }
                // Обработка списка с ошибками
                validator::ValidationErrorsKind::List(list) => {
                    let list = list
                        .into_iter()
                        .map(|(key, nested)| (key, ValidationErrors::from(*nested)))
                        .collect();

                    ValidationErrorKind::List(list)
                }
            };

            dto.0.insert(field, kind);
        }

        dto
    }
}
