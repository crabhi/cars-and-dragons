//! Pages, their search index, and the two logs.

use crate::text::{closest, fold, fts_query, links, slug, stems};
use crate::{Ctx, Db, Error, Result, Row, Stmt, stmt};
use serde_json::{Value, json};

/// The database schema, one file for each released change. Each host applies
/// them with its own migration tool.
pub const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/0001_initial.sql"),
    include_str!("../migrations/0002_reason.sql"),
    include_str!("../migrations/0003_now_and_checks.sql"),
];

pub const GUIDE: &str = "guide";
pub const STORIES: &str = "stories";
pub const CAMPAIGN: &str = "campaign";
/// The type of pages that sum up a session once it is over.
pub const SESSION: &str = "session";
/// The type of pages that record one thing that happened.
pub const EVENT: &str = "event";

#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    pub scope: String,
    pub slug: String,
    pub title: String,
    pub kind: String,
    pub summary: String,
    pub body: String,
    /// How things are now. It is replaced each time, while events keep what happened.
    pub now: String,
    pub stats: Value,
    pub source: Option<String>,
}

impl Page {
    pub fn from_row(row: &Row) -> Page {
        let text = |k: &str| row.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        Page {
            scope: text("scope"),
            slug: text("slug"),
            title: text("title"),
            kind: text("type"),
            summary: text("summary"),
            body: text("body"),
            now: text("now"),
            stats: serde_json::from_str(&text("stats")).unwrap_or(json!({})),
            source: row.get("source").and_then(Value::as_str).map(str::to_string),
        }
    }

    /// How the agent refers to this page.
    pub fn reference(&self) -> String {
        reference(&self.scope, &self.slug)
    }

    fn snapshot(&self) -> Value {
        json!({"title": self.title, "type": self.kind, "summary": self.summary, "text": self.body,
            "now": self.now, "stats": self.stats, "source": self.source})
    }
}

pub fn reference(scope: &str, slug: &str) -> String {
    if is_shared(scope) {
        format!("{scope}:{slug}")
    } else {
        slug.to_string()
    }
}

pub fn is_shared(scope: &str) -> bool {
    scope == GUIDE || scope == STORIES
}

/// Split `guide:orc`, `campaign:orc` or `orc` into a scope and a slug.
pub fn resolve(campaign: &str, page: &str) -> Result<(String, String)> {
    let clean = page.trim().trim_start_matches("[[").trim_end_matches("]]");
    let (scope, name) = match clean.split_once(':') {
        Some((GUIDE, n)) => (GUIDE, n),
        Some((STORIES, n)) => (STORIES, n),
        Some((CAMPAIGN, n)) => (campaign, n),
        Some((book, _)) => {
            return Err(format!("unknown book \"{book}\"; the books are guide, stories and campaign").into());
        }
        None => (campaign, clean),
    };
    if scope.is_empty() {
        return Err("name the campaign, or start the page with \"guide:\" or \"stories:\"".into());
    }
    Ok((scope.to_string(), slug(name)))
}

pub async fn load<D: Db>(db: &D, scope: &str, slug: &str) -> Result<Option<Page>> {
    let rows = db
        .query(stmt(
            "SELECT * FROM pages WHERE scope = ? AND slug = ? AND deleted = 0",
            vec![scope.into(), slug.into()],
        ))
        .await?;
    Ok(rows.first().map(Page::from_row))
}

/// The last part of a page's ID, such as `torra` for `glass-barrow/torra`. It is enough to name the page.
pub fn short(slug: &str) -> &str {
    slug.rsplit('/').next().unwrap_or(slug)
}

/// Load a page the agent named, or explain which pages it may have meant.
pub async fn find<D: Db>(db: &D, campaign: &str, page: &str) -> Result<Page> {
    let (scope, name) = resolve(campaign, page)?;
    if let Some(found) = load(db, &scope, &name).await? {
        return Ok(found);
    }
    let rows = db
        .query(stmt(
            "SELECT slug FROM pages WHERE scope = ? AND deleted = 0",
            vec![scope.clone().into()],
        ))
        .await?;
    let known: Vec<String> = rows
        .iter()
        .filter_map(|r| r.get("slug").and_then(Value::as_str))
        .map(str::to_string)
        .collect();
    let mut ends = known.iter().filter(|k| short(k) == name);
    if let (Some(one), None) = (ends.next(), ends.next())
        && let Some(found) = load(db, &scope, one).await?
    {
        return Ok(found);
    }
    let near: Vec<String> = closest(&name, &known, 5)
        .into_iter()
        .map(|s| reference(&scope, s))
        .collect();
    let mut text = format!("there is no page \"{}\"", reference(&scope, &name));
    if !near.is_empty() {
        text += &format!("; did you mean {}?", near.join(", "));
    } else {
        text += "; use search to find it";
    }
    if !is_shared(&scope) && load(db, GUIDE, &name).await?.is_some() {
        text += &format!(" The guide has \"guide:{name}\".");
    }
    Err(Error(text))
}

