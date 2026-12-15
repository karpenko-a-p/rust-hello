use super::super::user_state::UserState;
use super::login_dto::LoginDto;
use crate::{
    features::user::user_dto::UserDto,
    shared::{
        constants::BEARER_PREFIX,
        contracts::ErrorResponse,
        extractors::validated_json::{ValidatedJson, ValidationErrors},
    },
};
use anyhow::Context;
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode, header::AUTHORIZATION},
    response::IntoResponse,
};

/// Авторизация существующего пользователя
#[utoipa::path(
    post,
    path = "/api/v1/users/login",
    tag = "Пользователь",
    request_body = LoginDto,
    responses (
        (
            status = 200,
            description = "Пользователь авторизован",
            body = UserDto,
            headers (
                ("Authorization" = String, description = "Bearer JWT токен")
            )
        ),
        (status = 400, description = "Неверный пароль или email не существует", body = String),
        (status = 422, description = "Ошибка валидации", body = ValidationErrors),
    )
)]
pub async fn login(
    State(UserState {
        user_repo,
        jwt_service,
        password_service,
    }): State<UserState>,
    ValidatedJson(dto): ValidatedJson<LoginDto>,
) -> Result<impl IntoResponse, ErrorResponse> {
    // Поиск пользователя по почте
    let user = user_repo
        .get_with_password_by_email(&dto.email)
        .await
        .context("[user.login] Получение пользователя с паролем по почте")?;

    let Some((user, hashed_password)) = user else {
        // Пользователь с указанной почтой не существует
        return Err(ErrorResponse::from((
            StatusCode::BAD_REQUEST,
            Json("Неверный пароль или email не существует"),
        )));
    };

    if !password_service.verify_password(&dto.password, &hashed_password) {
        // Пароли не совпали
        return Err(ErrorResponse::from((
            StatusCode::BAD_REQUEST,
            Json("Неверный пароль или email не существует"),
        )));
    }

    let token = jwt_service
        .encode(user.id, user.email.clone(), user.role.clone())
        .context("[user.login] Подписание JWT токена")?;

    let mut headers = HeaderMap::new();

    headers.insert(
        AUTHORIZATION,
        format!("{BEARER_PREFIX}{token}")
            .parse()
            .context("[user.login] Установка авторизационного хедера")?,
    );

    Ok((StatusCode::OK, headers, Json(UserDto::from(user))))
}
