//! The combined log of a campaign: every call the agent made and what it changed.

use super::render::{change, start};
use super::view::{Names, View, esc, get, href, in_url, label, when};
use super::{Response, book_title, logs};
use crate::store::SESSION;
use crate::{Ctx, Db, Result, Row};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

/// One change of a page, with what the check for contradictions said about it.
/// The log names the page that changed; the page's own history names the call.
pub fn entry(row: &Row, scope: &str, in_log: bool) -> String {
    let c = change(get(row, "change"));
    let what = if in_log {
        format!(
            "<a href=\"{}\">{}</a>",
            href(scope, get(row, "slug")),
            esc(get(row, "slug"))
        )
    } else {
        esc(&when(get(row, "at")))
    };
    let seq = row["seq"].as_i64();
    // Whoever plays a campaign makes all its calls, so only other changes need a name there.
    let who = match get(row, "user") {
        who if who.is_empty() || (in_log && seq.is_some()) => String::new(),
        who => format!(" · {}", esc(who)),
    };
    let by = match seq {
        Some(seq) if !in_log => format!(" · <a href=\"/log/{}/{seq}\">call {seq}</a>", esc(scope)),
        _ => String::new(),
    };
    format!(
        "<details class=change><summary>{} <small>{} · {what}{by}{who}{}</small></summary>{}{}</details>",
        esc(&start(&c.brief, 220)),
        esc(get(row, "action")),
        mark(row),
        c.full,
        verdict(row)
    )
}

/// The check's answer at a glance, when it gave one.
fn mark(row: &Row) -> &'static str {
    match serde_json::from_str::<Value>(get(row, "verdict"))
        .ok()
        .and_then(|v| v["result"].as_str().map(str::to_string))
    {
        Some(r) if r == "fine" => " · ✔ checked",
        Some(r) if r == "warning" => " · <b class=bad>⚠ may contradict</b>",
        Some(_) => " · – check failed",
        None => "",
    }
}

fn verdict(row: &Row) -> String {
    // Only these change what a page says.
    if !matches!(get(row, "action"), "create" | "change" | "admin") {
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

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| p.as_str().map(str::to_string))
        .collect()
}

/// What a call did, in words: what it was about, and why.
struct Brief {
    what: String,
    why: String,
}

fn brief(c: &Row) -> Brief {
    let args: Value = serde_json::from_str(get(c, "args")).unwrap_or(Value::Null);
    let text = |k: &str| args[k].as_str().unwrap_or("").to_string();
    let result = get(c, "result");
    let first = |n: usize| {
        result
            .lines()
            .filter(|l| !l.trim().is_empty())
            .take(n)
            .collect::<Vec<_>>()
            .join(" · ")
    };
    let what = if c["failed"] == 1 {
        format!("Refused: {}", first(1))
    } else {
        match get(c, "tool") {
            "read_page" => strings(&args["pages"]).join(", "),
            "save_event" => text("what"),
            "search" => {
                let kind = text("type");
                let mut out = if text("query").is_empty() {
                    "everything".into()
                } else {
                    format!("“{}”", text("query"))
                };
                if !kind.is_empty() {
                    out += &format!(" of type {kind}");
                }
                format!("{out} in {}", text("book"))
            }
            "view_map" => text("map"),
            "start_campaign" => text("title"),
            "fight" if args["action"] == "start" => format!("Start: {}", strings(&args["who"]).join(", ")),
            "roll_action" | "roll" | "measure" | "update_stats" => first(2),
            _ => first(1),
        }
    };
    let mut why: Vec<String> = vec![get(c, "reason").to_string()];
    for list in ["actions", "rolls"] {
        why.extend(
            args[list]
                .as_array()
                .into_iter()
                .flatten()
                .map(|a| a["reason"].as_str().unwrap_or("").to_string()),
        );
    }
    why.retain(|w| !w.is_empty());
    why.dedup();
    Brief {
        what: start(&what, 260),
        why: start(&why.join(" · "), 260),
    }
}

fn time(row: &Row) -> &str {
    get(row, "at").get(11..19).unwrap_or("")
}

