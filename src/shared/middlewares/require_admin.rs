use super::internal::parse_jwt_token;
use crate::shared::contracts::AppState;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::IntoResponse;

/// Ограничение роутинга, досутп только для пользователей с ролью администратора
pub async fn require_admin(
    State(app): State<AppState>,
    req: Request,
    next: Next,
) -> impl IntoResponse {
    let (mut parts, body) = req.into_parts();

    // Парсинг токена, получение параметров
    let claims = parse_jwt_token(&parts, app).map_err(|_| StatusCode::UNAUTHORIZED)?;

    // Проверка роли пользователя
    if !claims.role.is_admin() {
        return Err(StatusCode::FORBIDDEN);
    }

    // Доп запись параметров токена в экстеншены
    parts.extensions.insert(claims);

    let origin_request = Request::from_parts(parts, body);

    Ok(next.run(origin_request).await)
}
