use crate::{
    error::AppError, models::Shortener, repository::Repository, state::AppState, usecase::Usecase,
};
use axum::{
    Json,
    extract::{Path, State},
    response::Redirect,
};
use serde::Deserialize;
use tracing::info;

pub async fn health_check() -> &'static str {
    info!("application healthy");
    "Healthy"
}

#[derive(Deserialize)]
pub struct CreateUrlRequest {
    short_url: Option<String>,
    long_url: String,
    title: String,
}

pub async fn create_url(
    State(state): State<AppState>,
    Json(input): Json<CreateUrlRequest>,
) -> Result<Json<Shortener>, AppError> {
    let pool = state.db_pool.clone();
    let result = tokio::task::spawn_blocking(move || -> Result<Shortener, AppError> {
        let mut conn = pool
            .get()
            .map_err(|error| AppError::InternalServerError(error.to_string()))?;
        let mut repository = Repository::new(&mut conn);
        let mut usecase = Usecase::new(&mut repository);
        Ok(usecase.create_shortener(
            &input.short_url.as_deref().unwrap_or(""),
            &input.long_url,
            &input.title,
        )?)
    })
    .await
    .map_err(|error| AppError::InternalServerError(error.to_string()))??;

    Ok(Json(result))
}

pub async fn list_url(State(state): State<AppState>) -> Result<Json<Vec<Shortener>>, AppError> {
    let pool = state.db_pool.clone();
    let result = tokio::task::spawn_blocking(move || -> Result<Vec<Shortener>, AppError> {
        let mut conn = pool
            .get()
            .map_err(|error| AppError::InternalServerError(error.to_string()))?;
        let mut repository = Repository::new(&mut conn);
        let mut usecase = Usecase::new(&mut repository);
        Ok(usecase.list_shortener()?)
    })
    .await
    .map_err(|e| AppError::InternalServerError(e.to_string()))??;

    Ok(Json(result))
}

pub async fn get_url(
    State(state): State<AppState>,
    Path(short_code): Path<String>,
) -> Result<Redirect, AppError> {
    let pool = state.db_pool.clone();
    let result = tokio::task::spawn_blocking(move || -> Result<Shortener, AppError> {
        let mut conn = pool
            .get()
            .map_err(|error| AppError::InternalServerError(error.to_string()))?;
        let mut repository = Repository::new(&mut conn);
        let mut usecase = Usecase::new(&mut repository);
        Ok(usecase.get_shortener_by_code(&short_code)?)
    })
    .await
    .map_err(|error| AppError::InternalServerError(error.to_string()))??;

    Ok(Redirect::temporary(&result.long_url.to_string()))
}
