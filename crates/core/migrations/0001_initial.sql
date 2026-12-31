-- Applied by rusqlite_migration in the standalone server, and by
-- `wrangler d1 migrations apply` on Cloudflare. Never edit a released file; add the next one.

CREATE TABLE campaigns (
    id TEXT PRIMARY KEY,
    owner TEXT NOT NULL,
    title TEXT NOT NULL,
    summary TEXT NOT NULL,
    story TEXT,
    created TEXT NOT NULL,
    played TEXT NOT NULL
);

-- `scope` is the campaign's ID, or the name of a shared book.
CREATE TABLE pages (
    id INTEGER PRIMARY KEY,
    scope TEXT NOT NULL,
    slug TEXT NOT NULL,
    title TEXT NOT NULL,
    type TEXT NOT NULL,
    summary TEXT NOT NULL,
    body TEXT NOT NULL,
    stats TEXT NOT NULL DEFAULT '{}',
    source TEXT,
    origin TEXT NOT NULL,
    deleted INTEGER NOT NULL DEFAULT 0,
    updated TEXT NOT NULL,
    UNIQUE (scope, slug)
);
CREATE INDEX pages_type ON pages (scope, type);

-- SQLite folds case and diacritics. The stems columns add inflection, which it cannot do for Czech.
CREATE VIRTUAL TABLE pages_fts USING fts5 (
    title, summary, body, title_stems, stems,
    tokenize = "unicode61 remove_diacritics 2"
);

CREATE TABLE links (
    page INTEGER NOT NULL,
    target TEXT NOT NULL,
    PRIMARY KEY (page, target)
) WITHOUT ROWID;
CREATE INDEX links_target ON links (target);

-- Every change of any page. A campaign's history is the part with its scope.
CREATE TABLE wiki_log (
    id INTEGER PRIMARY KEY,
    scope TEXT NOT NULL,
    slug TEXT NOT NULL,
    seq INTEGER,
    action TEXT NOT NULL,
    change TEXT NOT NULL,
    at TEXT NOT NULL
);
CREATE INDEX wiki_log_page ON wiki_log (scope, slug);

-- Every tool call of a campaign, in one numbered sequence.
CREATE TABLE call_log (
    campaign TEXT NOT NULL,
    seq INTEGER NOT NULL,
    tool TEXT NOT NULL,
    args TEXT NOT NULL,
    why TEXT,
    result TEXT,
    failed INTEGER NOT NULL DEFAULT 0,
    at TEXT NOT NULL,
    PRIMARY KEY (campaign, seq)
) WITHOUT ROWID;
