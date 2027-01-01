use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

/// Пара токенов
#[derive(Serialize, Deserialize, ToSchema, Debug)]
pub struct TokensPairDto {
    /// JWT токен
    pub access_token: String,
    
    /// Рефреш токен
    #[schema(format = Uuid, example = "ebb1ee3d-8571-44c6-9884-221761d8fb10")]
    pub refresh_token: Uuid,
}
