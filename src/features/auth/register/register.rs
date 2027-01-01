use super::register_dto::RegisterDto;
use crate::{
    features::auth::{CreateRefreshToken, auth_state::AuthState, tokens_pair_dto::TokensPairDto},
    shared::{
        contracts::{ErrorResponse, Role, ValidationErrors},
        extractors::validated_json::ValidatedJson,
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
    let refresh_token = Uuid::new_v4();

    token_repo
        .create(CreateRefreshToken {
            user_id,
            family_id: None,
            token_hash: hash_service.hash(&refresh_token.to_string()),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        features::auth::{RefreshToken, token_repo::MockTokenRepo, user_repo::MockUserRepo},
        shared::ports::{
            hash_service::MockHashService, jwt_service::MockJwtService,
            password_service::MockPasswordService,
        },
    };
    use axum::{
        Router,
        body::{self, Body},
        http::{Request, header},
        routing::post,
    };
    use std::sync::Arc;
    use tower::ServiceExt;

    // Создание роутера
    fn create_router(
        user_repo: MockUserRepo,
        token_repo: MockTokenRepo,
        password_service: MockPasswordService,
        hash_service: MockHashService,
        jwt_service: MockJwtService,
    ) -> Router {
        Router::new()
            .route("/register", post(register))
            .with_state(AuthState {
                jwt_service: Arc::new(jwt_service),
                password_service: Arc::new(password_service),
                hash_service: Arc::new(hash_service),
                user_repo: Arc::new(user_repo),
                token_repo: Arc::new(token_repo),
            })
    }

    // Создание запроса
    fn create_request(body: &serde_json::Value) -> Request<Body> {
        Request::builder()
            .method("POST")
            .uri("/register")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap()
    }

    #[tokio::test]
    async fn status_409_email_exists() {
        let jwt_service = MockJwtService::new();
        let password_service = MockPasswordService::new();
        let hash_service = MockHashService::new();
        let mut user_repo = MockUserRepo::new();
        let token_repo = MockTokenRepo::new();

        user_repo
            .expect_check_exists_by_email()
            .times(1)
            .return_once(|_| Ok(true));

        let router = create_router(
            user_repo,
            token_repo,
            password_service,
            hash_service,
            jwt_service,
        );

        let req_body = serde_json::json!({
            "email": "user@example.com",
            "name": "Ivan",
            "password": "qwerty1234"
        });

        let response = router.oneshot(create_request(&req_body)).await.unwrap();

        assert_eq!(response.status(), StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn status_201_created() {
        let mut jwt_service = MockJwtService::new();
        let mut password_service = MockPasswordService::new();
        let mut hash_service = MockHashService::new();
        let mut user_repo = MockUserRepo::new();
        let mut token_repo = MockTokenRepo::new();

        user_repo
            .expect_check_exists_by_email()
            .times(1)
            .return_once(|_| Ok(false));

        password_service
            .expect_hash()
            .times(1)
            .return_once(|_| Ok("hashed_password".to_string()));

        user_repo
            .expect_create()
            .times(1)
            .return_once(|_, _, _, _| Ok(1_i64));

        hash_service
            .expect_hash()
            .times(1)
            .return_once(|_| "hashed_refresh_token".to_string());

        token_repo
            .expect_create()
            .withf(|crt| crt.family_id.is_none())
            .times(1)
            .return_once(|_| Ok(RefreshToken::default()));

        jwt_service
            .expect_encode()
            .times(1)
            .return_once(|_, _, _| Ok("jwt_token".to_string()));

        let router = create_router(
            user_repo,
            token_repo,
            password_service,
            hash_service,
            jwt_service,
        );

        let req_body = serde_json::json!({
            "email": "user@example.com",
            "name": "Ivan",
            "password": "qwerty1234"
        });

        let response = router.oneshot(create_request(&req_body)).await.unwrap();

        assert_eq!(response.status(), StatusCode::CREATED);
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE).unwrap(),
            "application/json"
        );

        let body_bytes = body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();

        let response_dto: TokensPairDto = serde_json::from_slice(&body_bytes).unwrap();

        assert_eq!(response_dto.access_token, "jwt_token".to_string());
        assert!(!response_dto.refresh_token.is_nil());
    }
}