/// Every call in order, each followed by the changes it made.
pub async fn timeline<D: Db>(ctx: &Ctx<'_, D>, id: &str, query: &HashMap<String, String>) -> Result<Response> {
    let title = book_title(ctx, id).await?;
    let (calls, changes) = logs(ctx, id).await?;
    let wanted = |k: &str| query.get(k).map_or("", |v| v.trim());
    let (tool, only, q) = (wanted("tool"), wanted("only"), wanted("find"));
    let mut by_call: HashMap<i64, Vec<&Row>> = HashMap::new();
    for w in &changes {
        if let Some(seq) = w["seq"].as_i64() {
            by_call.entry(seq).or_default().push(w);
        }
    }
    // A session ends when it is written up. What follows still belongs to it until the DM reads its notes again.
    let mut sessions: Vec<(usize, String)> = vec![];
    let mut ended: Option<String> = None;
    let mut starts = vec![0];
    for (i, c) in calls.iter().enumerate() {
        if ended.is_some() && matches!(get(c, "tool"), "read_page" | "search" | "view_map") {
            sessions.push((starts.last().copied().unwrap_or(0), ended.take().unwrap_or_default()));
            starts.push(i);
        }
        for w in by_call.get(&c["seq"].as_i64().unwrap_or(0)).into_iter().flatten() {
            let v: Value = serde_json::from_str(get(w, "change")).unwrap_or(Value::Null);
            if v["created"]["type"] == SESSION {
                ended = Some(v["created"]["title"].as_str().unwrap_or("").to_string());
            }
        }
    }
    sessions.push((
        starts.last().copied().unwrap_or(0),
        ended.unwrap_or("not written up yet".into()),
    ));

    let failed = calls.iter().filter(|c| c["failed"] == 1).count();
    let mut tools: BTreeMap<&str, usize> = BTreeMap::new();
    for c in &calls {
        *tools.entry(get(c, "tool")).or_default() += 1;
    }
    let base = format!("/log/{}", esc(id));
    let keep = if q.is_empty() {
        String::new()
    } else {
        format!("&amp;find={}", in_url(q))
    };
    let here = |yes: bool| if yes { " aria-current=true" } else { "" };
    let mut out = format!(
        "<form action=\"{base}\" class=find><label>Find in the log <small>a name, a word from a reason or an answer</small><input type=search name=find value=\"{}\"></label></form>
<nav class=chips aria-label=\"Show only\"><a href=\"{base}?{keep}\"{}>All calls <small>{}</small></a><a href=\"{base}?only=changes{keep}\"{}>With changes</a>",
        esc(q),
        here(tool.is_empty() && only.is_empty()),
        calls.len(),
        here(only == "changes")
    );
    if failed > 0 {
        out += &format!(
            "<a href=\"{base}?only=failed{keep}\"{}>Refused <small>{failed}</small></a>",
            here(only == "failed")
        );
    }
    for (t, n) in &tools {
        out += &format!(
            "<a href=\"{base}?tool={}{keep}\"{}>{} <small>{n}</small></a>",
            in_url(t),
            here(*t == tool),
            esc(&label(t))
        );
    }
    out += "</nav>";
    if sessions.len() > 1 {
        out += "<nav class=meta aria-label=Sessions><span>Go to</span>";
        for (i, (_, name)) in sessions.iter().enumerate() {
            out += &format!(
                "<a href=\"#session-{0}\" title=\"{1}\">Session {0}</a>",
                i + 1,
                esc(name)
            );
        }
        out += "</nav>";
    }
    let sought = crate::text::fold(q);
    let mut shown = 0;
    for (i, (from, name)) in sessions.iter().enumerate() {
        let to = sessions.get(i + 1).map_or(calls.len(), |s| s.0);
        let mut rows = String::new();
        for c in &calls[*from..to] {
            let seq = c["seq"].as_i64().unwrap_or(0);
            let made = by_call.get(&seq).map_or(&[][..], Vec::as_slice);
            let text = || crate::text::fold(&format!("{} {} {}", get(c, "args"), get(c, "reason"), get(c, "result")));
            if (!tool.is_empty() && tool != get(c, "tool"))
                || (only == "failed" && c["failed"] != 1)
                || (only == "changes" && made.is_empty())
                || (!sought.is_empty() && !text().contains(&sought))
            {
                continue;
            }
            shown += 1;
            rows += &row(c, id, made);
        }
        if !rows.is_empty() {
            let day = calls.get(*from).map_or(String::new(), |c| when(get(c, "at")));
            out += &format!(
                "<h2 id=session-{0}>Session {0}: {1} <small>{day}</small></h2>{rows}",
                i + 1,
                esc(name)
            );
        }
    }
    if shown == 0 {
        out += &format!("<p>No call matches. <a href=\"{base}\">Show all</a></p>");
    }
    let own: Vec<&Row> = changes.iter().filter(|w| w["seq"].is_null()).collect();
    if !own.is_empty() {
        out += "<h2>Changed in these debug pages</h2>";
        out.extend(own.iter().map(|w| entry(w, id, true)));
    }
    let view = View {
        title: "Log",
        scope: id,
        book: &title,
        tab: "log",
        ..View::default()
    };
    Ok(view.show(ctx, 200, &out))
}

