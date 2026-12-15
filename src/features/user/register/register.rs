use super::super::user_state::UserState;
use super::register_dto::RegisterDto;
use crate::{
    features::user::user_dto::UserDto,
    shared::{
        constants::BEARER_PREFIX,
        contracts::{ErrorResponse, Role},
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

/// Регистрация нового пользователя
#[utoipa::path(
    post,
    path = "/api/v1/users/register",
    tag = "Пользователь",
    request_body = RegisterDto,
    responses (
        (
            status = 201,
            description = "Пользователь создан",
            body = UserDto,
            headers (
                ("Authorization" = String, description = "Bearer JWT токен")
            )
        ),
        (status = 422, description = "Ошибка валидации", body = ValidationErrors),
        (status = 409, description = "Пользователь с такой почтой уже существует", body = String),
    )
)]
pub async fn register(
    State(UserState {
        user_repo,
        jwt_service,
        password_service,
    }): State<UserState>,
    ValidatedJson(dto): ValidatedJson<RegisterDto>,
) -> Result<impl IntoResponse, ErrorResponse> {
    // Проверка пользователя по почте
    let exists = user_repo
        .check_exists_by_email(&dto.email)
        .await
        .context("[user.register] Проверка существования пользователя")?;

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
    let user = user_repo
        .create(&dto.email, &dto.name, &hashed_password, Role::User)
        .await
        .context("[user.register] Создание пользователя")?;

    // Подпись JWT токена
    let token = jwt_service
        .encode(user.id, user.email.clone(), user.role.clone())
        .context("[user.register]: Подписание JWT токена")?;

    let mut headers = HeaderMap::new();

    // Доавбление токена в хэдеры ответа
    headers.insert(
        AUTHORIZATION,
        format!("{BEARER_PREFIX}{token}")
            .parse()
            .context("[user.register] Установка авторизационного хедера")?,
    );

    Ok((StatusCode::CREATED, headers, Json(UserDto::from(user))))
}
