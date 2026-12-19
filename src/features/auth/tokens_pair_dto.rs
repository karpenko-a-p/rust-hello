use serde::Serialize;
use utoipa::ToSchema;

/// Пара токенов
#[derive(Serialize, ToSchema, Debug)]
pub struct TokensPairDto {
    pub access_token: String,
    pub refresh_token: String,
}
