use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

/// Данные для рефреша JWT токена
#[derive(Debug, Deserialize, ToSchema)]
pub struct RefreshDto {
    /// Рефреш токен
    #[schema(format = Uuid, example = "ebb1ee3d-8571-44c6-9884-221761d8fb10")]
    pub refresh_token: Uuid,
}
