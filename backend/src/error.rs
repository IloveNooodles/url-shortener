use axum::{Json, http::StatusCode, response::IntoResponse};
use diesel::result::Error as DieselError;
use serde::Serialize;
use tracing::{error, warn};
use url::ParseError;

use crate::repository::shortener::RepoError;

#[derive(Serialize)]
struct ErrorBody {
    error: &'static str,
}

#[derive(Debug)]
pub(crate) enum AppError {
    InvalidUrl,
    DuplicateUrl,
    NotFound,
    InternalServerError(String),
    TitleEmpty,
}

impl From<DieselError> for AppError {
    fn from(value: DieselError) -> Self {
        match value {
            DieselError::NotFound => AppError::NotFound,
            other => AppError::InternalServerError(other.to_string()),
        }
    }
}

impl From<RepoError> for AppError {
    fn from(value: RepoError) -> Self {
        match value {
            RepoError::NotFound => AppError::NotFound,
            RepoError::Conflict => AppError::DuplicateUrl,
            RepoError::Unavailable(reason) => AppError::InternalServerError(reason),
        }
    }
}

impl From<diesel::r2d2::PoolError> for AppError {
    fn from(value: diesel::r2d2::PoolError) -> Self {
        AppError::InternalServerError(value.to_string())
    }
}

impl From<tokio::task::JoinError> for AppError {
    fn from(value: tokio::task::JoinError) -> Self {
        AppError::InternalServerError(value.to_string())
    }
}

impl From<ParseError> for AppError {
    fn from(_: ParseError) -> Self {
        AppError::InvalidUrl
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match self {
            AppError::InvalidUrl => {
                warn!("provided url is not correct");
                (StatusCode::BAD_REQUEST, "invalid url provided")
            }
            AppError::DuplicateUrl => {
                warn!("duplicate url is provided in the database");
                (StatusCode::BAD_REQUEST, "duplicate url")
            }
            AppError::NotFound => {
                warn!("not found");
                (StatusCode::NOT_FOUND, "not found")
            }
            AppError::TitleEmpty => {
                warn!("title is empty");
                (StatusCode::BAD_REQUEST, "title is empty")
            }
            AppError::InternalServerError(reason) => {
                error!(%reason, "request failed");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal server error")
            }
        };

        (status, Json(ErrorBody { error: message })).into_response()
    }
}
