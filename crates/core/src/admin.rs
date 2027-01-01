//! Debug pages for the developer: books, campaigns, maps and the combined log.
//! They work without scripts, which the standalone server's security policy does not allow.

mod log;
mod render;
mod users;
mod view;

use crate::store::{self, EVENT, Page, SESSION, STORIES};
use crate::users::Role;
use crate::{Ctx, Db, Error, Result, Row, jev, place, stmt, svg, text, tools};
use render::{prose, sheet, yaml};
use serde_json::json;
use std::collections::{BTreeMap, HashMap};
use std::hash::{DefaultHasher, Hash, Hasher};
pub use view::{Names, esc};
use view::{View, get, group, href, in_url, when};

/// What a browser may do with these pages. Both hosts send it with each of them.
pub const POLICY: &str = "default-src 'none'; style-src 'unsafe-inline'; form-action 'self'; frame-ancestors 'none'";

pub struct Response {
    pub status: u16,
    pub kind: &'static str,
    /// Where the browser should go instead, after saving.
    pub location: Option<String>,
    pub body: String,
}

/// Tells someone who logged in that they may not go on. They can log out and come back as someone else.
pub fn refused(why: &str, email: &str, logout: Option<&str>) -> Response {
    let body = format!("<h1>No access</h1><p>{}</p>", esc(why));
    view::html("No access", "", email, logout, 403, &body)
}

pub async fn handle<D: Db>(
    ctx: &Ctx<'_, D>,
    path: &str,
    query: &HashMap<String, String>,
    form: Option<&HashMap<String, String>>,
) -> Response {
    if ctx.user.role != Role::Admin {
        return refused("Only admins can see these pages.", &ctx.user.email, ctx.logout);
    }
    let parts: Vec<&str> = path.trim_matches('/').splitn(3, '/').collect();
    let result = match (&parts[..], form) {
        ([""], None) => home(ctx).await,
        (["users"], None) => users::page(ctx, None).await,
        (["users"], Some(form)) => users::change(ctx, form).await,
        (["checks"], None) => users::checks(ctx, query).await,
        (["book", scope], None) => book(ctx, scope, query).await,
        (["log", id], None) => log::timeline(ctx, id, query).await,
        (["log", id, seq], None) => log::call(ctx, id, seq).await,
        (["export", id], None) => export(ctx, id).await,
        (["page", scope, slug], None) => page(ctx, scope, slug, query.get("saved").map(String::as_str)).await,
        (["edit", scope, slug], None) => edit(ctx, scope, slug).await,
        (["edit", scope, slug], Some(form)) => save(ctx, scope, slug, form).await,
        _ => {
            let view = View {
                title: "Not found",
                ..View::default()
            };
            return view.show(
                ctx,
                404,
                "<p>There is no such address. <a href=/>Go to the campaigns</a></p>",
            );
        }
    };
    result.unwrap_or_else(|e| {
        let view = View {
            title: "That did not work",
            ..View::default()
        };
        view.show(ctx, 400, &format!("<p>{}</p>", esc(&e.0)))
    })
}

/// Where the browser goes after saving.
fn go(to: String) -> Response {
    Response {
        status: 303,
        kind: "text/html; charset=utf-8",
        location: Some(to),
        body: String::new(),
    }
}

/// A campaign of anyone, since only admins get here.
async fn campaign<D: Db>(ctx: &Ctx<'_, D>, id: &str) -> Result<Row> {
    let found = ctx
        .db
        .query(stmt("SELECT * FROM campaigns WHERE id = ?", vec![id.into()]))
        .await?;
    Ok(found.into_iter().next().ok_or("There is no such campaign.")?)
}

/// The name of a shared book, or the title of a campaign.
async fn book_title<D: Db>(ctx: &Ctx<'_, D>, scope: &str) -> Result<String> {
    match view::book_name(scope) {
        Some(name) => Ok(name.into()),
        None => Ok(get(&campaign(ctx, scope).await?, "title").into()),
    }
}

