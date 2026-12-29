use crate::shared::contracts::{ErrorResponse, ValidationErrors};
use axum::{
    extract::{FromRequest, Json, Request},
    http::StatusCode,
    response::IntoResponse,
};
use serde::de::DeserializeOwned;
use validator::Validate;

impl From<validator::ValidationErrors> for ErrorResponse {
    fn from(value: validator::ValidationErrors) -> Self {
        // Маппинг ошибок валидации
        let dto = ValidationErrors::from(value);
        Self((StatusCode::UNPROCESSABLE_ENTITY, Json(dto)).into_response())
    }
}

/// Экстрактор для тела запроса с валидацией
pub struct ValidatedJson<T: DeserializeOwned>(pub T);

impl<T: DeserializeOwned + Validate, S: Send + Sync> FromRequest<S> for ValidatedJson<T> {
    type Rejection = ErrorResponse;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        // Десериализация тела запроса в DTO
        let Ok(Json(dto)) = Json::<T>::from_request(req, state).await else {
            return Err(StatusCode::UNPROCESSABLE_ENTITY.into());
        };

        // Валидация DTO
        dto.validate()?;

        Ok(ValidatedJson(dto))
    }
}