/// Statements that store a page, refresh its index and log the change.
pub fn save(page: &Page, before: Option<&Page>, seq: Option<i64>, action: &str, origin: &str, now: &str) -> Vec<Stmt> {
    let mut out = write(page, origin, now);
    out.push(log(&page.scope, &page.slug, seq, action, &change(page, before), now));
    out
}

fn write(page: &Page, origin: &str, now: &str) -> Vec<Stmt> {
    let key = || vec![Value::from(page.scope.as_str()), page.slug.as_str().into()];
    const ID: &str = "(SELECT id FROM pages WHERE scope = ? AND slug = ?)";
    let mut out = vec![
        stmt(
            "INSERT INTO pages (scope, slug, title, type, summary, body, now, stats, source, origin, updated)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT (scope, slug) DO UPDATE SET title = excluded.title, type = excluded.type,
                summary = excluded.summary, body = excluded.body, now = excluded.now, stats = excluded.stats,
                source = excluded.source, origin = excluded.origin, updated = excluded.updated, deleted = 0",
            vec![
                page.scope.as_str().into(),
                page.slug.as_str().into(),
                page.title.as_str().into(),
                page.kind.as_str().into(),
                page.summary.as_str().into(),
                page.body.as_str().into(),
                page.now.as_str().into(),
                page.stats.to_string().into(),
                page.source.clone().into(),
                origin.into(),
                now.into(),
            ],
        ),
        stmt(&format!("DELETE FROM pages_fts WHERE rowid = {ID}"), key()),
        stmt(&format!("DELETE FROM links WHERE page = {ID}"), key()),
    ];
    let text = format!("{}\n\n{}", page.now, page.body);
    let indexed = format!("{} {} {text}", page.title, page.summary);
    let mut params = key();
    params.extend([
        page.title.as_str().into(),
        page.summary.as_str().into(),
        text.as_str().into(),
        stems(&page.title).into(),
        stems(&indexed).into(),
    ]);
    out.push(stmt(
        &format!(
            "INSERT INTO pages_fts (rowid, title, summary, body, title_stems, stems) VALUES ({ID}, ?, ?, ?, ?, ?)"
        ),
        params,
    ));
    // A copy counts as a link to its original.
    for target in links(&text).into_iter().chain(page.source.clone()) {
        if let Ok((scope, name)) = resolve(&page.scope, &target) {
            let mut params = key();
            params.push(format!("{scope}:{name}").into());
            out.push(stmt(
                &format!("INSERT OR IGNORE INTO links (page, target) VALUES ({ID}, ?)"),
                params,
            ));
        }
    }
    out
}

/// What changed, small enough to read and complete enough to rebuild the page.
fn change(page: &Page, before: Option<&Page>) -> Value {
    let after = page.snapshot();
    let Some(before) = before.map(Page::snapshot) else {
        return json!({"created": after});
    };
    let mut out = serde_json::Map::new();
    for (key, value) in after.as_object().into_iter().flatten() {
        if before[key] != *value {
            out.insert(key.clone(), json!({"from": before[key], "to": value}));
        }
    }
    out.into()
}

pub fn log(scope: &str, slug: &str, seq: Option<i64>, action: &str, change: &Value, now: &str) -> Stmt {
    stmt(
        "INSERT INTO wiki_log (scope, slug, seq, action, change, at) VALUES (?, ?, ?, ?, ?, ?)",
        vec![
            scope.into(),
            slug.into(),
            seq.into(),
            action.into(),
            change.to_string().into(),
            now.into(),
        ],
    )
}

pub fn delete(page: &Page, seq: Option<i64>, now: &str) -> Vec<Stmt> {
    let key = vec![Value::from(page.scope.as_str()), page.slug.as_str().into()];
    const ID: &str = "(SELECT id FROM pages WHERE scope = ? AND slug = ?)";
    vec![
        stmt(&format!("DELETE FROM pages_fts WHERE rowid = {ID}"), key.clone()),
        stmt(&format!("DELETE FROM links WHERE page = {ID}"), key.clone()),
        stmt("UPDATE pages SET deleted = 1 WHERE scope = ? AND slug = ?", key),
        log(
            &page.scope,
            &page.slug,
            seq,
            "delete",
            &json!({"deleted": page.snapshot()}),
            now,
        ),
    ]
}

