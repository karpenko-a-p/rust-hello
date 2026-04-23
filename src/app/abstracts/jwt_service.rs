use async_trait::async_trait;

pub struct JwtSignClaims {
    pub id: String,
    pub email: String,
    pub role: String,
}

pub struct JwtClaims {
    pub id: String,
    pub email: String,
    pub role: String,
    pub exp: usize,
}

#[async_trait]
pub trait JwtService: Send + Sync {
    async fn sign(claims: JwtSignClaims) -> String;
    async fn decode(jwt: String) -> JwtClaims;
}
