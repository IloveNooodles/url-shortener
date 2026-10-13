use diesel::QueryResult;

use crate::{models::Shortener, repository::Repository};

pub(crate) struct Usecase<'usecase, 'db> {
    repository: &'usecase mut Repository<'db>,
}

impl<'usecase, 'db> Usecase<'usecase, 'db> {
    pub fn new(repository: &'usecase mut Repository<'db>) -> Self {
        Self { repository }
    }

    pub fn create_shortener(&mut self, s_url: &str, l_url: &str) -> QueryResult<Shortener> {
        self.repository.create_shortener(s_url, l_url)
    }

    pub fn get_shortener_by_code(&mut self, code: &str) -> QueryResult<Shortener> {
        self.repository.get_shortener_by_code(code)
    }
}
