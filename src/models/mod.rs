use chrono::NaiveDateTime;
use diesel::{Queryable, Selectable, prelude::Insertable, sqlite};
use serde::Serialize;

#[derive(Queryable, Selectable, Serialize)]
#[diesel(check_for_backend(sqlite::Sqlite))]
#[diesel(table_name = crate::schema::shortener)]
pub struct Shortener {
    pub id: i32,
    pub short_url: String,
    pub long_url: String,
    pub click: i32,
    pub title: String,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}

#[derive(Insertable)]
#[diesel(table_name = crate::schema::shortener)]
pub struct NewShortener<'a> {
    pub short_url: &'a str,
    pub long_url: &'a str,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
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
