use crate::web::shared::AppState;
use axum::extract::{Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::Next;
use axum::response::IntoResponse;

#[rustfmt::skip]
fn unauthorized_err_response() -> impl IntoResponse {
    (StatusCode::UNAUTHORIZED, "Invalid authorization token".into_response())
}

pub async fn require_auth(
    State(app): State<AppState>,
    mut req: Request,
    next: Next,
) -> impl IntoResponse {
    let (mut parts, body) = req.into_parts();

    let token = parts
        .headers
        .get(header::AUTHORIZATION)
        .and_then(|val| val.to_str().ok())
        .ok_or(unauthorized_err_response())?;

    if token.starts_with("Bearer ") {
        return Err(unauthorized_err_response());
    }

    let jwt_claims = app
        .jwt_service
        .decode(token[7..].to_string())
        .map_err(|_| unauthorized_err_response())?;

    parts.extensions.insert(jwt_claims);

    let req = Request::from_parts(parts, body);

    Ok(next.run(req).await)
}
