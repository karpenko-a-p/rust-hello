use super::shared::parse_jwt_token::parse_jwt_token;
use crate::entities::user::Role;
use crate::web::shared::AppState;
use crate::web::shared::dtos::ErrorDto;
use crate::web::shared::traits::ToJsonRes;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::IntoResponse;

pub async fn require_admin(
    State(app): State<AppState>,
    req: Request,
    next: Next,
) -> impl IntoResponse {
    let (mut parts, body) = req.into_parts();

    let jwt_claims = match parse_jwt_token(&parts, app) {
        Ok(claims) => claims,
        Err(_) => {
            return Err((
                StatusCode::UNAUTHORIZED,
                ErrorDto::message("Invalid authorization token".to_string()).to_json_res(),
            ));
        }
    };

    if jwt_claims.role != Role::Admin.to_string() {
        return Err((
            StatusCode::FORBIDDEN,
            ErrorDto::message("No access".to_string()).to_json_res(),
        ));
    }

    parts.extensions.insert(jwt_claims);

    let req = Request::from_parts(parts, body);

    Ok(next.run(req).await)
}
