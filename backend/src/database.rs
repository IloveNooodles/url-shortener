use crate::config;
use diesel::{
    SqliteConnection,
    r2d2::{ConnectionManager, Pool},
};

pub struct SqliteStore<'a> {
    pub(crate) conn: &'a mut SqliteConnection,
}

impl<'a> SqliteStore<'a> {
    pub fn new(conn: &'a mut SqliteConnection) -> Self {
        Self { conn }
    }
}

pub type DbPool = Pool<ConnectionManager<SqliteConnection>>;

pub fn connect_database(config: &config::Config) -> DbPool {
    let manager = ConnectionManager::<SqliteConnection>::new(&config.database_url);
    Pool::builder()
        .build(manager)
        .expect("failed to connect to sqlite3 database")
}
