use diesel::SelectableHelper;
use diesel::prelude::*;
use diesel::result::{DatabaseErrorKind, Error as DieselError};

use crate::database::SqliteStore;
use crate::models::shortener::{Model, NewShortener};
use crate::schema::shortener::dsl::*;

pub enum RepoError {
    NotFound,
    Conflict,
    Unavailable(String),
}

impl From<DieselError> for RepoError {
    fn from(value: DieselError) -> Self {
        match value {
            DieselError::NotFound => RepoError::NotFound,
            DieselError::DatabaseError(DatabaseErrorKind::UniqueViolation, _) => {
                RepoError::Conflict
            }
            other => RepoError::Unavailable(other.to_string()),
        }
    }
}

pub trait Repository {
    fn list_shortener(&mut self) -> Result<Vec<Model>, RepoError>;
    fn get_shortener_by_code(&mut self, code: &str) -> Result<Model, RepoError>;
    fn create_shortener(&mut self, s_url: &str, l_url: &str, t: &str) -> Result<Model, RepoError>;
    fn update_click_count(&mut self, s: Model) -> Result<Model, RepoError>;
}

impl<'a> Repository for SqliteStore<'a> {
    fn list_shortener(&mut self) -> Result<Vec<Model>, RepoError> {
        shortener
            .select(Model::as_select())
            .load(self.conn)
            .map_err(RepoError::from)
    }

    fn get_shortener_by_code(&mut self, code: &str) -> Result<Model, RepoError> {
        shortener
            .filter(short_url.eq(code))
            .select(Model::as_select())
            .first(self.conn)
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

    fn update_click_count(&mut self, s: Model) -> Result<Model, RepoError> {
        diesel::update(shortener.filter(id.eq(s.id)))
            .set((click.eq(s.click), updated_at.eq(s.updated_at)))
            .returning(Model::as_returning())
            .get_result(self.conn)
            .map_err(RepoError::from)
    }
}
