use super::register_dto::RegisterDto;
use crate::{
    features::auth::{CreateRefreshToken, auth_state::AuthState, tokens_pair_dto::TokensPairDto},
    shared::{
        contracts::{ErrorResponse, Role},
        extractors::validated_json::{ValidatedJson, ValidationErrors},
    },
};
use anyhow::Context;
use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use chrono::{Duration, Utc};
use uuid::Uuid;

/// Дефолтная роль пользователя
const DEFAULT_USER_ROLE: Role = Role::User;

/// Регистрация нового пользователя
#[utoipa::path(
    post,
    path = "/api/v1/auth/register",
    tag = "Авторизация",
    request_body = RegisterDto,
    responses (
        (
            status = 201,
            description = "Регистрация прошла успешно, пользователь создан",
            body = TokensPairDto,
        ),
        (status = 422, description = "Ошибка валидации", body = ValidationErrors),
        (status = 409, description = "Пользователь с такой почтой уже существует", body = String),
    )
)]
pub async fn register(
    State(AuthState {
        jwt_service,
        password_service,
        hash_service,
        user_repo,
        token_repo,
    }): State<AuthState>,
    ValidatedJson(dto): ValidatedJson<RegisterDto>,
) -> Result<impl IntoResponse, ErrorResponse> {
    // Проверка пользователя по почте
    let exists = user_repo
        .check_exists_by_email(&dto.email)
        .await
        .context("[auth.register] Проверка существования пользователя")?;

    // Почта занята
    if exists {
        return Err(ErrorResponse::from((
            StatusCode::CONFLICT,
            Json("Пользователь с такой почтой уже существует"),
        )));
    }

    // Хеширование пароля
    let hashed_password = password_service
        .hash(&dto.password)
        .context("[register] Хэширование пароля")?;

    // Создание пользователя в БД
    let user_id = user_repo
        .create(&dto.email, &dto.name, &hashed_password, DEFAULT_USER_ROLE)
        .await
        .context("[auth.register] Создание пользователя")?;

    // Создание рефреш токена
    let refresh_token = Uuid::new_v4().to_string();

    token_repo
        .create(CreateRefreshToken {
            user_id,
            family_id: None,
            token_hash: hash_service.hash(&refresh_token),
            expires_at: Utc::now() + Duration::days(30),
        })
        .await
        .context("[auth.register] Создание рефреш токена")?;

    // Подпись JWT токена
    let access_token = jwt_service
        .encode(user_id, dto.email, DEFAULT_USER_ROLE)
        .context("[auth.register] Подписание JWT токена")?;

    // Пара токенов
    Ok((
        StatusCode::CREATED,
        Json(TokensPairDto {
            access_token,
            refresh_token,
        }),
    ))
}