/// The first load of the shared books as SQL text, for a database that is filled by migrations.
pub fn first_load(pages: &[Page]) -> String {
    let literal = |v: &Value| match v {
        Value::Null => "NULL".into(),
        Value::String(s) => format!("'{}'", s.replace('\'', "''")),
        other => other.to_string(),
    };
    let mut pages: Vec<&Page> = pages.iter().collect();
    pages.sort_by_key(|p| p.reference());
    let mut out = String::from(
        "-- Generated from the content folder by `dm-server --sql`. Do not edit.\n\
         -- Later changes of content do not come this way, since pages may have been edited since.\n",
    );
    for s in pages.iter().flat_map(|p| write(p, "content", "2026-01-01T00:00:00Z")) {
        // None of our statements has a question mark of its own.
        let mut parts = s.sql.split('?');
        out += parts.next().unwrap_or("");
        for (value, rest) in s.params.iter().zip(parts) {
            out += &literal(value);
            out += rest;
        }
        out += ";\n";
    }
    out
}

/// Load the guide or stories from content files. Pages an admin has edited in
/// the debug UI are left alone.
pub async fn import<D: Db>(ctx: &Ctx<'_, D>, pages: &[Page]) -> Result<usize> {
    let mut stored = std::collections::HashMap::new();
    for scope in [GUIDE, STORIES] {
        for row in ctx
            .db
            .query(stmt("SELECT * FROM pages WHERE scope = ?", vec![scope.into()]))
            .await?
        {
            let origin = row.get("origin").and_then(Value::as_str).unwrap_or("").to_string();
            let gone = row.get("deleted").and_then(Value::as_i64) == Some(1);
            let page = Page::from_row(&row);
            stored.insert((page.scope.clone(), page.slug.clone()), (page, origin, gone));
        }
    }
    let mut count = 0;
    let mut batch = vec![];
    for page in pages {
        let old = stored.remove(&(page.scope.clone(), page.slug.clone()));
        let before = match &old {
            Some((_, origin, _)) if origin == "admin" => continue,
            Some((same, _, false)) if same == page => continue,
            Some((other, _, _)) => Some(other),
            None => None,
        };
        batch.extend(write(page, "content", &ctx.now));
        // The initial content is in the repository, so only later changes are logged.
        if before.is_some() {
            batch.push(log(
                &page.scope,
                &page.slug,
                None,
                "import",
                &change(page, before),
                &ctx.now,
            ));
        }
        count += 1;
        if batch.len() > 400 {
            ctx.db.batch(std::mem::take(&mut batch)).await?;
        }
    }
    for (_, (page, origin, gone)) in stored {
        if origin == "content" && !gone {
            batch.extend(delete(&page, None, &ctx.now));
            count += 1;
        }
    }
    if !batch.is_empty() {
        ctx.db.batch(batch).await?;
    }
    Ok(count)
}

pub struct Search<'a> {
    pub scope: &'a str,
    pub query: &'a str,
    pub kind: Option<&'a str>,
    pub filters: &'a [(String, &'static str, Value)],
    pub limit: i64,
}

pub async fn search<D: Db>(db: &D, s: &Search<'_>) -> Result<(Vec<Page>, i64)> {
    let mut wher = String::from("p.scope = ? AND p.deleted = 0");
    let mut params: Vec<Value> = vec![s.scope.into()];
    if let Some(kind) = s.kind {
        wher += " AND p.type = ?";
        params.push(kind.into());
    }
    for (field, op, value) in s.filters {
        let clean = field.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.');
        if !clean || field.is_empty() {
            return Err(format!("\"{field}\" is not a stat name").into());
        }
        wher += &format!(" AND json_extract(p.stats, '$.{field}') {op} ?");
        params.push(value.clone());
    }
    let (from, order) = if let Some(fts) = fts_query(s.query) {
        params.insert(0, fts.into());
        wher = format!("pages_fts MATCH ? AND {wher}");
        // An exact title beats everything; then titles and summaries beat text.
        (
            "pages_fts JOIN pages p ON p.id = pages_fts.rowid",
            "(p.slug = ? OR pages_fts.title_stems = ?) DESC, bm25(pages_fts, 12.0, 5.0, 1.0, 12.0, 3.0)",
        )
    } else {
        if s.kind.is_none() {
            // Events would bury everything else in a plain list.
            wher += &format!(" AND p.type <> '{EVENT}'");
        }
        ("pages p", "p.title")
    };
    let total = db
        .query(stmt(
            &format!("SELECT count(*) AS n FROM {from} WHERE {wher}"),
            params.clone(),
        ))
        .await?;
    let total = total
        .first()
        .and_then(|r| r.get("n"))
        .and_then(Value::as_i64)
        .unwrap_or(0);
    if order.contains('?') {
        params.push(slug(s.query).into());
        params.push(stems(s.query).into());
    }
    params.push(s.limit.into());
    let rows = db
        .query(stmt(
            &format!("SELECT p.* FROM {from} WHERE {wher} ORDER BY {order} LIMIT ?"),
            params,
        ))
        .await?;
    Ok((rows.iter().map(Page::from_row).collect(), total))
}

