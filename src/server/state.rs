use sqlx::SqlitePool;

/// Shared server state, provided to every Leptos server function through
/// the request-scoped context.
#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
}
