use super::internal::parse_jwt_token;
use crate::shared::contracts::AppState;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::Response;

/// Проверка авторизации пользователя
pub async fn require_auth(
    State(app): State<AppState>,
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let (mut parts, body) = req.into_parts();

    let claims = parse_jwt_token(&parts, app).map_err(|_| StatusCode::UNAUTHORIZED)?;

    parts.extensions.insert(claims);

    let req = Request::from_parts(parts, body);

    Ok(next.run(req).await)
}
