use super::shared::parse_jwt_token::parse_jwt_token;
use crate::entities::user::Role;
use crate::web::shared::AppState;
use crate::web::shared::dtos::ErrorDto;
use crate::web::shared::traits::ToJsonRes;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

pub async fn require_admin(
    State(app): State<AppState>,
    req: Request,
    next: Next,
) -> Result<Response, Response> {
    let (mut parts, body) = req.into_parts();

    let jwt_claims =
        parse_jwt_token(&parts, app).map_err(|_| StatusCode::UNAUTHORIZED.into_response())?;

    if !matches!(jwt_claims.role, Role::Admin) {
        let forbidden_error = (
            StatusCode::FORBIDDEN,
            ErrorDto::message("No access".to_string()).to_json_res(),
        );
        return Err(forbidden_error.into_response());
    }

    parts.extensions.insert(jwt_claims);

    let req = Request::from_parts(parts, body);

    Ok(next.run(req).await)
}
