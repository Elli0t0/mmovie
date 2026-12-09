CREATE TABLE libraries (
  id         INTEGER PRIMARY KEY,
  location   TEXT NOT NULL UNIQUE,
  label      TEXT,
  added_at   INTEGER NOT NULL DEFAULT (unixepoch())
);

CREATE TABLE titles (
  id              INTEGER PRIMARY KEY,
  kind            TEXT NOT NULL CHECK (kind IN ('movie','series')),
  title           TEXT NOT NULL,
  original_title  TEXT,
  year            INTEGER,
  tmdb_id         INTEGER,
  overview        TEXT,
  tagline         TEXT,
  runtime_min     INTEGER,
  genres          TEXT,
  cast_json       TEXT,
  tmdb_rating     REAL,
  poster_path     TEXT,
  backdrop_path   TEXT,
  match_status    TEXT NOT NULL DEFAULT 'pending'
                  CHECK (match_status IN ('pending','matched','not_found','manual')),
  added_at        INTEGER NOT NULL DEFAULT (unixepoch()),
  UNIQUE (kind, tmdb_id)
);
CREATE INDEX idx_titles_kind_year ON titles(kind, year);

CREATE TABLE episodes (
  id          INTEGER PRIMARY KEY,
  series_id   INTEGER NOT NULL REFERENCES titles(id) ON DELETE CASCADE,
  season      INTEGER NOT NULL,
  episode     INTEGER NOT NULL,
  name        TEXT,
  overview    TEXT,
  still_path  TEXT,
  runtime_min INTEGER,
  air_date    TEXT,
  UNIQUE (series_id, season, episode)
);

CREATE TABLE files (
  id          INTEGER PRIMARY KEY,
  library_id  INTEGER NOT NULL REFERENCES libraries(id) ON DELETE CASCADE,
  location    TEXT NOT NULL UNIQUE,
  rel_path    TEXT NOT NULL,
  size        INTEGER NOT NULL,
  modified    INTEGER NOT NULL,
  title_id    INTEGER REFERENCES titles(id) ON DELETE CASCADE,
  episode_id  INTEGER REFERENCES episodes(id) ON DELETE CASCADE,
  missing     INTEGER NOT NULL DEFAULT 0,
  CHECK ((title_id IS NOT NULL) <> (episode_id IS NOT NULL))
);
CREATE INDEX idx_files_title   ON files(title_id);
CREATE INDEX idx_files_episode ON files(episode_id);

CREATE TABLE watch_state (
  file_id           INTEGER PRIMARY KEY REFERENCES files(id) ON DELETE CASCADE,
  progress_seconds  REAL    NOT NULL DEFAULT 0,
  duration_seconds  REAL    NOT NULL DEFAULT 0,
  is_watched        INTEGER NOT NULL DEFAULT 0,
  last_played_at    INTEGER
);

CREATE TABLE user_data (
  title_id   INTEGER PRIMARY KEY REFERENCES titles(id) ON DELETE CASCADE,
  rating     REAL CHECK (rating BETWEEN 0 AND 10),
  notes      TEXT,
  favorite   INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE collections (
  id         INTEGER PRIMARY KEY,
  name       TEXT NOT NULL UNIQUE,
  created_at INTEGER NOT NULL DEFAULT (unixepoch())
);
CREATE TABLE collection_items (
  collection_id INTEGER NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
  title_id      INTEGER NOT NULL REFERENCES titles(id) ON DELETE CASCADE,
  position      INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (collection_id, title_id)
);

CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
