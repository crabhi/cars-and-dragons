//! What all debug pages share: the frame, links between pages and small helpers.

use crate::admin::Response;
use crate::store::{self, GUIDE, STORIES};
use crate::{Ctx, Db, Result, Row, stmt};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};

pub fn esc(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// For the value of one query parameter.
pub fn in_url(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' => char::from(b).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

pub fn get<'a>(row: &'a Row, key: &str) -> &'a str {
    row.get(key).and_then(Value::as_str).unwrap_or("")
}

/// `2026-12-31T16:41:37Z` as people write it. All times are UTC.
pub fn when(at: &str) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let part = |from, to| at.get(from..to).unwrap_or("");
    let month = part(5, 7)
        .parse::<usize>()
        .ok()
        .and_then(|m| MONTHS.get(m.wrapping_sub(1)));
    match month {
        Some(m) => format!(
            "{} {m} {}, {} UTC",
            part(8, 10).trim_start_matches('0'),
            part(0, 4),
            part(11, 16)
        ),
        None => at.into(),
    }
}

/// The name of a group of pages of one type.
pub fn group(kind: &str) -> String {
    match kind {
        "campaign" => "This campaign",
        "session" => "Sessions",
        "character" => "Heroes",
        "npc" => "People",
        "place" => "Places",
        "map" => "Maps",
        "monster" => "Monsters",
        "item" => "Items",
        "thread" => "Loose threads",
        "scene" => "Scenes",
        "story" => "Story",
        "event" => "Events",
        "fight" => "Fight",
        "craft" => "Running the game",
        "rule" => "Rules",
        "spell" => "Spells",
        "magic-item" => "Magic items",
        "class" => "Classes",
        "weapon" => "Weapons",
        "feat" => "Feats",
        "origin" => "Origins",
        other => return label(other),
    }
    .into()
}

/// `casting_time` as `Casting time`.
pub fn label(key: &str) -> String {
    match key {
        "hp_dice" => return "Hit dice".into(),
        "xp" => return "XP".into(),
        "spell_dc" => return "Spell save DC".into(),
        "dc" => return "DC".into(),
        _ => {}
    }
    let text = key.replace(['_', '-'], " ");
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => text,
    }
}

pub fn href(scope: &str, slug: &str) -> String {
    format!("/page/{}/{}", esc(scope), esc(slug))
}

struct Known {
    title: String,
    hp: Option<(i64, i64)>,
}

/// Titles of the pages that a view links to, looked up together.
pub struct Names {
    scope: String,
    known: HashMap<String, Known>,
}

impl Names {
    pub async fn load<D: Db>(ctx: &Ctx<'_, D>, scope: &str, pages: impl IntoIterator<Item = String>) -> Result<Names> {
        let mut wanted: BTreeSet<(String, String)> = BTreeSet::new();
        wanted.extend(pages.into_iter().filter_map(|p| store::resolve(scope, &p).ok()));
        // A page may only show the titles of its own campaign and of the shared books.
        wanted.retain(|(s, _)| s == scope || store::is_shared(s));
        let wanted: Vec<_> = wanted.into_iter().collect();
        let mut known = HashMap::new();
        // D1 takes up to 100 parameters in one query.
        for part in wanted.chunks(45) {
            let places = vec!["(?, ?)"; part.len()].join(", ");
            let params = part.iter().flat_map(|(s, n)| [s.as_str().into(), n.as_str().into()]);
            let sql = format!(
                "SELECT scope, slug, title, json_extract(stats, '$.hp') AS hp, json_extract(stats, '$.max_hp') AS max_hp
                 FROM pages WHERE deleted = 0 AND (scope, slug) IN (VALUES {places})"
            );
            for r in ctx.db.query(stmt(&sql, params.collect())).await? {
                known.insert(
                    format!("{}:{}", get(&r, "scope"), get(&r, "slug")),
                    Known {
                        title: get(&r, "title").into(),
                        hp: r["hp"].as_i64().zip(r["max_hp"].as_i64()),
                    },
                );
            }
        }
        Ok(Names {
            scope: scope.into(),
            known,
        })
    }

    fn find(&self, page: &str) -> Option<(String, &Known)> {
        let (scope, slug) = store::resolve(&self.scope, page).ok()?;
        let known = self.known.get(&format!("{scope}:{slug}"))?;
        Some((href(&scope, &slug), known))
    }

    pub fn title(&self, page: &str) -> String {
        self.find(page).map_or(page.into(), |(_, k)| k.title.clone())
    }

