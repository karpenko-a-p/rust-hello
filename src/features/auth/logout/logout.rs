use crate::{
    features::auth::{auth_state::AuthState, logout::logout_dto::LogoutDto},
    shared::contracts::{Claims, ErrorResponse},
};
use anyhow::Context;
use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};

/// Выход из системы
#[utoipa::path(
    post,
    path = "/api/v1/auth/logout",
    tag = "Авторизация",
    request_body = LogoutDto,
    responses(
        (status = 200, description = "Успешный выход")
    )
)]
pub async fn logout(
    _: Claims,
    State(AuthState {
        hash_service,
        token_repo,
        ..
    }): State<AuthState>,
    Json(dto): Json<LogoutDto>,
) -> Result<impl IntoResponse, ErrorResponse> {
    // Получение хэша токена
    let token_hash = hash_service.hash(&dto.refresh_token.to_string());

    // Отзыв токена
    token_repo
        .revoke_by_hash(&token_hash)
        .await
        .context("[auth.logout] Отзыв токена по хэшу")?;

    Ok(StatusCode::OK)
}