async fn home<D: Db>(ctx: &Ctx<'_, D>) -> Result<Response> {
    let rows = ctx
        .db
        .query(stmt("SELECT * FROM campaigns ORDER BY played DESC", vec![]))
        .await?;
    let mut out = String::new();
    if rows.is_empty() {
        out += "<p>No campaign yet. Connect an agent to this server and ask it to run a game.</p>";
    } else {
        out += "<table class=list>";
    }
    for r in &rows {
        let id = esc(get(r, "id"));
        out += &format!(
            "<tr><td><a href=/book/{id}><b>{}</b></a><br><small>{id}<br>{}</small><td>{}<td class=num><small>{}</small><br><a href=/log/{id}>Log</a>",
            esc(get(r, "title")),
            esc(get(r, "owner")),
            esc(get(r, "summary")),
            esc(&when(get(r, "played")))
        );
    }
    let view = View {
        title: "Campaigns",
        ..View::default()
    };
    Ok(view.show(ctx, 200, &(out + "</table>")))
}

/// The order in which a book lists its types of pages. Others follow by name.
const ORDER: [&str; 18] = [
    "craft",
    "campaign",
    "fight",
    SESSION,
    "character",
    "npc",
    "thread",
    "place",
    "map",
    "monster",
    "item",
    "scene",
    "story",
    "rule",
    "spell",
    "class",
    "magic-item",
    EVENT,
];
/// How many pages of each group a book shows before you ask for the rest.
const FEW: usize = 12;

fn listed(r: &Row, scope: &str) -> String {
    let number = |k: &str| r[k].as_i64();
    let mut numbers = vec![];
    if let (Some(hp), Some(max)) = (number("hp"), number("max_hp"))
        && !store::is_shared(scope)
    {
        let low = if hp * 2 <= max { " class=bad" } else { "" };
        numbers.push(format!("<span{low}>HP {hp} / {max}</span>"));
    }
    let now = get(r, "now");
    let (first, second) = if now.is_empty() {
        (esc(get(r, "summary")), String::new())
    } else {
        (esc(now), format!("<br><small>{}</small>", esc(get(r, "summary"))))
    };
    format!(
        "<tr><td><a href=\"{}\">{}</a><td>{first}{second}<td class=num><small>{}</small>",
        href(scope, get(r, "slug")),
        esc(get(r, "title")),
        numbers.join(" ")
    )
}