fn row(c: &Row, id: &str, made: &[&Row]) -> String {
    let b = brief(c);
    let seq = c["seq"].as_i64().unwrap_or(0);
    let failed = if c["failed"] == 1 { " bad" } else { "" };
    let mut inside = String::new();
    // The answers to these are pages, which are easier to read as such.
    if !matches!(get(c, "tool"), "read_page" | "search") {
        inside += &format!("<pre>{}</pre>", esc(&start(get(c, "result"), 900)));
    }
    inside.extend(made.iter().map(|w| entry(w, id, true)));
    let why = if b.why.is_empty() {
        String::new()
    } else {
        format!("<small>{}</small>", esc(&b.why))
    };
    format!(
        "<details class=row><summary><small>{seq}</small><b class=\"small{failed}\">{}</b><span class=\"what{failed}\">{}{why}</span><small>{}</small></summary><div class=inside><p><a href=\"/log/{}/{seq}\">Everything about this call</a></p>{inside}</div></details>",
        esc(&label(get(c, "tool"))),
        esc(&b.what),
        esc(time(c)),
        esc(id)
    )
}

/// One call in full.
pub async fn call<D: Db>(ctx: &Ctx<'_, D>, id: &str, seq: &str) -> Result<Response> {
    let book = book_title(ctx, id).await?;
    let number: i64 = seq.parse().map_err(|_| "calls have numbers")?;
    let (calls, changes) = logs(ctx, id).await?;
    let at = calls
        .iter()
        .position(|c| c["seq"].as_i64() == Some(number))
        .ok_or("no such call")?;
    let c = &calls[at];
    let next = |i: Option<usize>, words: &str| {
        i.and_then(|i| calls.get(i)).map_or(String::new(), |c| {
            format!("<a href=\"/log/{}/{}\">{words}</a>", esc(id), c["seq"])
        })
    };
    let b = brief(c);
    let args: Value = serde_json::from_str(get(c, "args")).unwrap_or(Value::Null);
    let names = Names::load(ctx, id, strings(&args["pages"])).await?;
    let mut out = format!(
        "<p class=meta><span>{}</span><span>{}</span>{}{}</p>",
        esc(&when(get(c, "at"))),
        esc(get(c, "user")),
        next(at.checked_sub(1), "← Previous"),
        next(Some(at + 1), "Next →")
    );
    if !b.why.is_empty() {
        out += &format!("<p class=lead>{}</p>", esc(&b.why));
    }
    if args["pages"].is_array() {
        out += &format!("<p>Pages: {}</p>", names.links(&strings(&args["pages"])));
    }
    let made: Vec<&Row> = changes.iter().filter(|w| w["seq"].as_i64() == Some(number)).collect();
    let heading = if c["failed"] == 1 {
        "<h2 class=bad>Refused</h2>"
    } else {
        "<h2>Answer</h2>"
    };
    out += &format!("{heading}<pre>{}</pre>", esc(get(c, "result")));
    if !made.is_empty() {
        out += "<h2>Changes</h2>";
        out.extend(made.iter().map(|w| entry(w, id, true)));
    }
    out += &format!(
        "<h2>What the agent sent</h2><pre>{}</pre>",
        esc(&serde_json::to_string_pretty(&args).unwrap_or_default())
    );
    let title = format!("Call {number}: {}", label(get(c, "tool")));
    let view = View {
        title: &title,
        scope: id,
        book: &book,
        tab: "log",
        ..View::default()
    };
    Ok(view.show(ctx, 200, &out))
}
