ALTER TABLE user_data ADD COLUMN watchlist INTEGER NOT NULL DEFAULT 0;

-- Entries imported from a Letterboxd CSV export. Ownership is matched
-- live against `titles` (title + year), so a film scanned later flips
-- from "not in library" to owned without re-importing.
CREATE TABLE imported_watchlist (
  id       INTEGER PRIMARY KEY,
  name     TEXT NOT NULL,
  year     INTEGER,
  uri      TEXT,
  added_at INTEGER NOT NULL DEFAULT (unixepoch())
);
CREATE UNIQUE INDEX idx_imported_watchlist_name_year
  ON imported_watchlist(name COLLATE NOCASE, COALESCE(year, 0));
