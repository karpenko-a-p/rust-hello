use crate::{
    features::auth::{TokensPairDto, auth_state::AuthState, refresh::refresh_dto::RefreshDto},
    shared::contracts::ErrorResponse,
};
use anyhow::Context;
use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};

/// Рефреш токена
#[utoipa::path(
    post,
    path = "/api/v1/auth/refresh",
    tag = "Авторизация",
    request_body = RefreshDto,
    responses (
        (status = 200, description = "Токены обновлены", body = TokensPairDto),
        (status = 404, description = "Токен не найден или был скомпрометирован", body = String),
    )
)]
pub async fn refresh(
    State(AuthState {
        hash_service,
        jwt_service,
        token_repo,
        ..
    }): State<AuthState>,
    Json(dto): Json<RefreshDto>,
) -> Result<impl IntoResponse, ErrorResponse> {
    // Хэширование полученного рефреш токена
    let token_hash = hash_service.hash(&dto.refresh_token.to_string());

    let refresh_token = token_repo
        .get_by_hash(&token_hash)
        .await
        .context("[auth.refresh] Поиск токена по хэшу")?;

    // Токен не найден
    let Some(refresh_token) = refresh_token else {
        return Err(ErrorResponse::from((
            StatusCode::NOT_FOUND,
            Json("Токен не найден"),
        )));
    };

    // Токен уже был использован
    if refresh_token.is_revoked() {
        // todo delete by family_id

        // Прекрытие что токен не найден
        return Err(ErrorResponse::from((
            StatusCode::NOT_FOUND,
            Json("Токен не найден"),
        )));
    }

    // todo

    Ok(())
}
