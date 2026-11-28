use super::super::user_state::UserState;
use super::request_dto::RequestDto;
use crate::{
    features::user::user_dto::UserDto,
    shared::{api::json_response::JsonResponse, extractors::validated_json::ValidatedJson},
};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode, header::AUTHORIZATION},
    response::IntoResponse,
};

/// Авторизация существующего пользователя
pub async fn login(
    State(UserState {
        user_repo,
        jwt_service,
        password_service,
    }): State<UserState>,
    ValidatedJson(dto): ValidatedJson<RequestDto>,
) -> impl IntoResponse {
    // Поиск пользователя по почте
    let user = user_repo
        .get_with_password_by_email(&dto.email)
        .await
        .inspect_err(
            |e| tracing::error!(error = ?e, "[login]: Ошибка при получении пользователя с паролем по почте"),
        )
        .map_err(|_| JsonResponse::InternalServerError("Внутренняя ошибка сервера"))?;

    let Some((user, hashed_password)) = user else {
        // Пользователь с указанной почтой не существует
        return Err(JsonResponse::BadRequest(
            "Неверное пароль или email не существует",
        ));
    };

    if !password_service.verify_password(&dto.password, &hashed_password) {
        // Пароли не совпали
        return Err(JsonResponse::BadRequest(
            "Неверное пароль или email не существует",
        ));
    }

    let token = jwt_service
        .encode(user.id, user.email.clone(), user.role.to_string())
        .inspect_err(|e| tracing::error!(error = ?e, "[login]: Ошибка подписания JWT токена"))
        .map_err(|_| JsonResponse::InternalServerError("Внутренняя ошибка сервера"))?;

    let mut headers = HeaderMap::new();

    headers.insert(
        AUTHORIZATION,
        format!("Bearer {token}")
            .parse()
            .inspect_err(|e| tracing::error!(error = ?e, "[login]: Ошибка установки авторизационного хедера"))
            .map_err(|_| JsonResponse::InternalServerError("Внутренняя ошибка сервера"))?,
    );

    Ok((StatusCode::OK, headers, Json(UserDto::from(user))))
}
