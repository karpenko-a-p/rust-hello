use super::login_dto::LoginDto;
use crate::{
    features::auth::{CreateRefreshToken, TokensPairDto, auth_state::AuthState},
    shared::{
        contracts::ErrorResponse,
        extractors::validated_json::{ValidatedJson, ValidationErrors},
    },
};
use anyhow::Context;
use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use chrono::{Duration, Utc};
use uuid::Uuid;

/// Авторизация существующего пользователя
#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    tag = "Авторизация",
    request_body = LoginDto,
    responses (
        (
            status = 200,
            description = "Пользователь авторизован",
            body = TokensPairDto
        ),
        (status = 400, description = "Неверный пароль или email не существует", body = String),
        (status = 422, description = "Ошибка валидации", body = ValidationErrors),
    )
)]
pub async fn login(
    State(AuthState {
        user_repo,
        jwt_service,
        password_service,
        hash_service,
        token_repo,
    }): State<AuthState>,
    ValidatedJson(dto): ValidatedJson<LoginDto>,
) -> Result<impl IntoResponse, ErrorResponse> {
    // Поиск пользователя по почте
    let user = user_repo
        .get_by_email(&dto.email)
        .await
        .context("[auth.login] Получение окращенных данных пользователя по почте")?;

    let Some(user) = user else {
        // Пользователь с указанной почтой не существует
        return Err(ErrorResponse::from((
            StatusCode::BAD_REQUEST,
            Json("Неверный пароль или email не существует"),
        )));
    };

    if !password_service.verify_password(&dto.password, &user.password) {
        // Пароли не совпали
        return Err(ErrorResponse::from((
            StatusCode::BAD_REQUEST,
            Json("Неверный пароль или email не существует"),
        )));
    }

    // Создание рефреш токена
    let refresh_token = Uuid::new_v4().to_string();

    token_repo
        .create(CreateRefreshToken {
            user_id: user.id,
            family_id: None,
            token_hash: hash_service.hash(&refresh_token),
            expires_at: Utc::now() + Duration::days(30),
        })
        .await
        .context("[auth.login] Создание рефреш токена")?;

    // Подпись JWT токена
    let access_token = jwt_service
        .encode(user.id, user.email, user.role)
        .context("[auth.login] Подписание JWT токена")?;

    // Пара токенов
    Ok((
        StatusCode::OK,
        Json(TokensPairDto {
            access_token,
            refresh_token,
        }),
    ))
}
