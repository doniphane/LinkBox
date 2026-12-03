use std::str::FromStr;
use std::time::Duration;

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};
use sqlx::SqlitePool;

use crate::models::Bookmark;
use crate::server::validation::NewBookmark;

/// Open (and, for file databases, create) the SQLite pool.
pub async fn connect(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::from_str(database_url)?
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal)
        .busy_timeout(Duration::from_secs(5));

    SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await
}

/// Run all embedded migrations. Safe to call on every startup.
pub async fn run_migrations(pool: &SqlitePool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}

/// Insert a validated bookmark and return the stored row.
pub async fn insert_bookmark(
    pool: &SqlitePool,
    bookmark: &NewBookmark,
) -> Result<Bookmark, sqlx::Error> {
    sqlx::query_as::<_, Bookmark>(
        "INSERT INTO bookmarks (title, url, tag) \
         VALUES (?1, ?2, ?3) \
         RETURNING id, title, url, tag, created_at",
    )
    .bind(&bookmark.title)
    .bind(&bookmark.url)
    .bind(bookmark.tag.as_deref())
    .fetch_one(pool)
    .await
}

/// List bookmarks newest first, optionally filtered by an exact tag
/// (case-insensitive).
pub async fn list_bookmarks(
    pool: &SqlitePool,
    tag: Option<&str>,
) -> Result<Vec<Bookmark>, sqlx::Error> {
    match tag {
        Some(tag) => {
            sqlx::query_as::<_, Bookmark>(
                "SELECT id, title, url, tag, created_at FROM bookmarks \
                 WHERE tag = ?1 COLLATE NOCASE \
                 ORDER BY created_at DESC, id DESC",
            )
            .bind(tag)
            .fetch_all(pool)
            .await
        }
        None => {
            sqlx::query_as::<_, Bookmark>(
                "SELECT id, title, url, tag, created_at FROM bookmarks \
                 ORDER BY created_at DESC, id DESC",
            )
            .fetch_all(pool)
            .await
        }
    }
}

/// Return every distinct, non-empty tag, sorted case-insensitively.
pub async fn list_tags(pool: &SqlitePool) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar::<_, String>(
        "SELECT DISTINCT tag FROM bookmarks \
         WHERE tag IS NOT NULL AND trim(tag) <> '' \
         ORDER BY tag COLLATE NOCASE",
    )
    .fetch_all(pool)
    .await
}

/// Delete a bookmark. Returns `false` if no row matched.
pub async fn delete_bookmark(pool: &SqlitePool, id: i64) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM bookmarks WHERE id = ?1")
        .bind(id)
        .execute(pool)
        .await?;

    Ok(result.rows_affected() == 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn test_pool() -> SqlitePool {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory SQLite should connect");

        run_migrations(&pool).await.expect("migrations should run");

        pool
    }

    fn bookmark(title: &str, tag: Option<&str>) -> NewBookmark {
        NewBookmark {
            title: title.to_string(),
            url: format!("https://example.com/{title}"),
            tag: tag.map(str::to_string),
        }
    }

    #[tokio::test]
    async fn inserts_and_lists_bookmarks_newest_first() {
        let pool = test_pool().await;

        let first = insert_bookmark(&pool, &bookmark("First", Some("rust")))
            .await
            .expect("insert first");
        let second = insert_bookmark(&pool, &bookmark("Second", None))
            .await
            .expect("insert second");

        let bookmarks = list_bookmarks(&pool, None).await.expect("list");

        assert_eq!(bookmarks.len(), 2);
        // The second insert has a later id and is the tiebreaker for equal
        // second-resolution timestamps.
        assert_eq!(bookmarks[0].id, second.id);
        assert_eq!(bookmarks[1].id, first.id);
        assert_eq!(bookmarks[0].created_at.len(), 19);
    }

    #[tokio::test]
    async fn filters_by_tag_case_insensitively() {
        let pool = test_pool().await;

        insert_bookmark(&pool, &bookmark("Rust", Some("Rust")))
            .await
            .expect("insert rust");
        insert_bookmark(&pool, &bookmark("Leptos", Some("leptos")))
            .await
            .expect("insert leptos");

        let bookmarks = list_bookmarks(&pool, Some("RUST")).await.expect("filter");

        assert_eq!(bookmarks.len(), 1);
        assert_eq!(bookmarks[0].title, "Rust");
    }

    #[tokio::test]
    async fn lists_distinct_tags_sorted() {
        let pool = test_pool().await;

        insert_bookmark(&pool, &bookmark("A", Some("zebra")))
            .await
            .expect("insert zebra");
        insert_bookmark(&pool, &bookmark("B", Some("Alpha")))
            .await
            .expect("insert alpha");
        insert_bookmark(&pool, &bookmark("C", Some("zebra")))
            .await
            .expect("insert zebra again");
        insert_bookmark(&pool, &bookmark("D", None))
            .await
            .expect("insert untagged");

        let tags = list_tags(&pool).await.expect("list tags");

        assert_eq!(tags, vec!["Alpha".to_string(), "zebra".to_string()]);
    }

    #[tokio::test]
    async fn deletes_only_matching_bookmark() {
        let pool = test_pool().await;

        let kept = insert_bookmark(&pool, &bookmark("Keep", None))
            .await
            .expect("insert kept");
        let removed = insert_bookmark(&pool, &bookmark("Remove", None))
            .await
            .expect("insert removed");

        assert!(delete_bookmark(&pool, removed.id)
            .await
            .expect("delete removed"));
        assert!(!delete_bookmark(&pool, removed.id)
            .await
            .expect("delete again"));

        let bookmarks = list_bookmarks(&pool, None).await.expect("list");

        assert_eq!(bookmarks.len(), 1);
        assert_eq!(bookmarks[0].id, kept.id);
    }
}
