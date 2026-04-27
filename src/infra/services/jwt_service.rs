use crate::app::services::jwt_service::{JwtClaims, JwtError, JwtService as AbstractJwtService};
use crate::app::shared::error_message::ErrorMessage;
use crate::entities::user::Role;
use chrono::{Duration, Utc};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

pub struct JwtService {
    jwt_secret: String,
    jwt_token_life_time_hours: u8,
}

impl JwtService {
    pub fn new(jwt_secret: String, jwt_token_life_time_hours: u8) -> Self {
        JwtService {
            jwt_secret,
            jwt_token_life_time_hours,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct JwtEncodeClaims {
    id: i64,
    email: String,
    role: String,
    exp: usize,
}

impl AbstractJwtService for JwtService {
    fn encode(&self, id: i64, email: String, role: Role) -> Result<String, ErrorMessage> {
        let exp = (Utc::now() + Duration::hours(self.jwt_token_life_time_hours as i64)).timestamp()
            as usize;

        jsonwebtoken::encode(
            &Header::default(),
            &JwtEncodeClaims {
                id,
                email,
                role: role.to_string(),
                exp,
            },
            &EncodingKey::from_secret(self.jwt_secret.as_ref()),
        )
        .map_err(|err| err.to_string())
    }

    fn decode(&self, token: String) -> Result<JwtClaims, JwtError> {
        let token_payload = jsonwebtoken::decode::<JwtEncodeClaims>(
            &token,
            &DecodingKey::from_secret(self.jwt_secret.as_ref()),
            &Validation::default(),
        )
        .map_err(|err| JwtError::Internal(err.to_string()))?;

        if token_payload.claims.exp < Utc::now().timestamp() as usize {
            return Err(JwtError::Expired);
        }

        Ok(JwtClaims {
            id: token_payload.claims.id,
            email: token_payload.claims.email,
            role: match token_payload.claims.role.as_str() {
                "Admin" => Role::Admin,
                _ => Role::User,
            },
            exp: token_payload.claims.exp,
        })
    }
}
