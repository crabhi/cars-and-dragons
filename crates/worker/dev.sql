-- For local runs only: lets the made-up login in wrangler.toml in, as an admin.
INSERT OR IGNORE INTO users (email, role, added) VALUES ('dev@localhost', 'admin', '2027-01-01T00:00:00Z');