async fn book<D: Db>(ctx: &Ctx<'_, D>, scope: &str, query: &HashMap<String, String>) -> Result<Response> {
    let title = book_title(ctx, scope).await?;
    let q = query.get("q").map_or("", |q| q.trim());
    let kind = query.get("type").map_or("", String::as_str);
    let rows = ctx
        .db
        .query(stmt(
            "SELECT slug, title, type, summary, now, json_extract(stats, '$.hp') AS hp,
                json_extract(stats, '$.max_hp') AS max_hp, json_extract(stats, '$.session') AS session
             FROM pages WHERE scope = ? AND deleted = 0 ORDER BY title, slug",
            vec![scope.into()],
        ))
        .await?;
    let mut groups: BTreeMap<(usize, &str), Vec<&Row>> = BTreeMap::new();
    for r in &rows {
        let kind = get(r, "type");
        let place = ORDER.iter().position(|k| *k == kind).unwrap_or(ORDER.len());
        groups.entry((place, kind)).or_default().push(r);
    }
    for ((_, kind), pages) in &mut groups {
        if matches!(*kind, SESSION | EVENT) {
            pages.sort_by_key(|r| {
                let number = get(r, "slug").rsplit('-').next().and_then(|n| n.parse::<i64>().ok());
                (r["session"].as_i64(), number)
            });
        }
    }
    let at = |kind: &str| {
        let mut parts = vec![];
        if !q.is_empty() {
            parts.push(format!("q={}", in_url(q)));
        }
        if !kind.is_empty() {
            parts.push(format!("type={}", in_url(kind)));
        }
        format!("/book/{}?{}", esc(scope), parts.join("&amp;"))
    };
    let mut out = String::from("<nav class=chips aria-label=\"Types of pages\">");
    let here = |yes: bool| if yes { " aria-current=true" } else { "" };
    out += &format!(
        "<a href=\"{}\"{}>All <small>{}</small></a>",
        at(""),
        here(kind.is_empty()),
        rows.len()
    );
    for ((_, k), pages) in &groups {
        out += &format!(
            "<a href=\"{}\"{}>{} <small>{}</small></a>",
            at(k),
            here(*k == kind),
            esc(&group(k)),
            pages.len()
        );
    }
    out += "</nav>";
    if !q.is_empty() {
        let wanted = store::Search {
            scope,
            query: q,
            kind: Some(kind).filter(|k| !k.is_empty()),
            filters: &[],
            limit: 100,
        };
        let (pages, total) = store::search(ctx.db, &wanted).await?;
        let by_slug: HashMap<&str, &Row> = rows.iter().map(|r| (get(r, "slug"), r)).collect();
        out += &format!(
            "<p>{} for “{}”, best first. <a href=\"/book/{}\">Clear the search</a></p><table class=list>",
            match total as usize {
                0 => "Nothing found".into(),
                1 => "1 page".into(),
                n if n > pages.len() => format!("The best {} of {n} pages", pages.len()),
                n => format!("{n} pages"),
            },
            esc(q),
            esc(scope)
        );
        for p in &pages {
            if let Some(r) = by_slug.get(p.slug.as_str()) {
                out += &listed(r, scope);
            }
        }
        out += "</table>";
    } else if scope == STORIES && kind.is_empty() {
        // Each story with its parts, which is how they are written.
        let mut stories: BTreeMap<&str, Vec<&Row>> = BTreeMap::new();
        for r in &rows {
            let slug = get(r, "slug");
            stories
                .entry(slug.split('/').next().unwrap_or(slug))
                .or_default()
                .push(r);
        }
        for (slug, mut pages) in stories {
            pages.sort_by_key(|r| (get(r, "slug") != slug, get(r, "type"), get(r, "title")));
            let name = pages.first().map_or(slug, |r| get(r, "title"));
            out += &format!("<h2>{}</h2><table class=list>", esc(name));
            out.extend(pages.iter().map(|r| listed(r, scope)));
            out += "</table>";
        }
    } else {
        for ((_, k), pages) in groups.iter().filter(|((_, k), _)| kind.is_empty() || *k == kind) {
            let all = !kind.is_empty() || pages.len() <= FEW + 3;
            out += &format!(
                "<h2>{} <small>{}</small></h2><table class=list>",
                esc(&group(k)),
                pages.len()
            );
            out.extend(
                pages
                    .iter()
                    .take(if all { usize::MAX } else { FEW })
                    .map(|r| listed(r, scope)),
            );
            out += "</table>";
            if !all {
                out += &format!("<p><a href=\"{}\">Show all {}</a></p>", at(k), pages.len());
            }
        }
    }
    let view = View {
        title: &title,
        scope,
        book: &title,
        tab: "notes",
        query: q,
        ..View::default()
    };
    Ok(view.show(ctx, 200, &out))
}

/// What a page links to in its own words, and what its stats name.
fn named(p: &Page) -> Vec<String> {
    let mut out = text::links(&format!("{}\n{}", p.now, p.body));
    out.extend(p.source.clone());
    out.extend(p.stats["position"]["map"].as_str().map(str::to_string));
    for o in p.stats["order"].as_array().into_iter().flatten() {
        out.extend(
            o["who"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|w| w.as_str().map(str::to_string)),
        );
    }
    out
}

/// The part of a page that its author wrote, also used as the preview in the editor.
async fn written<D: Db>(ctx: &Ctx<'_, D>, p: &Page) -> Result<String> {
    let mut wanted = named(p);
    let world = p.stats["map"]["kind"] == "world";
    let mut grid = None;
    if !p.stats["map"].is_null() && !world {
        let found = place::grid(ctx, p).await?;
        wanted.extend(found.objects.iter().map(|o| o.page.clone()));
        grid = Some(found);
    }
    let names = Names::load(ctx, &p.scope, wanted).await?;
    let mut out = format!("<p class=meta><span class=badge>{}</span>", esc(&p.kind));
    if grid.is_some() {
        out += if place::is_story_map(p) {
            "<span>Story map: how the place was written, without anyone on it</span>"
        } else {
            "<span>Live map: what the players have seen</span>"
        };
    }
    if let Some((map, o)) = place::position(p) {
        out += &format!(
            "<span>At {} on {}</span>",
            crate::map::name(o.at),
            names.link(map, None)
        );
    }
    if let Some(source) = &p.source {
        out += &format!("<span>Copied from {}</span>", names.link(source, None));
    }
    out += &format!("</p><p class=lead>{}</p>", esc(&p.summary));
    if !p.now.is_empty() {
        out += &format!("<div class=now><b>Now</b>{}</div>", prose(&p.now, &names));
    }
    if world {
        out += &svg::world(&p.stats["map"]);
    }
    if let Some(grid) = &grid {
        out += &svg::location(grid, &names);
    }
    if !p.stats["map"].is_null()
        && let Ok(map) = tools::draw(ctx, p).await
    {
        out += &format!(
            "<details><summary>As the agent sees it</summary><pre class=map>{}</pre></details>",
            esc(&map)
        );
    }
    let stats = sheet(&p.stats, &names);
    let body = if p.body.is_empty() {
        String::new()
    } else {
        prose(&p.body, &names)
    };
    out += &match (stats.is_empty(), body.is_empty()) {
        (true, _) => body,
        (false, true) => stats,
        (false, false) => format!("<div class=columns>{body}<aside>{stats}</aside></div>"),
    };
    Ok(out)
}

