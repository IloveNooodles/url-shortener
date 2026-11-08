use std::collections::BTreeMap;

use chrono::Utc;

use crate::{
    models::shortener::Model,
    repository::shortener::{RepoError, Repository},
};

#[derive(Default)]
pub(crate) struct InMemoryStore {
    rows: BTreeMap<String, Model>,
    next_id: i32,
}

impl Repository for InMemoryStore {
    fn list_shortener(&mut self) -> Result<Vec<Model>, RepoError> {
        Ok(self.rows.values().cloned().collect())
    }

    fn create_shortener(&mut self, s_url: &str, l_url: &str, t: &str) -> Result<Model, RepoError> {
        if self.rows.contains_key(s_url) {
            return Err(RepoError::Conflict);
        }
        self.next_id += 1;
        let now = Utc::now().naive_utc();
        let row = Model {
            id: self.next_id,
            short_url: s_url.to_owned(),
            long_url: l_url.to_owned(),
            click: 0,
            title: t.to_owned(),
            created_at: now,
            updated_at: now,
        };
        self.rows.insert(s_url.to_owned(), row.clone());
        Ok(row)
    }

    fn record_click(&mut self, code: &str) -> Result<Model, RepoError> {
        let row = self.rows.get_mut(code).ok_or(RepoError::NotFound)?;
        row.click += 1;
        row.updated_at = Utc::now().naive_utc();
        Ok(row.clone())
    }
}
