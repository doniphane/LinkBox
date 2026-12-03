CREATE TABLE IF NOT EXISTS bookmarks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    url TEXT NOT NULL,
    tag TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%d %H:%M:%S', 'now'))
);

CREATE INDEX IF NOT EXISTS idx_bookmarks_created_at
    ON bookmarks (created_at DESC, id DESC);

CREATE INDEX IF NOT EXISTS idx_bookmarks_tag
    ON bookmarks (tag COLLATE NOCASE);
