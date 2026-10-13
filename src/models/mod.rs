use diesel::{Queryable, Selectable, prelude::Insertable, sqlite};
use serde::Serialize;

#[derive(Queryable, Selectable, Serialize)]
#[diesel(check_for_backend(sqlite::Sqlite))]
#[diesel(table_name = crate::schema::shortener)]
pub struct Shortener {
    pub short_url: String,
    pub long_url: String,
    pub id: i32,
}

#[derive(Insertable)]
#[diesel(table_name = crate::schema::shortener)]
pub struct NewShortener<'a> {
    pub short_url: &'a str,
    pub long_url: &'a str,
}

impl std::fmt::Display for Shortener {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(
            f,
            "id: {}, short_url: {}, long_url: {}",
            self.id, self.short_url, self.long_url
        )
    }
}
