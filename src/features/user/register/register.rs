use super::super::user_state::UserState;
use super::request_dto::RequestDto;
use crate::{
    features::user::{user::Role, user_dto::UserDto},
    shared::{api::json_response::JsonResponse, extractors::validated_json::ValidatedJson},
};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode, header::AUTHORIZATION},
    response::IntoResponse,
};

/// Регистрация нового пользователя
pub async fn register(
    State(UserState {
        user_repo,
        jwt_service,
        password_service,
    }): State<UserState>,
    ValidatedJson(dto): ValidatedJson<RequestDto>,
) -> impl IntoResponse {
    // Проверка пользователя по почте
    let exists = user_repo.check_exists_by_email(&dto.email)
        .await
        .inspect_err(|e| tracing::error!(error = ?e, "[register]: Ошибка при проверке существования пользователя"))
        .map_err(|_| JsonResponse::InternalServerError("Внутренняя ошибка сервера"))?;

    // Почта занята
    if exists {
        return Err(JsonResponse::BadRequest(
            "Пользователь с такой почтой уже существует",
        ));
    }

    // Хеширование пароля
    let hashed_password = password_service
        .hash(&dto.password)
        .inspect_err(|e| tracing::error!(error = ?e, "[register]: Ошибка хэширования пароля"))
        .map_err(|_| JsonResponse::InternalServerError("Внутренняя ошибка сервера"))?;

    // Создание пользователя в БД
    let user = user_repo
        .create(&dto.email, &dto.name, &hashed_password, Role::User)
        .await
        .inspect_err(|e| tracing::error!(error = ?e, "[register]: Ошибка создания пользователя"))
        .map_err(|_| JsonResponse::InternalServerError("Внутренняя ошибка сервера"))?;

    // Подпись JWT токена
    let token = jwt_service
        .encode(user.id, user.email.clone(), user.role.to_string())
        .inspect_err(|e| tracing::error!(error = ?e, "[register]: Ошибка подписания JWT токена"))
        .map_err(|_| JsonResponse::InternalServerError("Внутренняя ошибка сервера"))?;

    let mut headers = HeaderMap::new();

    // Доавбление токена в хэдеры ответа
    headers.insert(
            AUTHORIZATION,
            format!("Bearer {token}")
                .parse()
                .inspect_err(|e| tracing::error!(error = ?e, "[register]: Ошибка установки авторизационного хедера"))
                .map_err(|_| JsonResponse::InternalServerError("Внутренняя ошибка сервера"))?,
        );

    Ok((StatusCode::CREATED, headers, Json(UserDto::from(user))))
}
