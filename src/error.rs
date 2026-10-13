use axum::{Json, http::StatusCode, response::IntoResponse};
use diesel::result::Error as DieselError;
use serde::Serialize;
use tracing::{error, warn};

#[derive(Serialize)]
struct ErrorBody {
    error: &'static str,
}

pub(crate) enum AppError {
    NotFound,
    InternalServerError(String),
}

impl From<DieselError> for AppError {
    fn from(value: DieselError) -> Self {
        match value {
            DieselError::NotFound => AppError::NotFound,
            other => AppError::InternalServerError(other.to_string()),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match self {
            AppError::NotFound => {
                warn!("not found");
                (StatusCode::NOT_FOUND, "not found")
            }
            AppError::InternalServerError(reason) => {
                error!(%reason, "request failed");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal server error")
            }
        };

        (status, Json(ErrorBody { error: message })).into_response()
    }
}
