-- IMDb id from TMDB (movie details / TV external_ids) and the IMDb
-- rating fetched once from OMDb and cached forever.
-- imdb_id = '' means TMDB has no IMDb id for this title (tried).
-- imdb_rating = 0 means OMDb had no rating (tried); UI shows only > 0.
ALTER TABLE titles ADD COLUMN imdb_id TEXT;
ALTER TABLE titles ADD COLUMN imdb_rating REAL;
