use rand::distr::{Alphanumeric, SampleString};
use url::Url;

use crate::{error::AppError, models::shortener::Model, repository::shortener::Repository};

pub(crate) struct Usecase<R: Repository> {
    repository: R,
}

impl<R: Repository> Usecase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub fn create_shortener(
        &mut self,
        s_url: &str,
        l_url: &str,
        t: &str,
    ) -> Result<Model, AppError> {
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

        match self
            .repository
            .create_shortener(&supplied_short_url, l_url, t)
        {
            Ok(res) => return Ok(res),
            Err(_) if !generate_short_url => return Err(AppError::DuplicateUrl),
            Err(_) => {}
        };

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

    pub fn get_shortener_by_code(&mut self, code: &str) -> Result<Model, AppError> {
        self.repository.record_click(code).map_err(AppError::from)
    }

    pub fn list_shortener(&mut self) -> Result<Vec<Model>, AppError> {
        self.repository.list_shortener().map_err(AppError::from)
    }
}
