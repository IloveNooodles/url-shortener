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

#[cfg(test)]
mod test {
    use super::*;
    use crate::database::memory::InMemoryStore;

    #[test]
    fn rejects_non_http_scheme() {
        let mut usecase = Usecase::new(InMemoryStore::default());
        let result = usecase.create_shortener("", "ftp://example.com", "example");
        assert!(matches!(result, Err(AppError::InvalidUrl)))
    }

    #[test]
    fn creates_exactly_one_row_for_a_generated_slug() {
        let mut usecase = Usecase::new(InMemoryStore::default());
        let created = usecase
            .create_shortener("", "https://example.com", "Example")
            .unwrap();
        assert_eq!(created.short_url.len(), 7);
        assert_eq!(created.click, 0);
        assert_eq!(usecase.list_shortener().unwrap().len(), 1);
    }

    #[test]
    fn supplied_duplicate_slug_is_a_duplicate_url_error() {
        let mut store = InMemoryStore::default();
        store
            .create_shortener("taken", "https://a.example", "A")
            .unwrap();
        let mut usecase = Usecase::new(store);
        let result = usecase.create_shortener("taken", "https://b.example", "B");
        assert!(matches!(result, Err(AppError::DuplicateUrl)));
    }

    #[test]
    fn click_increments_and_missing_code_is_not_found() {
        let mut store = InMemoryStore::default();
        store
            .create_shortener("abc", "https://example.com", "Example")
            .unwrap();
        let mut usecase = Usecase::new(store);
        assert_eq!(usecase.get_shortener_by_code("abc").unwrap().click, 1);
        assert_eq!(usecase.get_shortener_by_code("abc").unwrap().click, 2);
        assert!(matches!(
            usecase.get_shortener_by_code("missing"),
            Err(AppError::NotFound)
        ));
    }

    #[test]
    fn rejects_empty_title() {
        let mut usecase = Usecase::new(InMemoryStore::default());
        let result = usecase.create_shortener("", "https://example.com", "   ");
        assert!(matches!(result, Err(AppError::TitleEmpty)));
    }
}
