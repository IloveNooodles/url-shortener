use diesel::SelectableHelper;
use diesel::prelude::*;

use crate::database::SqliteStore;
use crate::models::{NewShortener, Shortener};
use crate::schema::shortener::dsl::*;

pub trait ShortenerRepository {
    fn list_shortener(&mut self) -> QueryResult<Vec<Shortener>>;
    fn get_shortener_by_code(&mut self, code: &str) -> QueryResult<Shortener>;
    fn create_shortener(&mut self, s_url: &str, l_url: &str, t: &str) -> QueryResult<Shortener>;
    fn update_click_count(&mut self, s: Shortener) -> QueryResult<Shortener>;
}

impl<'a> ShortenerRepository for SqliteStore<'a> {
    fn list_shortener(&mut self) -> QueryResult<Vec<Shortener>> {
        shortener.select(Shortener::as_select()).load(self.conn)
    }

    fn get_shortener_by_code(&mut self, code: &str) -> QueryResult<Shortener> {
        shortener
            .filter(short_url.eq(code))
            .select(Shortener::as_select())
            .first(self.conn)
    }

    fn create_shortener(&mut self, s_url: &str, l_url: &str, t: &str) -> QueryResult<Shortener> {
        let new_shortener = NewShortener {
            short_url: s_url,
            long_url: l_url,
            title: t,
        };

        diesel::insert_into(shortener)
            .values(&new_shortener)
            .returning(Shortener::as_returning())
            .get_result(self.conn)
    }

    fn update_click_count(&mut self, s: Shortener) -> QueryResult<Shortener> {
        diesel::update(shortener.filter(id.eq(s.id)))
            .set((click.eq(s.click), updated_at.eq(s.updated_at)))
            .returning(Shortener::as_returning())
            .get_result(self.conn)
    }
}