    pub fn exists(&self, page: &str) -> bool {
        self.find(page).is_some()
    }

    pub fn href(&self, page: &str) -> Option<String> {
        self.find(page).map(|(at, _)| at)
    }

    pub fn hp(&self, page: &str) -> Option<(i64, i64)> {
        self.find(page).and_then(|(_, k)| k.hp)
    }

    /// A link with the page's title, or with the writer's own words.
    pub fn link(&self, page: &str, words: Option<&str>) -> String {
        match self.find(page) {
            Some((at, k)) => format!(
                "<a href=\"{at}\" title=\"{}\">{}</a>",
                esc(page),
                esc(words.unwrap_or(&k.title))
            ),
            None => format!(
                "<span class=missing title=\"There is no page {0}\">{1}</span>",
                esc(page),
                esc(words.unwrap_or(page))
            ),
        }
    }

    pub fn links(&self, pages: &[String]) -> String {
        let all: Vec<String> = pages.iter().map(|p| self.link(p, None)).collect();
        all.join(", ")
    }
}

/// The frame around a page.
#[derive(Default)]
pub struct View<'a> {
    pub title: &'a str,
    /// The book this page belongs to, and a campaign's title.
    pub scope: &'a str,
    pub book: &'a str,
    /// Which tab of a campaign is open: `notes` or `log`.
    pub tab: &'a str,
    pub query: &'a str,
    /// Leave out the heading when the body has its own.
    pub bare: bool,
}

pub fn book_name(scope: &str) -> Option<&'static str> {
    match scope {
        GUIDE => Some("DM guide"),
        STORIES => Some("Stories"),
        _ => None,
    }
}

/// A whole page. `email` and `logout` are of whoever looks at it.
pub fn html(title: &str, top: &str, email: &str, logout: Option<&str>, status: u16, body: &str) -> Response {
    let who = logout.map_or(String::new(), |to| {
        format!(
            "<div class=who><small>{}</small><a class=button href=\"{to}\">Log out</a></div>",
            esc(email)
        )
    });
    Response {
        status,
        kind: "text/html; charset=utf-8",
        location: None,
        body: format!(
            "<!doctype html><html lang=en><meta charset=utf-8><meta name=viewport content=\"width=device-width\"><title>{}</title><style>{}</style><header><div>{top}{who}</div></header><main>{body}</main></html>",
            esc(title),
            include_str!("style.css")
        ),
    }
}

impl View<'_> {
    pub fn show<D: Db>(&self, ctx: &Ctx<'_, D>, status: u16, body: &str) -> Response {
        let here = |yes: bool| if yes { " aria-current=page" } else { "" };
        let mut top = format!(
            "<nav aria-label=Books><a href=/{}>Campaigns</a><a href=/book/{GUIDE}{}>DM guide</a><a href=/book/{STORIES}{}>Stories</a><a href=/checks{}>Checks</a><a href=/users{}>Users</a></nav>",
            here(self.title == "Campaigns"),
            here(self.scope == GUIDE),
            here(self.scope == STORIES),
            here(self.title == "Checks by Jev"),
            here(self.title == "Users")
        );
        let scope = esc(self.scope);
        let book = esc(if self.book.is_empty() { self.scope } else { self.book });
        if !scope.is_empty() {
            top += &format!(
                "<form action=/book/{scope} role=search><input type=search name=q value=\"{}\" aria-label=Search placeholder=\"Search {book}\"></form>",
                esc(self.query)
            );
        }
        let mut out = String::new();
        if !scope.is_empty() {
            out += &format!("<p class=crumbs><a href=/book/{scope}>{book}</a>");
            if !store::is_shared(self.scope) {
                out += &format!(
                    " <span class=tabs>· <a href=/book/{scope}{}>Notes</a> · <a href=/log/{scope}{}>Log</a> · <a href=/export/{scope}>Export</a></span>",
                    here(self.tab == "notes"),
                    here(self.tab == "log")
                );
            }
            out += "</p>";
        }
        if !self.bare {
            out += &format!("<h1>{}</h1>", esc(self.title));
        }
        out += body;
        html(self.title, &top, &ctx.user.email, ctx.logout, status, &out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_and_labels() {
        assert_eq!(when("2026-12-31T16:41:37Z"), "31 Dec 2026, 16:41 UTC");
        assert_eq!(when("later"), "later");
        assert_eq!(label("casting_time"), "Casting time");
        assert_eq!(in_url("vlk & žába"), "vlk%20%26%20%C5%BE%C3%A1ba");
    }
}
