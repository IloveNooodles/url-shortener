use crate::config;
use diesel::{Connection, SqliteConnection};

pub fn connect_database(config: &config::Config) -> SqliteConnection {
    SqliteConnection::establish(&config.database_url)
        .expect("failed to connect to sqlite3 database")
}
