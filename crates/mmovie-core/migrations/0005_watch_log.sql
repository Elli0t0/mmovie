CREATE TABLE watch_log (
  id         INTEGER PRIMARY KEY,
  title_id   INTEGER NOT NULL REFERENCES titles(id) ON DELETE CASCADE,
  file_id    INTEGER REFERENCES files(id) ON DELETE SET NULL,
  watched_at INTEGER NOT NULL DEFAULT (unixepoch())
);
CREATE INDEX idx_watch_log_time ON watch_log(watched_at DESC);
