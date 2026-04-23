pub enum JwtError {
    Internal(String),
    Expired,
}

pub struct JwtClaims {
    pub id: String,
    pub email: String,
    pub role: String,
    pub exp: usize,
    // Below optional (check jsonwebtoken docs)
    // pub aud: String,
    // pub iat: usize,
    // pub iss: String,
    // pub nbf: usize,
    // pub sub: String,
}

pub trait JwtService: Send + Sync {
    fn encode(&self, id: String, email: String, role: String) -> Result<String, JwtError>;

    fn decode(&self, token: String) -> Result<JwtClaims, JwtError>;
}