async fn page<D: Db>(ctx: &Ctx<'_, D>, scope: &str, slug: &str, saved: Option<&str>) -> Result<Response> {
    let title = book_title(ctx, scope).await?;
    let mut view = View {
        title: "No such page",
        scope,
        book: &title,
        ..View::default()
    };
    let Some(p) = store::load(ctx.db, scope, slug).await? else {
        let rows = history(ctx, scope, Some(slug)).await?;
        let mut out = format!("<p>There is no page <code>{}</code> in this book.</p>", esc(slug));
        if !rows.is_empty() {
            out += "<p>It was deleted. This is what happened to it:</p>";
            out.extend(rows.iter().map(|r| log::entry(r, scope, false)));
        }
        return Ok(view.show(ctx, 404, &out));
    };
    let mut out = format!(
        "<div class=top><h1>{}</h1><a class=button href=\"/edit/{}/{}\">Edit</a></div>",
        esc(&p.title),
        esc(scope),
        esc(slug)
    );
    match saved {
        Some("doubtful") => {
            out += "<p class=notice role=status><b>Saved.</b> The summary may contradict what the page now says. See the latest change under History.</p>"
        }
        Some(_) => out += "<p class=notice role=status>Saved.</p>",
        None => {}
    }
    out += &written(ctx, &p).await?;
    let (events, total) = store::events(ctx.db, &p, 200).await?;
    if total > 0 {
        out += &format!("<h2>What happened <small>{total}</small></h2>");
        let mut session = None;
        for e in &events {
            let n = e.stats["session"].as_i64();
            if n != session {
                if session.is_some() {
                    out += "</ul>";
                }
                out += &format!("<h3>Session {}</h3><ul class=prose>", n.unwrap_or(0));
                session = n;
            }
            out += &format!(
                "<li>{} <small><a href=\"{}\">event</a></small>",
                esc(&e.summary),
                href(scope, &e.slug)
            );
        }
        out += "</ul>";
    }
    let back = store::backlinks(ctx.db, scope, &p).await?;
    if !back.is_empty() {
        let names = Names::load(ctx, scope, back.clone()).await?;
        out += &format!("<h2>Linked from</h2><p>{}</p>", names.links(&back));
    }
    let rows = history(ctx, scope, Some(slug)).await?;
    if !rows.is_empty() {
        out += &format!("<h2>History <small>{}</small></h2>", rows.len());
        out.extend(rows.iter().map(|r| log::entry(r, scope, false)));
    }
    view.title = &p.title;
    view.bare = true;
    Ok(view.show(ctx, 200, &out))
}

/// Every change of one page, or of all of them, latest first.
async fn history<D: Db>(ctx: &Ctx<'_, D>, scope: &str, slug: Option<&str>) -> Result<Vec<Row>> {
    ctx.db
        .query(stmt(
            "SELECT * FROM wiki_log WHERE scope = ?1 AND (?2 IS NULL OR slug = ?2) ORDER BY id DESC",
            vec![scope.into(), slug.into()],
        ))
        .await
}

/// Tells whether a page is still the one that the editor was opened with.
fn version(p: &Page) -> String {
    let mut h = DefaultHasher::new();
    let text = [&p.title, &p.kind, &p.summary, &p.now, &p.body, &p.stats.to_string()];
    text.hash(&mut h);
    format!("{:016x}", h.finish())
}

struct Draft<'a> {
    fields: HashMap<&'a str, String>,
    /// What the page would look like, or what is wrong.
    shown: Result<Page>,
    problem: Option<String>,
}

