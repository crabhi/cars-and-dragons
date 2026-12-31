-- How things are now, kept apart from the page's lasting text and replaced each time.
ALTER TABLE pages ADD COLUMN now TEXT NOT NULL DEFAULT '';
-- What the optional check for contradictions said about a change. Empty if it was not checked.
ALTER TABLE wiki_log ADD COLUMN verdict TEXT;
