use leptos::prelude::*;

use crate::models::{AppError, Bookmark};

#[cfg(feature = "ssr")]
fn app_state() -> Result<crate::server::state::AppState, AppError> {
    use_context::<crate::server::state::AppState>()
        .ok_or_else(|| AppError::internal("Application state is unavailable."))
}

#[cfg(feature = "ssr")]
fn database_error(context: &str, error: sqlx::Error) -> AppError {
    leptos::logging::error!("{context}: {error}");
    AppError::internal("The bookmark database could not be reached. Please try again.")
}

#[server]
pub async fn add_bookmark(title: String, url: String, tag: String) -> Result<Bookmark, AppError> {
    use crate::server::db;
    use crate::server::validation::validate_bookmark;

    let state = app_state()?;
    let bookmark = validate_bookmark(&title, &url, &tag).map_err(AppError::Validation)?;

    db::insert_bookmark(&state.pool, &bookmark)
        .await
        .map_err(|error| database_error("could not insert bookmark", error))
}

#[server]
pub async fn list_bookmarks(tag: String) -> Result<Vec<Bookmark>, AppError> {
    use crate::server::db;

    let state = app_state()?;
    let tag = tag.trim();
    let tag = (!tag.is_empty()).then_some(tag);

    db::list_bookmarks(&state.pool, tag)
        .await
        .map_err(|error| database_error("could not list bookmarks", error))
}

#[server]
pub async fn list_tags() -> Result<Vec<String>, AppError> {
    use crate::server::db;

    let state = app_state()?;

    db::list_tags(&state.pool)
        .await
        .map_err(|error| database_error("could not list tags", error))
}

#[server]
pub async fn delete_bookmark(id: i64) -> Result<(), AppError> {
    use crate::server::db;

    let state = app_state()?;

    match db::delete_bookmark(&state.pool, id).await {
        Ok(true) => Ok(()),
        Ok(false) => Err(AppError::NotFound),
        Err(error) => Err(database_error("could not delete bookmark", error)),
    }
}
