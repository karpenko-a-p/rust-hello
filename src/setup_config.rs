use dotenvy::dotenv;
use std::env;

pub struct Config {
    pub database_url: String,
}

pub fn setup_config() -> Config {
    dotenv().expect("Could not load .env file");

    Config {
        database_url: env::var("DATABASE_URL").expect("DATABASE_URL not set"),
    }
}
