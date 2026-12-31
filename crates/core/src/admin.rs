//! Debug pages for the developer: books, campaigns, maps and the combined log.

use crate::place;
use crate::store::{self, GUIDE, Page, STORIES};
use crate::{Ctx, Db, Error, Result, Row, stmt, svg, tools};
use serde_json::{Value, json};
use std::collections::HashMap;

pub struct Response {
    pub status: u16,
    pub kind: &'static str,
    pub body: String,
}

fn html(status: u16, title: &str, body: &str) -> Response {
    let page = format!(
        "<!doctype html><html lang=en><meta charset=utf-8><meta name=viewport content=\"width=device-width\">
<title>{0}</title><style>
:root{{color-scheme:light dark}}body{{font:16px/1.5 system-ui;max-width:72rem;margin:auto;padding:1rem}}
pre{{overflow:auto;padding:.7rem;background:#8882;white-space:pre-wrap}}pre.map{{white-space:pre;line-height:1.1}}
table{{border-collapse:collapse;width:100%}}td,th{{text-align:left;vertical-align:top;padding:.3rem .6rem;border-bottom:1px solid #8884}}
textarea,input{{width:100%;box-sizing:border-box;font:inherit}}textarea{{min-height:12rem;font-family:monospace}}
.failed{{color:#c33}}.check{{margin:0 0 .5rem 1.5rem}}summary{{cursor:pointer}}</style><nav><a href=/>All books</a></nav><h1>{0}</h1>{body}</html>",
        esc(title)
    );
    Response {
        status,
        kind: "text/html; charset=utf-8",
        body: page,
    }
}

pub fn esc(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn get<'a>(row: &'a Row, key: &str) -> &'a str {
    row.get(key).and_then(Value::as_str).unwrap_or("")
}

pub async fn handle<D: Db>(
    ctx: &Ctx<'_, D>,
    path: &str,
    query: &HashMap<String, String>,
    form: Option<&HashMap<String, String>>,
) -> Response {
    let parts: Vec<&str> = path.trim_matches('/').splitn(3, '/').collect();
    let result = match (&parts[..], form) {
        ([""], None) => home(ctx).await,
        (["book", scope], None) => book(ctx, scope, query).await,
        (["log", id], None) => timeline(ctx, id).await,
        (["export", id], None) => export(ctx, id).await,
        (["page", scope, slug], None) => page(ctx, scope, slug).await,
        (["page", scope, slug], Some(form)) => edit(ctx, scope, slug, form).await,
        _ => return html(404, "Not found", ""),
    };
    result.unwrap_or_else(|e| html(400, "Error", &format!("<p>{}</p>", esc(&e.0))))
}

/// A shared book, or a campaign of this owner.
async fn allowed<D: Db>(ctx: &Ctx<'_, D>, scope: &str) -> Result<()> {
    if !store::is_shared(scope) {
        store::campaign(ctx, scope).await?;
    }
    Ok(())
}

async fn home<D: Db>(ctx: &Ctx<'_, D>) -> Result<Response> {
    let rows = ctx
        .db
        .query(stmt(
            "SELECT * FROM campaigns WHERE owner = ? ORDER BY played DESC",
            vec![ctx.owner.as_str().into()],
        ))
        .await?;
    let mut out = format!(
        "<p><a href=/book/{GUIDE}>DM guide</a> · <a href=/book/{STORIES}>Stories</a></p><h2>Campaigns</h2><table>"
    );
    for r in &rows {
        let id = esc(get(r, "id"));
        out += &format!(
            "<tr><td><a href=/book/{id}>{}</a><br><small>{id}</small><td>{}<td>{}<td><a href=/log/{id}>log</a>",
            esc(get(r, "title")),
            esc(get(r, "summary")),
            esc(get(r, "played"))
        );
    }
    Ok(html(200, "Dungeon master", &(out + "</table>")))
}

async fn book<D: Db>(ctx: &Ctx<'_, D>, scope: &str, query: &HashMap<String, String>) -> Result<Response> {
    allowed(ctx, scope).await?;
    let q = query.get("q").map_or("", String::as_str);
    let kind = query.get("type").map(String::as_str).filter(|k| !k.is_empty());
    let (pages, total) = store::search(
        ctx.db,
        &store::Search {
            scope,
            query: q,
            kind,
            filters: &[],
            limit: 200,
        },
    )
    .await?;
    let mut out = format!(
        "<form><input name=q value=\"{}\" placeholder=Search></form><p>{total} pages{}</p><table>",
        esc(q),
        if store::is_shared(scope) {
            String::new()
        } else {
            format!(
                " · <a href=/log/{0}>log</a> · <a href=/export/{0}>export</a>",
                esc(scope)
            )
        }
    );
    for p in &pages {
        out += &format!(
            "<tr><td><a href=\"/page/{}/{}\">{}</a><td>{}<td>{}",
            esc(scope),
            esc(&p.slug),
            esc(&p.title),
            esc(&p.kind),
            esc(&p.summary)
        );
    }
    Ok(html(200, scope, &(out + "</table>")))
}

async fn page<D: Db>(ctx: &Ctx<'_, D>, scope: &str, slug: &str) -> Result<Response> {
    allowed(ctx, scope).await?;
    let p = store::load(ctx.db, scope, slug).await?.ok_or("no such page")?;
    let mut out = String::new();
    if p.stats["map"]["kind"] == "world" {
        out += &svg::world(&p.stats["map"]);
    } else if !p.stats["map"].is_null()
        && let Ok(grid) = place::grid(ctx, &p).await
    {
        out += &svg::location(&grid);
    }
    if !p.stats["map"].is_null()
        && let Ok(map) = tools::draw(ctx, &p).await
    {
        out += &format!(
            "<details><summary>As the agent sees it</summary><pre class=map>{}</pre></details>",
            esc(&map)
        );
    }
    let stats = serde_json::to_string_pretty(&p.stats).unwrap_or_default();
    out += &format!(
        "<form method=post><label>Title<input name=title value=\"{}\"></label><label>Type<input name=type value=\"{}\"></label>
<label>Summary<input name=summary value=\"{}\"></label><label>Now<input name=now value=\"{}\"></label><label>Text<textarea name=text>\n{}</textarea></label>
<label>Stats<textarea name=stats>\n{}</textarea></label><button>Save</button></form>",
        esc(&p.title),
        esc(&p.kind),
        esc(&p.summary),
        esc(&p.now),
        esc(&p.body),
        esc(&stats)
    );
    let (events, total) = store::events(ctx.db, &p, 200).await?;
    if total > 0 {
        out += &format!("<h2>What happened ({total})</h2><ul>");
        for e in &events {
            out += &format!(
                "<li><a href=\"/page/{}/{}\">Session {}</a>: {}",
                esc(scope),
                esc(&e.slug),
                e.stats["session"],
                esc(&e.summary)
            );
        }
        out += "</ul>";
    }
    out += "<h2>History</h2>";
    let rows = ctx
        .db
        .query(stmt(
            "SELECT * FROM wiki_log WHERE scope = ? AND slug = ? ORDER BY id DESC",
            vec![scope.into(), slug.into()],
        ))
        .await?;
    for r in &rows {
        out += &entry(r, r["seq"].as_i64(), get(r, "action"), get(r, "at"));
    }
    Ok(html(200, &p.title, &out))
}

fn pretty(json: &str) -> String {
    serde_json::from_str::<Value>(json)
        .and_then(|v| serde_json::to_string_pretty(&v))
        .unwrap_or_else(|_| json.into())
}

/// One change of a page, with what the check for contradictions said about it.
fn entry(row: &Row, seq: Option<i64>, what: &str, note: &str) -> String {
    let seq = seq.map_or(String::new(), |s| format!("#{s} "));
    format!(
        "<details><summary>{seq}{} <small>{}</small></summary><pre>{}</pre></details>{}",
        esc(what),
        esc(note),
        esc(&pretty(get(row, "change"))),
        verdict(row)
    )
}

fn verdict(row: &Row) -> String {
    // Only these change what a page says.
    if !matches!(get(row, "action"), "create" | "change") {
        return String::new();
    }
    let text = get(row, "verdict");
    let Ok(v) = serde_json::from_str::<Value>(text) else {
        return "<p class=check><small>– not checked for contradictions</small></p>".into();
    };
    let said = |key: &str| v[key].as_str().unwrap_or("").to_string();
    let mark = match v["result"].as_str() {
        Some("fine") => "✔ no contradiction",
        Some("warning") => "⚠ may contradict the summary",
        _ => "– not checked for contradictions",
    };
    let mut out = format!(
        "<details class=check><summary><small>{mark}</small></summary><p>{}</p><pre>{}</pre><p>",
        esc(&said("asked")),
        esc(&serde_json::to_string_pretty(&v["about"]).unwrap_or_default())
    );
    if let Some(chance) = v["contradicts"].as_f64() {
        out += &format!("Probability of a contradiction: {:.0} %. ", chance * 100.0);
    }
    if v["error"].is_string() {
        out += &format!("Error: {}. ", esc(&said("error")));
    }
    out + &format!("{} {} ms</p></details>", esc(&said("model")), v["milliseconds"])
}

async fn edit<D: Db>(ctx: &Ctx<'_, D>, scope: &str, slug: &str, form: &HashMap<String, String>) -> Result<Response> {
    allowed(ctx, scope).await?;
    let before = store::load(ctx.db, scope, slug).await?.ok_or("no such page")?;
    let field = |k: &str| {
        form.get(k)
            .map(|v| v.replace("\r\n", "\n").trim().to_string())
            .filter(|v| !v.is_empty() || k == "text")
            .ok_or_else(|| Error(format!("\"{k}\" is missing")))
    };
    let stats: Value =
        serde_json::from_str(&field("stats")?).map_err(|e| format!("the stats are not valid JSON: {e}"))?;
    if !stats.is_object() {
        return Err("the stats must be a JSON object".into());
    }
    let after = Page {
        title: field("title")?,
        kind: field("type")?,
        summary: field("summary")?,
        body: field("text")?,
        now: form.get("now").map_or(before.now.clone(), |v| v.trim().to_string()),
        stats,
        ..before.clone()
    };
    if after != before {
        ctx.db
            .batch(store::save(&after, Some(&before), None, "admin", "admin", &ctx.now))
            .await?;
    }
    page(ctx, scope, slug).await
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

/// Every call in order, each followed by the changes it made.
async fn timeline<D: Db>(ctx: &Ctx<'_, D>, id: &str) -> Result<Response> {
    allowed(ctx, id).await?;
    let (calls, changes) = logs(ctx, id).await?;
    let mut out = format!(
        "<p><a href=/book/{0}>notes</a> · {1} calls, {2} changes</p>",
        esc(id),
        calls.len(),
        changes.len()
    );
    for c in &calls {
        let seq = c["seq"].as_i64();
        let failed = if c["failed"] == 1 { " class=failed" } else { "" };
        let reason = get(c, "reason");
        out += &format!(
            "<details><summary{failed}>#{} <b>{}</b> {} <small>{}</small></summary><pre>{}</pre>",
            seq.unwrap_or(0),
            esc(get(c, "tool")),
            esc(&get(c, "args").chars().take(160).collect::<String>()),
            esc(reason),
            esc(get(c, "result"))
        );
        for w in changes.iter().filter(|w| w["seq"].as_i64() == seq) {
            out += &entry(w, None, get(w, "action"), get(w, "slug"));
        }
        out += "</details>";
    }
    for w in changes.iter().filter(|w| w["seq"].is_null()) {
        let what = format!("{} {}", get(w, "action"), get(w, "slug"));
        out += &entry(w, None, &what, get(w, "at"));
    }
    Ok(html(200, &format!("Log of {id}"), &out))
}

/// Everything about a campaign as JSON, for the playtest reports.
async fn export<D: Db>(ctx: &Ctx<'_, D>, id: &str) -> Result<Response> {
    let campaign = store::campaign(ctx, id).await?;
    let (calls, changes) = logs(ctx, id).await?;
    let parse = |rows: Vec<Row>, keys: &[&str]| -> Vec<Row> {
        rows.into_iter()
            .map(|mut r| {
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
    let mut campaign = campaign;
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
        body: serde_json::to_string_pretty(&all).map_err(|e| Error(e.to_string()))?,
    })
}
