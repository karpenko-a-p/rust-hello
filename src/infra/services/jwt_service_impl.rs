use crate::shared::{
    contracts::{Claims, Role},
    ports::{JwtError, JwtService},
};
use chrono::{Duration, Utc};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, errors::ErrorKind};

/// реализация сервиса JwtService
pub struct JwtServiceImpl {
    jwt_secret: String,
    jwt_token_life_time_hours: u8,
}

impl JwtServiceImpl {
    /// Создания нового сервиса
    pub fn new(jwt_secret: String, jwt_token_life_time_hours: u8) -> Self {
        Self {
            jwt_secret,
            jwt_token_life_time_hours,
        }
    }
}

impl JwtService for JwtServiceImpl {
    fn encode(&self, id: i64, email: String, role: Role) -> Result<String, JwtError> {
        let exp = (Utc::now() + Duration::hours(self.jwt_token_life_time_hours as i64)).timestamp();

        jsonwebtoken::encode(
            &Header::default(),
            &Claims {
                id,
                email,
                role,
                exp,
            },
            &EncodingKey::from_secret(self.jwt_secret.as_ref()),
        )
        .map_err(JwtError::Internal)
    }

    fn decode(&self, token: &str) -> Result<Claims, JwtError> {
        jsonwebtoken::decode::<Claims>(
            &token,
            &DecodingKey::from_secret(self.jwt_secret.as_ref()),
            &Validation::default(),
        )
        .map(|token| token.claims)
        .map_err(|e| match e.kind() {
            ErrorKind::ExpiredSignature => JwtError::Expired,
            ErrorKind::InvalidSignature
            | ErrorKind::InvalidToken
            | ErrorKind::Base64(_)
            | ErrorKind::Json(_)
            | ErrorKind::Utf8(_) => JwtError::Invalid,
            _ => JwtError::Internal(e),
        })
    }
}