const FIELDS: [&str; 6] = ["title", "type", "summary", "now", "text", "stats"];

async fn edit<D: Db>(ctx: &Ctx<'_, D>, scope: &str, slug: &str) -> Result<Response> {
    let book = book_title(ctx, scope).await?;
    let p = store::load(ctx.db, scope, slug).await?.ok_or("no such page")?;
    let mut fields: HashMap<&str, String> = [
        ("title", &p.title),
        ("type", &p.kind),
        ("summary", &p.summary),
        ("now", &p.now),
        ("text", &p.body),
    ]
    .map(|(k, v)| (k, v.clone()))
    .into();
    fields.insert("stats", yaml(&p.stats));
    fields.insert("version", version(&p));
    let draft = Draft {
        fields,
        shown: Ok(p),
        problem: None,
    };
    editor(ctx, scope, &book, slug, draft).await
}

async fn editor<D: Db>(ctx: &Ctx<'_, D>, scope: &str, book: &str, slug: &str, draft: Draft<'_>) -> Result<Response> {
    let field = |k: &str| esc(draft.fields.get(k).map_or("", String::as_str));
    let rows = |k: &str, least: usize| {
        let lines = draft
            .fields
            .get(k)
            .map_or(0, |t| t.lines().map(|l| 1 + l.len() / 80).sum::<usize>());
        (lines + 2).clamp(least, 32)
    };
    let mut out = String::new();
    let mut status = 200;
    let problem = draft
        .problem
        .clone()
        .or(draft.shown.as_ref().err().map(|e| e.0.clone()));
    if let Some(problem) = problem {
        status = 400;
        out += &format!(
            "<p class=\"notice bad\" role=alert><b>Not saved.</b> {}</p>",
            esc(&problem)
        );
    }
    let back = href(scope, slug);
    out += &format!(
        "<div class=editor><form method=post action=\"/edit/{0}/{1}\"><input type=hidden name=version value=\"{2}\">
<label>Title<input name=title required value=\"{3}\"></label><label>Type<input name=type required value=\"{4}\"></label>
<label>Summary <small>one or two sentences that stay true</small><textarea name=summary required rows={5}>\n{6}</textarea></label>
<label>Now <small>how things are at the moment</small><textarea name=now rows={7}>\n{8}</textarea></label>
<label>Text <small>Markdown. Link pages with [[guide:wolf]] or [[guide:wolf|a hungry wolf]]</small><textarea name=text rows={9}>\n{10}</textarea></label>
<label>Stats <small>YAML</small><textarea name=stats rows={11} spellcheck=false>\n{12}</textarea></label>
<div class=actions><button class=main name=action value=save>Save</button><button name=action value=preview>Preview</button><a href=\"{back}\">Cancel</a></div></form>",
        esc(scope),
        esc(slug),
        field("version"),
        field("title"),
        field("type"),
        rows("summary", 2),
        field("summary"),
        rows("now", 2),
        field("now"),
        rows("text", 10),
        field("text"),
        rows("stats", 4),
        field("stats")
    );
    if let Ok(p) = &draft.shown {
        let wanted = named(p);
        let names = Names::load(ctx, scope, wanted.clone()).await?;
        let missing: Vec<String> = wanted
            .into_iter()
            .filter(|w| !names.exists(w))
            .map(|w| esc(&w))
            .collect();
        out += "<section class=preview aria-label=Preview>";
        if !missing.is_empty() {
            out += &format!("<p class=notice>These links lead nowhere: {}</p>", missing.join(", "));
        }
        out += &format!("<h1>{}</h1>", esc(&p.title));
        out += &match written(ctx, p).await {
            Ok(html) => html,
            Err(e) => format!("<p class=bad>{}</p>", esc(&e.0)),
        };
        out += "</section>";
    }
    let title = format!("Edit {}", draft.fields.get("title").map_or(slug, String::as_str));
    let view = View {
        title: &title,
        scope,
        book,
        ..View::default()
    };
    Ok(view.show(ctx, status, &(out + "</div>")))
}

