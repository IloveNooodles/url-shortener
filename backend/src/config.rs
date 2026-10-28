use serde::Deserialize;
use std::num::NonZero;

#[derive(Deserialize, Debug)]
pub(crate) struct Config {
    pub(crate) database_url: String,
    pub(crate) app_host: String,
    pub(crate) app_port: NonZero<u16>,
    pub(crate) rust_log: String,
}

pub fn load_config() -> Config {
    dotenvy::dotenv().ok().expect(".env folder is not found");

    Config {
        database_url: std::env::var("DATABASE_URL")
            .expect("env DATABASE_URL should be set in .env"),
        app_host: std::env::var("APP_HOST").expect("env APP_HOST should be set in .env"),
        app_port: std::env::var("APP_PORT")
            .expect("env APP_PORT should be set in .env")
            .parse::<NonZero<u16>>()
            .expect("failed to parse port to 1 - 65536 range"),
        rust_log: std::env::var("RUST_LOG").expect("env RUST_LOG should be set in .env"),
    }
}
