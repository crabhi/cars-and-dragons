-- Who may use the server. The host finds out who someone is, and this table says what they may do.
-- Addresses are in lower case.
CREATE TABLE users (
    email TEXT PRIMARY KEY,
    role TEXT NOT NULL CHECK (role IN ('admin', 'player')),
    added TEXT NOT NULL
);
INSERT INTO users (email, role, added) VALUES ('sedlak@flih.cz', 'admin', '2027-01-01T00:00:00Z');

-- Who made a change or a call. Empty for older ones and for what the server does by itself.
-- The history of the users themselves is in wiki_log too, with the scope 'users'.
ALTER TABLE wiki_log ADD COLUMN user TEXT;
ALTER TABLE call_log ADD COLUMN user TEXT;
