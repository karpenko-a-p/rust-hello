use axum::{
    extract::{FromRequest, Json, Request},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use utoipa::ToSchema;

/// Ошибка валидации
#[derive(Serialize, ToSchema)]
pub struct ValidationError {
    pub field: &'static str,
    pub msg: String,
}

#[derive(Serialize, Default, ToSchema)]
pub struct ValidationErrors(pub Vec<ValidationError>);

impl Into<Result<(), ValidationErrors>> for ValidationErrors {
    fn into(self) -> Result<(), ValidationErrors> {
        // Приведение массива ошибок к результату
        if !self.0.is_empty() {
            Err(self)
        } else {
            Ok(())
        }
    }
}

impl ValidationErrors {
    /// Добавление ошибки в список ошибок
    pub fn add_error(&mut self, field: &'static str, msg: String) {
        self.0.push(ValidationError { field, msg });
    }

    /// Добавление ошибки со стандартным сообщением о необходимости заполнения
    pub fn add_required_error(&mut self, field: &'static str) {
        self.0.push(ValidationError {
            field,
            msg: "Необходимо заполнить".to_string(),
        });
    }

    /// Добавление ошибки со стандартным сообщением о превышении минимальной длинны
    pub fn add_min_length_error(&mut self, field: &'static str, len: usize) {
        self.0.push(ValidationError {
            field,
            msg: format!("Минимальная длина {len}"),
        });
    }

    /// Добавление ошибки со стандартным сообщением о превышении максимальной длинны
    pub fn add_max_length_error(&mut self, field: &'static str, len: usize) {
        self.0.push(ValidationError {
            field,
            msg: format!("Максимальная длина {len}"),
        });
    }
}

/// Валидация сушности
pub trait Validate {
    /// Проверка
    fn validate(&self) -> Result<(), ValidationErrors>;
}

impl IntoResponse for ValidationErrors {
    fn into_response(self) -> Response {
        // Приведение массива ошибок к формату ответа
        (StatusCode::UNPROCESSABLE_ENTITY, Json(self)).into_response()
    }
}

/// Экстрактор для тела запроса с валидацией
pub struct ValidatedJson<T: DeserializeOwned + Validate>(pub T);

impl<T: DeserializeOwned + Validate, S: Send + Sync> FromRequest<S> for ValidatedJson<T> {
    type Rejection = Response;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        // Десериализация тела запроса в DTO
        let Ok(Json(dto)) = Json::<T>::from_request(req, state).await else {
            return Err(StatusCode::UNPROCESSABLE_ENTITY.into_response());
        };

        // Валидация DTO
        if let Err(errors) = dto.validate() {
            return Err(errors.into_response());
        }

        Ok(ValidatedJson(dto))
    }
}
