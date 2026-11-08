use chrono::Utc;
use diesel::r2d2::{ConnectionManager, Pool};
use diesel::{SelectableHelper, SqliteConnection, prelude::*};

use crate::config;
use crate::models::shortener::{Model, NewShortener};
use crate::repository::shortener::{RepoError, Repository};
use crate::schema::shortener::dsl::*;

pub struct SqliteStore<'a> {
    pub(crate) conn: &'a mut SqliteConnection,
}

impl<'a> SqliteStore<'a> {
    pub fn new(conn: &'a mut SqliteConnection) -> Self {
        Self { conn }
    }
}

impl<'a> Repository for SqliteStore<'a> {
    fn list_shortener(&mut self) -> Result<Vec<Model>, RepoError> {
        shortener
            .select(Model::as_select())
            .load(self.conn)
            .map_err(RepoError::from)
    }

    fn create_shortener(&mut self, s_url: &str, l_url: &str, t: &str) -> Result<Model, RepoError> {
        let new_shortener = NewShortener {
            short_url: s_url,
            long_url: l_url,
            title: t,
        };

        diesel::insert_into(shortener)
            .values(&new_shortener)
            .returning(Model::as_returning())
            .get_result(self.conn)
            .map_err(RepoError::from)
    }

    fn record_click(&mut self, code: &str) -> Result<Model, RepoError> {
        diesel::update(shortener.filter(short_url.eq(code)))
            .set((click.eq(click + 1), updated_at.eq(Utc::now().naive_utc())))
            .returning(Model::as_returning())
            .get_result(self.conn)
            .map_err(RepoError::from)
    }
}

pub type DbPool = Pool<ConnectionManager<SqliteConnection>>;

pub fn connect_database(config: &config::Config) -> DbPool {
    let manager = ConnectionManager::<SqliteConnection>::new(&config.database_url);
    Pool::builder()
        .build(manager)
        .expect("failed to connect to sqlite3 database")
}
