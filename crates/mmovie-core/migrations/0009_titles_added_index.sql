-- Phase 1.2: home_feed / recently-added ordering.
-- NOTE: spec 3.2 puts `hidden` in this same migration; per parent
-- instruction the hidden column lands in a later migration (Phase 3).
CREATE INDEX IF NOT EXISTS idx_titles_added ON titles(added_at DESC);
