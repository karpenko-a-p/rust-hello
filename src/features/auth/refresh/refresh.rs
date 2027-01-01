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
    let refresh_token = Uuid::new_v4();

    token_repo
        .create(CreateRefreshToken {
            user_id: user.id,
            family_id: Some(family_id),
            token_hash: hash_service.hash(&refresh_token.to_string()),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        features::auth::{
            RefreshToken, UserShortInfo, token_repo::MockTokenRepo, user_repo::MockUserRepo,
        },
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
            .route("/refresh", post(refresh))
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
            .uri("/refresh")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap()
    }

    #[tokio::test]
    async fn status_401_token_not_found() {
        let jwt_service = MockJwtService::new();
        let password_service = MockPasswordService::new();
        let mut hash_service = MockHashService::new();
        let user_repo = MockUserRepo::new();
        let mut token_repo = MockTokenRepo::new();

        hash_service
            .expect_hash()
            .times(1)
            .return_once(|_| "hashed_refresh_token".to_string());

        token_repo.expect_get_by_hash().return_once(|_| Ok(None));

        let router = create_router(
            user_repo,
            token_repo,
            password_service,
            hash_service,
            jwt_service,
        );

        let req_body = serde_json::json!({
            "refresh_token": "ebb1ee3d-8571-44c6-9884-221761d8fb10"
        });

        let response = router.oneshot(create_request(&req_body)).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn status_401_token_revoked() {
        let jwt_service = MockJwtService::new();
        let password_service = MockPasswordService::new();
        let mut hash_service = MockHashService::new();
        let user_repo = MockUserRepo::new();
        let mut token_repo = MockTokenRepo::new();

        hash_service
            .expect_hash()
            .times(1)
            .return_once(|_| "hashed_refresh_token".to_string());

        let mut rt = RefreshToken::default();
        rt.revoked_at = Some(Utc::now());

        token_repo
            .expect_get_by_hash()
            .times(1)
            .return_once(|_| Ok(Some(rt)));

        token_repo
            .expect_revoke_family()
            .times(1)
            .return_once(|_| Ok(1));

        let router = create_router(
            user_repo,
            token_repo,
            password_service,
            hash_service,
            jwt_service,
        );

        let req_body = serde_json::json!({
            "refresh_token": "ebb1ee3d-8571-44c6-9884-221761d8fb10"
        });

        let response = router.oneshot(create_request(&req_body)).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn status_401_token_expired() {
        let jwt_service = MockJwtService::new();
        let password_service = MockPasswordService::new();
        let mut hash_service = MockHashService::new();
        let user_repo = MockUserRepo::new();
        let mut token_repo = MockTokenRepo::new();

        hash_service
            .expect_hash()
            .times(1)
            .return_once(|_| "hashed_refresh_token".to_string());

        let mut rt = RefreshToken::default();
        rt.expires_at = Utc::now() - Duration::milliseconds(1);

        token_repo
            .expect_get_by_hash()
            .times(1)
            .return_once(|_| Ok(Some(rt)));

        token_repo
            .expect_revoke_family()
            .times(0)
            .return_once(|_| Ok(0));

        let router = create_router(
            user_repo,
            token_repo,
            password_service,
            hash_service,
            jwt_service,
        );

        let req_body = serde_json::json!({
            "refresh_token": "ebb1ee3d-8571-44c6-9884-221761d8fb10"
        });

        let response = router.oneshot(create_request(&req_body)).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn status_401_user_owner_not_found() {
        let jwt_service = MockJwtService::new();
        let password_service = MockPasswordService::new();
        let mut hash_service = MockHashService::new();
        let mut user_repo = MockUserRepo::new();
        let mut token_repo = MockTokenRepo::new();

        hash_service
            .expect_hash()
            .times(1)
            .return_once(|_| "hashed_refresh_token".to_string());

        let mut rt = RefreshToken::default();
        rt.expires_at = Utc::now() + Duration::days(1);

        token_repo
            .expect_get_by_hash()
            .times(1)
            .return_once(|_| Ok(Some(rt)));

        token_repo
            .expect_revoke_family()
            .times(1)
            .return_once(|_| Ok(1));

        user_repo
            .expect_get_by_id()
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
            "refresh_token": "ebb1ee3d-8571-44c6-9884-221761d8fb10"
        });

        let response = router.oneshot(create_request(&req_body)).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn status_200_ok() {
        let mut jwt_service = MockJwtService::new();
        let password_service = MockPasswordService::new();
        let mut hash_service = MockHashService::new();
        let mut user_repo = MockUserRepo::new();
        let mut token_repo = MockTokenRepo::new();

        hash_service
            .expect_hash()
            .times(2)
            .returning(|_| "hashed_refresh_token".to_string());

        let mut rt = RefreshToken::default();
        rt.expires_at = Utc::now() + Duration::days(1);

        token_repo
            .expect_get_by_hash()
            .times(1)
            .return_once(|_| Ok(Some(rt)));

        user_repo
            .expect_get_by_id()
            .times(1)
            .return_once(|_| Ok(Some(UserShortInfo::default())));

        token_repo
            .expect_create()
            .withf(|crt| crt.family_id.is_some())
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
            "refresh_token": "ebb1ee3d-8571-44c6-9884-221761d8fb10"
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
