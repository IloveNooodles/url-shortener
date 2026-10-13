use diesel::QueryResult;
use rand::distr::{Alphanumeric, SampleString};
use url::{ParseError, Url};

use crate::{error::AppError, models::Shortener, repository::Repository};

pub(crate) struct Usecase<'usecase, 'db> {
    repository: &'usecase mut Repository<'db>,
}

impl<'usecase, 'db> Usecase<'usecase, 'db> {
    pub fn new(repository: &'usecase mut Repository<'db>) -> Self {
        Self { repository }
    }

    pub fn create_shortener(&mut self, s_url: &str, l_url: &str) -> Result<Shortener, AppError> {
        let parsed_url = match Url::parse(l_url) {
            Ok(url) => url,
            Err(e) => return Err(AppError::from(e)),
        };

        if !matches!(parsed_url.scheme(), "http" | "https") {
            return Err(AppError::InvalidUrl);
        }

        // Generate
        let generate_short_url = s_url.trim().is_empty();
        let mut supplied_short_url = if generate_short_url {
            Alphanumeric.sample_string(&mut rand::rng(), 7)
        } else {
            s_url.to_owned()
        };

        // try generate first

        let status = match self.repository.create_shortener(&supplied_short_url, l_url) {
            Ok(res) => Ok(res),
            Err(e) => Err(e),
        };

        if !generate_short_url && !status.is_ok() {
            return Err(AppError::DuplicateUrl);
        }

        // try 5 times
        for _ in 1..5 {
            supplied_short_url = Alphanumeric.sample_string(&mut rand::rng(), 7);
            match self.repository.create_shortener(&supplied_short_url, l_url) {
                Ok(res) => return Ok(res),
                Err(_) => continue,
            };
        }

        Err(AppError::InternalServerError(String::from(
            "we receive failing in our side, please try again",
        )))
    }

    pub fn get_shortener_by_code(&mut self, code: &str) -> Result<Shortener, AppError> {
        self.repository
            .get_shortener_by_code(code)
            .map_err(|e| AppError::from(e))
    }

    pub fn list_shortener(&mut self) -> Result<Vec<Shortener>, AppError> {
        self.repository
            .list_shortener()
            .map_err(|e| AppError::from(e))
    }
}
