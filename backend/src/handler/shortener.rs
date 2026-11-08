use crate::{
    database::SqliteStore, error::AppError, models::shortener::Model, state::AppState,
    usecase::shortener::Usecase,
};
use axum::{
    Json,
    extract::{Path, State},
    response::Redirect,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct CreateUrlRequest {
    short_url: Option<String>,
    long_url: String,
    title: String,
}

pub async fn with_usecase<T, F>(state: &AppState, work: F) -> Result<T, AppError>
where
    T: Send + 'static,
    F: FnOnce(&mut Usecase<SqliteStore<'_>>) -> Result<T, AppError> + Send + 'static,
{
    let pool = state.db_pool.clone();
    tokio::task::spawn_blocking(move || {
        let mut conn = pool.get()?;
        let mut usecase = Usecase::new(SqliteStore::new(&mut conn));
        work(&mut usecase)
    })
    .await?
}

pub async fn create_url(
    State(state): State<AppState>,
    Json(input): Json<CreateUrlRequest>,
) -> Result<Json<Model>, AppError> {
    let result = with_usecase(&state, move |usecase| {
        usecase.create_shortener(
            &input.short_url.as_deref().unwrap_or(""),
            &input.long_url,
            &input.title,
        )
    })
    .await?;

    Ok(Json(result))
}

pub async fn list_url(State(state): State<AppState>) -> Result<Json<Vec<Model>>, AppError> {
    let result = with_usecase(&state, |usecase| usecase.list_shortener()).await?;

    Ok(Json(result))
}

pub async fn get_url(
    State(state): State<AppState>,
    Path(short_code): Path<String>,
) -> Result<Redirect, AppError> {
    let result = with_usecase(&state, move |usecase| {
        usecase.get_shortener_by_code(&short_code)
    })
    .await?;

    Ok(Redirect::temporary(&result.long_url.to_string()))
}
