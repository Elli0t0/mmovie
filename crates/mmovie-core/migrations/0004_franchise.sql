ALTER TABLE titles ADD COLUMN franchise_id INTEGER;
ALTER TABLE titles ADD COLUMN franchise_name TEXT;
CREATE INDEX idx_titles_franchise ON titles(franchise_id);
