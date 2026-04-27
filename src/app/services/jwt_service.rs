use crate::app::shared::error_message::ErrorMessage;
use crate::entities::user::Role;

pub enum JwtError {
    Internal(String),
    Expired,
}

#[derive(Clone)]
pub struct JwtClaims {
    pub id: i64,
    pub email: String,
    pub role: Role,
    pub exp: usize,
    // Below optional (check jsonwebtoken docs)
    // pub aud: String,
    // pub iat: usize,
    // pub iss: String,
    // pub nbf: usize,
    // pub sub: String,
}

pub trait JwtService: Send + Sync {
    fn encode(&self, id: i64, email: String, role: Role) -> Result<String, ErrorMessage>;

    fn decode(&self, token: String) -> Result<JwtClaims, JwtError>;
}
