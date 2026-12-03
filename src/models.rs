use leptos::prelude::{FromServerFnError, ServerFnErrorErr};
use leptos::server_fn::codec::JsonEncoding;
use serde::{Deserialize, Serialize};

/// A bookmark as it is sent between the server and the browser.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct Bookmark {
    pub id: i64,
    pub title: String,
    pub url: String,
    pub tag: Option<String>,
    /// UTC timestamp in `YYYY-MM-DD HH:MM:SS` format, produced by SQLite.
    pub created_at: String,
}

/// Typed error returned by LinkBox server functions.
///
/// Validation errors carry a list of human-readable messages so the UI can
/// display all of them at once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppError {
    Validation(Vec<String>),
    NotFound,
    Internal(String),
}

impl AppError {
    pub fn internal(message: impl Into<String>) -> Self {
        Self::Internal(message.into())
    }
}

impl FromServerFnError for AppError {
    type Encoder = JsonEncoding;

    fn from_server_fn_error(value: ServerFnErrorErr) -> Self {
        Self::Internal(value.to_string())
    }
}

/// Human-readable messages for an [`AppError`].
pub fn error_messages(error: &AppError) -> Vec<String> {
    match error {
        AppError::Validation(messages) => messages.clone(),
        AppError::NotFound => vec!["That bookmark no longer exists.".to_string()],
        AppError::Internal(message) => vec![message.clone()],
    }
}