/// Pages in the same campaign (or shared book) that link to this one.
pub async fn backlinks<D: Db>(db: &D, viewer: &str, page: &Page) -> Result<Vec<String>> {
    let rows = db
        .query(stmt(
            "SELECT p.scope, p.slug FROM links l JOIN pages p ON p.id = l.page
             WHERE l.target = ? AND p.deleted = 0 AND p.scope IN (?, ?) AND p.type <> 'event' ORDER BY p.slug LIMIT 20",
            vec![
                format!("{}:{}", page.scope, page.slug).into(),
                viewer.into(),
                page.scope.as_str().into(),
            ],
        ))
        .await?;
    Ok(rows.iter().map(Page::from_row).map(|p| p.reference()).collect())
}

/// The latest events a page shows, oldest first, and how many there are in all.
pub async fn events<D: Db>(db: &D, page: &Page, limit: i64) -> Result<(Vec<Page>, i64)> {
    let (which, value): (&str, Value) = if page.slug == CAMPAIGN {
        ("? <> ''", page.slug.as_str().into())
    } else if let (SESSION, Some(n)) = (page.kind.as_str(), page.stats["session"].as_i64()) {
        ("json_extract(p.stats, '$.session') = ?", n.into())
    } else {
        (
            "p.id IN (SELECT page FROM links WHERE target = ?)",
            format!("{}:{}", page.scope, page.slug).into(),
        )
    };
    let from = format!("FROM pages p WHERE p.scope = ? AND p.type = '{EVENT}' AND p.deleted = 0 AND {which}");
    let params = vec![Value::from(page.scope.as_str()), value];
    let total = db
        .query(stmt(&format!("SELECT count(*) AS n {from}"), params.clone()))
        .await?;
    let total = total.first().and_then(|r| r["n"].as_i64()).unwrap_or(0);
    let mut params = params;
    params.push(limit.into());
    let rows = db
        .query(stmt(&format!("SELECT p.* {from} ORDER BY p.id DESC LIMIT ?"), params))
        .await?;
    Ok((rows.iter().rev().map(Page::from_row).collect(), total))
}

/// The number of the session being played: one more than the sessions already written up.
pub async fn session<D: Db>(db: &D, campaign: &str) -> Result<i64> {
    let rows = db
        .query(stmt(
            &format!("SELECT count(*) AS n FROM pages WHERE scope = ? AND type = '{SESSION}' AND deleted = 0"),
            vec![campaign.into()],
        ))
        .await?;
    Ok(rows.first().and_then(|r| r["n"].as_i64()).unwrap_or(0) + 1)
}

/// A campaign the caller owns, or an error naming the closest IDs.
pub async fn campaign<D: Db>(ctx: &Ctx<'_, D>, id: &str) -> Result<Row> {
    let clean = fold(id.trim()).replace([' ', '_'], "-");
    let owner = Value::from(ctx.owner.as_str());
    let rows = ctx
        .db
        .query(stmt(
            "SELECT * FROM campaigns WHERE id = ? AND owner = ?",
            vec![clean.clone().into(), owner.clone()],
        ))
        .await?;
    if let Some(row) = rows.into_iter().next() {
        return Ok(row);
    }
    let all = ctx
        .db
        .query(stmt("SELECT id FROM campaigns WHERE owner = ?", vec![owner]))
        .await?;
    let ids: Vec<String> = all
        .iter()
        .filter_map(|r| r.get("id").and_then(Value::as_str))
        .map(str::to_string)
        .collect();
    let near = closest(&clean, &ids, 3);
    Err(Error(if near.is_empty() {
        format!("there is no campaign \"{id}\"; call open_game to see their IDs")
    } else {
        format!("there is no campaign \"{id}\"; did you mean {}?", near.join(", "))
    }))
}
