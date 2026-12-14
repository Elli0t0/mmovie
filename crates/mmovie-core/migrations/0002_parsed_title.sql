ALTER TABLE titles ADD COLUMN parsed_title TEXT;
CREATE INDEX idx_titles_parsed ON titles(kind, parsed_title COLLATE NOCASE);

-- Every available file of a title (movies directly, series via episodes).
CREATE VIEW title_files AS
  SELECT f.title_id AS title_id, f.id AS file_id
    FROM files f WHERE f.missing = 0 AND f.title_id IS NOT NULL
  UNION ALL
  SELECT e.series_id, f.id
    FROM files f JOIN episodes e ON e.id = f.episode_id WHERE f.missing = 0;
