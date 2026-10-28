use chrono::Utc;
use rand::distr::{Alphanumeric, SampleString};
use url::Url;

use crate::{error::AppError, models::Shortener, repository::Repository};

pub(crate) struct Usecase<'usecase, 'db> {
    repository: &'usecase mut Repository<'db>,
}

impl<'usecase, 'db> Usecase<'usecase, 'db> {
    pub fn new(repository: &'usecase mut Repository<'db>) -> Self {
        Self { repository }
    }

    pub fn create_shortener(
        &mut self,
        s_url: &str,
        l_url: &str,
        t: &str,
    ) -> Result<Shortener, AppError> {
        let parsed_url = match Url::parse(l_url) {
            Ok(url) => url,
            Err(e) => return Err(AppError::from(e)),
        };

        if !matches!(parsed_url.scheme(), "http" | "https") {
            return Err(AppError::InvalidUrl);
        }

        if t.trim().is_empty() {
            return Err(AppError::TitleEmpty);
        }

        // Generate
        let generate_short_url = s_url.trim().is_empty();
        let mut supplied_short_url = if generate_short_url {
            Alphanumeric.sample_string(&mut rand::rng(), 7)
        } else {
            s_url.to_owned()
        };

        // try generate first

        let status = match self
            .repository
            .create_shortener(&supplied_short_url, l_url, t)
        {
            Ok(res) => Ok(res),
            Err(e) => Err(e),
        };

        if !generate_short_url && !status.is_ok() {
            return Err(AppError::DuplicateUrl);
        }

        // try 5 times
        for _ in 1..5 {
            supplied_short_url = Alphanumeric.sample_string(&mut rand::rng(), 7);
            match self
                .repository
                .create_shortener(&supplied_short_url, l_url, t)
            {
                Ok(res) => return Ok(res),
                Err(_) => continue,
            };
        }

        Err(AppError::InternalServerError(String::from(
            "we receive failing in our side, please try again",
        )))
    }

    pub fn get_shortener_by_code(&mut self, code: &str) -> Result<Shortener, AppError> {
        let mut s = match self.repository.get_shortener_by_code(code) {
            Ok(res) => res,
            Err(e) => return Err(AppError::from(e)),
        };

        // update click count
        s.updated_at = Utc::now().naive_utc();
        s.click = s.click + 1;
        self.repository
            .update_click_count(s)
            .map_err(|e| AppError::from(e))
    }

    pub fn list_shortener(&mut self) -> Result<Vec<Shortener>, AppError> {
        self.repository
            .list_shortener()
            .map_err(|e| AppError::from(e))
    }
}
