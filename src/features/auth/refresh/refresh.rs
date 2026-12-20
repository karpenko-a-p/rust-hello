use crate::{
    features::auth::{
        CreateRefreshToken, RefreshToken, TokensPairDto, auth_state::AuthState,
        refresh::refresh_dto::RefreshDto,
    },
    shared::contracts::ErrorResponse,
};
use anyhow::Context;
use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use chrono::{Duration, Utc};
use uuid::Uuid;

/// Сообщение о некорректном refresh токене
const INVALID_TOKEN_MESSAGE: &str = "Невалидный refresh токен";

/// Рефреш токена
#[utoipa::path(
    post,
    path = "/api/v1/auth/refresh",
    tag = "Авторизация",
    request_body = RefreshDto,
    responses (
        (status = 200, description = "Токены обновлены", body = TokensPairDto),
        (status = 401, description = "Невалидный refresh токен", body = String),
    )
)]
pub async fn refresh(
    State(AuthState {
        hash_service,
        jwt_service,
        token_repo,
        user_repo,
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
            StatusCode::UNAUTHORIZED,
            Json(INVALID_TOKEN_MESSAGE),
        )));
    };

    // Токен уже был использован
    if refresh_token.is_revoked() {
        // Отзыв серии токенов
        token_repo
            .revoke_family(refresh_token.family_id)
            .await
            .context("[auth.refresh] Отзыв серии токенов")?;

        // Перекрытие что токен не найден
        return Err(ErrorResponse::from((
            StatusCode::UNAUTHORIZED,
            Json(INVALID_TOKEN_MESSAGE),
        )));
    }

    // Истек срок жизни токена
    if refresh_token.is_expired() {
        return Err(ErrorResponse::from((
            StatusCode::UNAUTHORIZED,
            Json(INVALID_TOKEN_MESSAGE),
        )));
    }

    // Семейство токена
    let RefreshToken { family_id, .. } = refresh_token;

    let user = user_repo
        .get_by_id(refresh_token.user_id)
        .await
        .context("[auth.refresh] Получение сокращенных данных пользователя")?;

    let Some(user) = user else {
        // Отзыв серии токенов
        token_repo
            .revoke_family(family_id)
            .await
            .context("[auth.refresh] Отзыв серии токенов")?;

        // Перекрытие что токен не найден
        return Err(ErrorResponse::from((
            StatusCode::UNAUTHORIZED,
            Json(INVALID_TOKEN_MESSAGE),
        )));
    };

    // Создание рефреш токена
    let refresh_token = Uuid::new_v4().to_string();

    token_repo
        .create(CreateRefreshToken {
            user_id: user.id,
            family_id: Some(family_id),
            token_hash: hash_service.hash(&refresh_token),
            expires_at: Utc::now() + Duration::days(30),
        })
        .await
        .context("[auth.register] Создание рефреш токена")?;

    // Подпись JWT токена
    let access_token = jwt_service
        .encode(user.id, user.email, user.role)
        .context("[auth.register] Подписание JWT токена")?;

    // Пара токенов
    Ok((
        StatusCode::OK,
        Json(TokensPairDto {
            access_token,
            refresh_token,
        }),
    ))
}