/// The page as the form describes it.
fn filled(before: &Page, fields: &HashMap<&str, String>) -> Result<Page> {
    let field = |k: &str| fields.get(k).cloned().unwrap_or_default();
    let need = |k: &str| {
        let text = field(k);
        if text.is_empty() {
            Err(Error(format!("The {k} is missing.")))
        } else {
            Ok(text)
        }
    };
    let stats = match field("stats") {
        text if text.is_empty() => json!({}),
        text => serde_saphyr::from_str(&text).map_err(|e| format!("The stats are not valid YAML: {e}"))?,
    };
    if !stats.is_object() {
        return Err("The stats must be names with values, such as \"hp: 12\".".into());
    }
    if !stats["map"].is_null() && stats["map"]["kind"] != "world" {
        crate::map::Grid::from_json(&stats["map"]).map_err(|e| format!("The map cannot be read: {}", e.0))?;
    }
    Ok(Page {
        title: need("title")?,
        kind: need("type")?,
        summary: need("summary")?,
        body: field("text"),
        now: field("now"),
        stats,
        ..before.clone()
    })
}

async fn save<D: Db>(ctx: &Ctx<'_, D>, scope: &str, slug: &str, form: &HashMap<String, String>) -> Result<Response> {
    let book = book_title(ctx, scope).await?;
    let before = store::load(ctx.db, scope, slug).await?.ok_or("no such page")?;
    let clean = |k: &str| form.get(k).map(|v| v.replace("\r\n", "\n").trim().to_string());
    let mut fields: HashMap<&str, String> = FIELDS.iter().filter_map(|k| Some((*k, clean(k)?))).collect();
    if let Some(missing) = FIELDS.iter().find(|k| !fields.contains_key(*k)) {
        return Err(format!("\"{missing}\" is missing").into());
    }
    let opened = clean("version").unwrap_or_default();
    let shown = filled(&before, &fields);
    let current = version(&before);
    let stale = opened != current;
    let preview = form.get("action").is_some_and(|a| a == "preview");
    if !preview
        && !stale
        && let Ok(after) = &shown
    {
        let mut said = "1";
        if *after != before {
            ctx.db
                .batch(store::save(ctx, after, Some(&before), None, "admin", "admin"))
                .await?;
            if !jev::check(ctx, &[after], None).await?.is_empty() {
                said = "doubtful";
            }
        }
        return Ok(go(format!("{}?saved={said}", href(scope, slug))));
    }
    // Saving once more after this warning is a decision, so let it through.
    let problem = (stale && !preview).then(|| {
        "The page has changed since you opened it, perhaps by the game. Compare it with the page itself in another tab. Save again to replace it with your version.".to_string()
    });
    fields.insert("version", if preview { opened } else { current });
    editor(ctx, scope, &book, slug, Draft { fields, shown, problem }).await
}

async fn logs<D: Db>(ctx: &Ctx<'_, D>, id: &str) -> Result<(Vec<Row>, Vec<Row>)> {
    let calls = ctx
        .db
        .query(stmt(
            "SELECT * FROM call_log WHERE campaign = ? ORDER BY seq",
            vec![id.into()],
        ))
        .await?;
    let changes = ctx
        .db
        .query(stmt(
            "SELECT * FROM wiki_log WHERE scope = ? ORDER BY id",
            vec![id.into()],
        ))
        .await?;
    Ok((calls, changes))
}

/// Everything about a campaign as JSON, for the playtest reports.
async fn export<D: Db>(ctx: &Ctx<'_, D>, id: &str) -> Result<Response> {
    let mut campaign = campaign(ctx, id).await?;
    let (calls, changes) = logs(ctx, id).await?;
    let parse = |rows: Vec<Row>, keys: &[&str]| -> Vec<Row> {
        rows.into_iter()
            .map(|mut r| {
                r.remove("user");
                for k in keys {
                    if let Ok(v) = serde_json::from_str(get(&r, k)) {
                        r.insert((*k).into(), v);
                    }
                }
                r
            })
            .collect()
    };
    let pages = ctx
        .db
        .query(stmt(
            "SELECT * FROM pages WHERE scope = ? ORDER BY slug",
            vec![id.into()],
        ))
        .await?;
    campaign.remove("owner");
    let all = json!({
        "campaign": campaign,
        "pages": parse(pages, &["stats"]),
        "calls": parse(calls, &["args"]),
        "changes": parse(changes, &["change", "verdict"]),
    });
    Ok(Response {
        status: 200,
        kind: "application/json",
        location: None,
        body: serde_json::to_string_pretty(&all).map_err(|e| Error(e.to_string()))?,
    })
}
