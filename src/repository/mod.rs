use diesel::prelude::*;
use diesel::{SelectableHelper, SqliteConnection};

use crate::models::{NewShortener, Shortener};
use crate::schema::shortener::dsl::*;

pub(crate) struct Repository<'a> {
    conn: &'a mut SqliteConnection,
}

impl<'a> Repository<'a> {
    pub(crate) fn new(conn: &'a mut SqliteConnection) -> Self {
        Self { conn }
    }

    pub(crate) fn list_shortener(&mut self) -> Vec<Shortener> {
        shortener
            .select(Shortener::as_select())
            .load(self.conn)
            .expect("error query from db")
    }

    pub(crate) fn get_shortener(&mut self, shortener_id: i32) -> Shortener {
        shortener
            .filter(id.eq(shortener_id))
            .select(Shortener::as_select())
            .first(self.conn)
            .expect("shortener data not found")
    }

    pub(crate) fn get_shortener_by_code(&mut self, code: &str) -> QueryResult<Shortener> {
        shortener
            .filter(short_url.eq(code))
            .select(Shortener::as_select())
            .first(self.conn)
    }

    pub(crate) fn create_shortener(&mut self, s_url: &str, l_url: &str) -> QueryResult<Shortener> {
        let new_shortener = NewShortener {
            short_url: s_url,
            long_url: l_url,
        };

        diesel::insert_into(shortener)
            .values(&new_shortener)
            .returning(Shortener::as_returning())
            .get_result(self.conn)
    }
}
