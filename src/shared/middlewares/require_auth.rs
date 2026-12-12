use super::internal::parse_jwt_token;
use crate::shared::contracts::AppState;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::Response;

/// Ограничение роутинга, досутп только для авторизованных пользователей
pub async fn require_auth(
    State(app): State<AppState>,
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let (mut parts, body) = req.into_parts();

    // Парсинг токена, получение параметров
    let claims = parse_jwt_token(&parts, app).map_err(|_| StatusCode::UNAUTHORIZED)?;

    // Доп запись параметров токена в экстеншены
    parts.extensions.insert(claims);

    let req = Request::from_parts(parts, body);

    Ok(next.run(req).await)
}
