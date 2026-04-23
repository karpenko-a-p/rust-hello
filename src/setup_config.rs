use dotenvy::dotenv;
use std::env;

pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
}

pub fn setup_config() -> Config {
    dotenv().expect("Could not load .env file");

    Config {
        database_url: env::var("DATABASE_URL").expect("DATABASE_URL not set"),
        jwt_secret: env::var("JWT_SECRET").expect("JWT_SECRET not set"),
    }
}
