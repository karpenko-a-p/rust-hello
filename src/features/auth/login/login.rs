use super::login_dto::LoginDto;
use crate::{
    features::auth::{CreateRefreshToken, TokensPairDto, auth_state::AuthState},
    shared::{
        contracts::{ErrorResponse, ValidationErrors},
        extractors::validated_json::ValidatedJson,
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
        .context("[auth.login] Получение сокращенных данных пользователя по почте")?;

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
    let refresh_token = Uuid::new_v4();

    token_repo
        .create(CreateRefreshToken {
            user_id: user.id,
            family_id: None,
            token_hash: hash_service.hash(&refresh_token.to_string()),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        features::auth::{
            RefreshToken, UserShortInfo, token_repo::MockTokenRepo, user_repo::MockUserRepo,
        },
        shared::{
            contracts::Role,
            ports::{
                hash_service::MockHashService, jwt_service::MockJwtService,
                password_service::MockPasswordService,
            },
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
            .route("/login", post(login))
            .with_state(AuthState {
                user_repo: Arc::new(user_repo),
                token_repo: Arc::new(token_repo),
                password_service: Arc::new(password_service),
                hash_service: Arc::new(hash_service),
                jwt_service: Arc::new(jwt_service),
            })
    }

    // Создание запроса
    fn create_request(body: &serde_json::Value) -> Request<Body> {
        Request::builder()
            .method("POST")
            .uri("/login")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap()
    }

    impl Default for UserShortInfo {
        // Дефолтное заполнение
        fn default() -> Self {
            Self {
                id: 1,
                email: "email@email.com".to_string(),
                password: "qwerty1234".to_string(),
                role: Role::User,
            }
        }
    }

    #[tokio::test]
    async fn status_400_user_not_exists() {
        let jwt_service = MockJwtService::new();
        let password_service = MockPasswordService::new();
        let hash_service = MockHashService::new();
        let mut user_repo = MockUserRepo::new();
        let token_repo = MockTokenRepo::new();

        user_repo
            .expect_get_by_email()
            .times(1)
            .return_once(|_| Ok(None));

        let router = create_router(
            user_repo,
            token_repo,
            password_service,
            hash_service,
            jwt_service,
        );

        let req_body = serde_json::json!({
            "email": "user@example.com",
            "password": "qwerty1234"
        });

        let response = router.oneshot(create_request(&req_body)).await.unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn status_400_wrong_password() {
        let jwt_service = MockJwtService::new();
        let mut password_service = MockPasswordService::new();
        let hash_service = MockHashService::new();
        let mut user_repo = MockUserRepo::new();
        let token_repo = MockTokenRepo::new();

        user_repo
            .expect_get_by_email()
            .times(1)
            .return_once(|_| Ok(Some(UserShortInfo::default())));

        password_service
            .expect_verify_password()
            .times(1)
            .return_once(|_, _| false);

        let router = create_router(
            user_repo,
            token_repo,
            password_service,
            hash_service,
            jwt_service,
        );

        let req_body = serde_json::json!({
            "email": "user@example.com",
            "password": "qwerty1234"
        });

        let response = router.oneshot(create_request(&req_body)).await.unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn status_200_ok() {
        let mut jwt_service = MockJwtService::new();
        let mut password_service = MockPasswordService::new();
        let mut hash_service = MockHashService::new();
        let mut user_repo = MockUserRepo::new();
        let mut token_repo = MockTokenRepo::new();

        user_repo
            .expect_get_by_email()
            .times(1)
            .return_once(|_| Ok(Some(UserShortInfo::default())));

        password_service
            .expect_verify_password()
            .times(1)
            .return_once(|_, _| true);

        token_repo
            .expect_create()
            .withf(|crt| crt.family_id.is_none())
            .times(1)
            .return_once(|_| Ok(RefreshToken::default()));

        hash_service
            .expect_hash()
            .times(1)
            .return_once(|_| "hashed_refresh_token".to_string());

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
            "password": "qwerty1234"
        });

        let response = router.oneshot(create_request(&req_body)).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body_bytes = body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();

        let response_dto: TokensPairDto = serde_json::from_slice(&body_bytes).unwrap();

        assert_eq!(response_dto.access_token, "jwt_token".to_string());
        assert!(!response_dto.refresh_token.is_nil());
    }
}
