use diesel::result::{DatabaseErrorKind, Error as DieselError};

use crate::models::shortener::Model;

#[derive(Debug)]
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
    fn create_shortener(&mut self, s_url: &str, l_url: &str, t: &str) -> Result<Model, RepoError>;
    fn record_click(&mut self, s: &str) -> Result<Model, RepoError>;
}
