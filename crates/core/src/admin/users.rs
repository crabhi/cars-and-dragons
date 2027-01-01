//! Who may use the server, and who changed that.

use super::log::entry;
use super::view::{View, esc, get, when};
use super::{Response, history};
use crate::users::{self, Role, USERS};
use crate::{Ctx, Db, Result, stmt};
use std::collections::HashMap;

pub async fn page<D: Db>(ctx: &Ctx<'_, D>, problem: Option<&str>) -> Result<Response> {
    let mut out = String::new();
    if let Some(problem) = problem {
        out += &format!(
            "<p class=\"notice bad\" role=alert><b>Not saved.</b> {}</p>",
            esc(problem)
        );
    }
    out += "<p>Only these people can use the server, each with their own campaigns. Admins also see these debug pages.</p><table class=list>";
    for u in users::all(ctx.db).await? {
        let email = esc(get(&u, "email"));
        let role = get(&u, "role");
        let actions = if get(&u, "email") == ctx.user.email {
            format!("{} <small>this is you</small>", esc(role))
        } else {
            let choices: String = Role::ALL
                .iter()
                .map(|r| {
                    let chosen = if r.name() == role { " selected" } else { "" };
                    format!("<option{chosen}>{}</option>", r.name())
                })
                .collect();
            format!(
                "<form method=post action=/users class=inline><input type=hidden name=email value=\"{email}\"><select name=role aria-label=\"Role of {email}\">{choices}</select><button name=action value=set>Change role</button><button name=action value=remove aria-label=\"Remove {email}\">Remove</button></form>"
            )
        };
        out += &format!(
            "<tr><td>{email}<td>{actions}<td class=num><small>since {}</small>",
            esc(&when(get(&u, "added")))
        );
    }
    out += "</table><h2>Add someone</h2><form method=post action=/users class=inline><label>E-mail <input type=email name=email required></label><label>Role <select name=role><option>player</option><option>admin</option></select></label><button class=main name=action value=set>Add</button></form>";
    let rows = history(ctx, USERS, None).await?;
    if !rows.is_empty() {
        out += &format!("<h2>History <small>{}</small></h2>", rows.len());
        for r in &rows {
            out += &format!("<h3>{}</h3>{}", esc(get(r, "slug")), entry(r, USERS, false));
        }
    }
    let view = View {
        title: "Users",
        ..View::default()
    };
    Ok(view.show(ctx, if problem.is_some() { 400 } else { 200 }, &out))
}

pub async fn change<D: Db>(ctx: &Ctx<'_, D>, form: &HashMap<String, String>) -> Result<Response> {
    let field = |k: &str| form.get(k).map_or("", String::as_str);
    let done = match field("action") {
        "set" => users::set(ctx, field("email"), field("role")).await,
        "remove" => users::remove(ctx, field("email")).await,
        _ => Err("There is no such action.".into()),
    };
    match done {
        Ok(()) => Ok(super::go("/users".into())),
        Err(e) => page(ctx, Some(&e.0)).await,
    }
}

/// How many changes the page with the checks shows.
const LATEST: i64 = 200;

/// What the decision model Jev said about saved pages, in all campaigns and books.
pub async fn checks<D: Db>(ctx: &Ctx<'_, D>, query: &HashMap<String, String>) -> Result<Response> {
    let only = query.get("only").map_or("", String::as_str);
    let result = "json_extract(verdict, '$.result')";
    let counts = ctx
        .db
        .query(stmt(
            &format!("SELECT {result} AS result, count(*) AS n FROM wiki_log WHERE verdict IS NOT NULL GROUP BY 1"),
            vec![],
        ))
        .await?;
    let count = |name: &str| {
        let row = counts.iter().find(|r| get(r, "result") == name);
        row.and_then(|r| r["n"].as_i64()).unwrap_or(0)
    };
    let kinds = [
        ("warning", "May contradict"),
        ("fine", "No contradiction"),
        ("not checked", "Failed"),
    ];
    let mut out = format!(
        "<p>After a page is saved, the decision model Jev is asked whether the page contradicts its own summary. {}</p>",
        if ctx.db.has_jev() {
            "This server has a key for it."
        } else {
            "<b>This server has no key for it, so new changes are not checked.</b> Set <code>TYPESAFE_API_KEY</code>."
        }
    );
    let here = |yes: bool| if yes { " aria-current=true" } else { "" };
    let total: i64 = kinds.iter().map(|(k, _)| count(k)).sum();
    out += &format!(
        "<nav class=chips aria-label=\"Show only\"><a href=/checks{}>All <small>{total}</small></a>",
        here(only.is_empty())
    );
    for (kind, words) in kinds {
        out += &format!(
            "<a href=\"/checks?only={}\"{}>{words} <small>{}</small></a>",
            super::in_url(kind),
            here(only == kind),
            count(kind)
        );
    }
    out += "</nav>";
    let rows = ctx
        .db
        .query(stmt(
            &format!(
                "SELECT w.*, c.title AS campaign FROM wiki_log w LEFT JOIN campaigns c ON c.id = w.scope
                 WHERE w.verdict IS NOT NULL AND (?1 = '' OR {result} = ?1) ORDER BY w.id DESC LIMIT {LATEST}"
            ),
            vec![only.into()],
        ))
        .await?;
    if rows.is_empty() {
        out += "<p>Nothing here yet.</p>";
    }
    let mut place = String::new();
    for r in &rows {
        let scope = get(r, "scope");
        let book = super::view::book_name(scope).unwrap_or(get(r, "campaign"));
        let now = format!("{book}, {}", when(get(r, "at")).split(',').next().unwrap_or(""));
        if now != place {
            out += &format!("<h2>{}</h2>", esc(&now));
            place = now;
        }
        out += &entry(r, scope, true);
    }
    if rows.len() as i64 == LATEST {
        out += &format!("<p>These are the latest {LATEST}.</p>");
    }
    let view = View {
        title: "Checks by Jev",
        ..View::default()
    };
    Ok(view.show(ctx, 200, &out))
}
