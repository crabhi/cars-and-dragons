//! Pages as people read them: text with its markup, stats as a sheet, and changes as differences.

use crate::admin::view::{Names, esc, label};
use pulldown_cmark::{CowStr, Event, LinkType, Options, Parser, Tag, TagEnd, html};
use serde_json::Value;
use similar::{ChangeTag, TextDiff};

/// The wiki's Markdown as HTML. Nothing in the text can add HTML of its own.
pub fn prose(text: &str, names: &Names) -> String {
    let mut wiki: Option<(String, bool, String)> = None;
    let mut events = vec![];
    for event in Parser::new_ext(text, Options::ENABLE_TABLES | Options::ENABLE_WIKILINKS) {
        if let Some((_, _, words)) = &mut wiki {
            match event {
                Event::Text(t) | Event::Code(t) => *words += &t,
                Event::End(TagEnd::Link) => {
                    let (page, own, words) = wiki.take().unwrap_or_default();
                    let link = names.link(&page, own.then_some(words.as_str()));
                    events.push(Event::InlineHtml(link.into()));
                }
                _ => {}
            }
            continue;
        }
        events.push(match event {
            Event::Start(Tag::Link {
                link_type: LinkType::WikiLink { has_pothole },
                dest_url,
                ..
            }) => {
                wiki = Some((dest_url.to_string(), has_pothole, String::new()));
                continue;
            }
            Event::Start(Tag::Link { dest_url, .. }) => {
                let safe = ["https://", "http://", "/", "#"]
                    .iter()
                    .any(|p| dest_url.starts_with(p));
                let at = if safe { esc(&dest_url) } else { String::from("#") };
                Event::InlineHtml(format!("<a href=\"{at}\" rel=noreferrer>").into())
            }
            Event::End(TagEnd::Link) => Event::InlineHtml(CowStr::Borrowed("</a>")),
            Event::Start(Tag::Image { .. }) | Event::End(TagEnd::Image) => continue,
            Event::Html(t) | Event::InlineHtml(t) => Event::Text(t),
            other => other,
        });
    }
    let mut out = String::from("<div class=prose>");
    html::push_html(&mut out, events.into_iter());
    out + "</div>"
}

pub fn yaml(stats: &Value) -> String {
    if stats.as_object().is_none_or(|s| s.is_empty()) {
        return String::new();
    }
    serde_saphyr::to_string(stats).unwrap_or_else(|_| serde_json::to_string_pretty(stats).unwrap_or_default())
}

fn signed(v: &Value) -> String {
    v.as_i64().map_or(plain(v), |n| format!("{n:+}"))
}

fn plain(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(b) => if *b { "yes" } else { "no" }.into(),
        Value::Null => "nothing".into(),
        other => other.to_string(),
    }
}

fn simple(v: &Value) -> bool {
    !v.is_array() && !v.is_object()
}

/// Any value, without knowing what it means.
fn value(v: &Value) -> String {
    match v {
        Value::Array(items) if items.iter().all(simple) => {
            let long = items.iter().any(|i| plain(i).len() > 30);
            let all: Vec<String> = items.iter().map(|i| esc(&plain(i))).collect();
            if long {
                format!("<ul><li>{}</ul>", all.join("<li>"))
            } else {
                all.join(", ")
            }
        }
        Value::Array(items) => {
            let all: Vec<String> = items.iter().map(|i| format!("<li>{}", value(i))).collect();
            format!("<ul>{}</ul>", all.concat())
        }
        Value::Object(o) if o.values().all(|v| simple(v) && plain(v).len() < 30) => {
            let all: Vec<String> = o
                .iter()
                .map(|(k, v)| format!("{} {}", esc(&label(k)), esc(&plain(v))))
                .collect();
            all.join(", ")
        }
        Value::Object(o) => {
            let all: Vec<String> = o.iter().map(|(k, v)| pair(k, v)).collect();
            format!("<dl>{}</dl>", all.concat())
        }
        other => esc(&plain(other)),
    }
}

fn pair(key: &str, v: &Value) -> String {
    format!("<dt>{}<dd>{}", esc(&label(key)), value(v))
}

fn empty(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::String(s) => s.is_empty(),
        Value::Array(a) => a.is_empty(),
        Value::Object(o) => o.is_empty(),
        _ => false,
    }
}

fn damage(attack: &Value) -> String {
    let parts = attack["damage"].as_array().into_iter().flatten();
    let all: Vec<String> = parts
        .map(|d| {
            let when = d["when"].as_str().map_or(String::new(), |w| format!(" ({w})"));
            format!("{} {}{when}", plain(&d["dice"]), d["type"].as_str().unwrap_or(""))
        })
        .collect();
    all.join(" + ")
}

fn attack(a: &Value) -> String {
    let mut how = vec![];
    if !a["bonus"].is_null() {
        how.push(format!("{} to hit", signed(&a["bonus"])));
    }
    if !a["reach"].is_null() {
        how.push(format!("reach {} ft", plain(&a["reach"])));
    }
    if let Some(range) = a["range"].as_array() {
        let all: Vec<String> = range.iter().map(plain).collect();
        how.push(format!("range {} ft", all.join("/")));
    }
    let damage = damage(a);
    format!(
        "<li><b>{}</b> {}{}",
        esc(&plain(&a["name"])),
        esc(&how.join(", ")),
        if damage.is_empty() {
            String::new()
        } else {
            format!("<br>{}", esc(&damage))
        }
    )
}

/// Stats as a character sheet: what matters in play first, then everything else by name.
pub fn sheet(stats: &Value, names: &Names) -> String {
    // The map and the place on it are shown as a picture.
    let mut done = vec!["map", "position", "map_kind"];
    let mut out = String::new();
    let mut facts = String::new();
    let mut fact =
        |name: &str, text: String| facts += &format!("<div><b>{}</b><small>{name}</small></div>", esc(&text));
    if !stats["hp"].is_null() {
        let mut hp = plain(&stats["hp"]);
        if !stats["max_hp"].is_null() {
            hp += &format!(" / {}", plain(&stats["max_hp"]));
        }
        if stats["temp_hp"].as_i64().unwrap_or(0) > 0 {
            hp += &format!(" + {}", plain(&stats["temp_hp"]));
        }
        fact("Hit points", hp);
        done.extend(["hp", "max_hp", "temp_hp"]);
    }
    for (key, name) in [
        ("ac", "Armor Class"),
        ("speed", "Speed"),
        ("level", "Level"),
        ("class", "Class"),
        ("species", "Species"),
        ("cr", "Challenge"),
        ("gold", "Gold"),
    ] {
        if simple(&stats[key]) && !empty(&stats[key]) {
            let text = plain(&stats[key]);
            fact(
                name,
                match (key, text.as_str()) {
                    ("cr", "0.125") => "1/8".into(),
                    ("cr", "0.25") => "1/4".into(),
                    ("cr", "0.5") => "1/2".into(),
                    _ => text,
                },
            );
            done.push(key);
        }
    }
    if !facts.is_empty() {
        out += &format!("<div class=facts>{facts}</div>");
    }
    if let Some(all) = stats["conditions"].as_array().filter(|c| !c.is_empty()) {
        let all: Vec<String> = all
            .iter()
            .map(|c| format!("<span class=badge>{}</span>", esc(&plain(c))))
            .collect();
        out += &format!("<p>{}</p>", all.join(" "));
        done.push("conditions");
    }
    if let Some(order) = stats["order"].as_array() {
        out += "<h2>Turn order</h2><ol>";
        for (i, o) in order.iter().enumerate() {
            let who: Vec<String> = o["who"].as_array().into_iter().flatten().map(plain).collect();
            let turn = if stats["turn"].as_u64() == Some(i as u64) {
                " <span class=badge>on turn</span>"
            } else {
                ""
            };
            out += &format!(
                "<li>{} <small>initiative {}</small>{turn}",
                names.links(&who),
                plain(&o["initiative"])
            );
        }
        out += "</ol>";
        done.extend(["order", "turn"]);
    }
    if stats["abilities"]["str"].is_object() {
        out += "<table class=abilities><tr><th>";
        const ABILITIES: [&str; 6] = ["str", "dex", "con", "int", "wis", "cha"];
        for a in ABILITIES {
            out += &format!("<th>{}", a.to_uppercase());
        }
        for (key, name) in [("score", "Score"), ("mod", "Mod"), ("save", "Save")] {
            out += &format!("<tr><td><small>{name}</small>");
            for a in ABILITIES {
                let v = &stats["abilities"][a][key];
                let text = if v.is_null() {
                    "–".into()
                } else if key == "score" {
                    plain(v)
                } else {
                    signed(v)
                };
                out += &format!("<td>{}", esc(&text));
            }
        }
        out += "</table>";
        done.push("abilities");
    }
    if let Some(all) = stats["attacks"].as_array().filter(|a| !a.is_empty()) {
        let all: Vec<String> = all.iter().map(attack).collect();
        out += &format!("<h3>Attacks</h3><ul>{}</ul>", all.concat());
        done.push("attacks");
    }
    if let Some(all) = stats["traits"].as_array().filter(|t| !t.is_empty()) {
        out += "<h3>Traits</h3><ul>";
        for t in all {
            out += &format!(
                "<li><b>{}</b> {}",
                esc(&plain(&t["name"])),
                esc(t["note"].as_str().unwrap_or(""))
            );
            let mut more = vec![];
            for (key, value) in t.as_object().into_iter().flatten() {
                if key != "name" && key != "note" {
                    let text = if simple(value) { plain(value) } else { value.to_string() };
                    more.push(format!("{}: {text}", label(key).to_lowercase()));
                }
            }
            if !more.is_empty() {
                out += &format!(" <small>({})</small>", esc(&more.join(", ")));
            }
        }
        out += "</ul>";
        done.push("traits");
    }
    if stats["damage"].is_array()
        && stats["damage"]
            .as_array()
            .is_some_and(|d| d.iter().all(Value::is_object))
    {
        out += &format!("<dl><dt>Damage<dd>{}</dl>", esc(&damage(stats)));
        done.push("damage");
    }
    let rest = stats.as_object().into_iter().flatten();
    let rest: String = rest
        .filter(|(k, v)| !done.contains(&k.as_str()) && !empty(v))
        .map(|(k, v)| pair(k, v))
        .collect();
    if !rest.is_empty() {
        out += &format!("<dl>{rest}</dl>");
    }
    out
}

/// The smallest parts that differ, each with where it is.
fn leaves(path: &str, from: &Value, to: &Value, out: &mut Vec<(String, Value, Value)>) {
    let at = |key: &str| {
        if path.is_empty() {
            key.to_string()
        } else {
            format!("{path}.{key}")
        }
    };
    match (from, to) {
        (Value::Object(a), Value::Object(b)) => {
            let mut keys: Vec<&String> = a.keys().chain(b.keys().filter(|k| !a.contains_key(*k))).collect();
            keys.sort();
            for k in keys {
                leaves(&at(k), &from[k.as_str()], &to[k.as_str()], out);
            }
        }
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                leaves(&at(&(i + 1).to_string()), x, y, out);
            }
        }
        (Value::Array(a), Value::Array(b)) => {
            for x in a.iter().filter(|x| !b.contains(x)) {
                out.push((path.into(), x.clone(), Value::Null));
            }
            for y in b.iter().filter(|y| !a.contains(y)) {
                out.push((path.into(), Value::Null, y.clone()));
            }
        }
        _ if from != to => out.push((path.into(), from.clone(), to.clone())),
        _ => {}
    }
}

fn words(from: &str, to: &str) -> String {
    let diff = TextDiff::from_words(from, to);
    let mut out = String::new();
    for c in diff.iter_all_changes() {
        let text = esc(c.value()).replace('\n', "<br>");
        out += &match c.tag() {
            ChangeTag::Equal => text,
            ChangeTag::Insert => format!("<ins>{text}</ins>"),
            ChangeTag::Delete => format!("<del>{text}</del>"),
        };
    }
    out.replace("</ins><ins>", "").replace("</del><del>", "")
}

/// A change from the wiki log in one line, and in full.
pub struct Change {
    pub brief: String,
    pub full: String,
}

pub fn change(text: &str) -> Change {
    let all: Value = serde_json::from_str(text).unwrap_or(Value::Null);
    for (key, word) in [("created", "created"), ("deleted", "deleted")] {
        if all[key].is_object() {
            let page = &all[key];
            let said = ["now", "summary"]
                .iter()
                .filter_map(|k| page[*k].as_str())
                .find(|t| !t.is_empty());
            return Change {
                brief: format!("{word}: {}", said.unwrap_or("")),
                full: format!(
                    "<p>{}</p><details><summary>The whole page</summary><pre>{}</pre></details>",
                    esc(page["summary"].as_str().unwrap_or("")),
                    esc(&yaml(page))
                ),
            };
        }
    }
    let mut brief: Vec<String> = vec![];
    let mut full = String::new();
    for (field, c) in all.as_object().into_iter().flatten() {
        let (from, to) = (&c["from"], &c["to"]);
        if let (Some(a), Some(b)) = (from.as_str(), to.as_str()) {
            let word = |t: &str| !t.is_empty() && !t.contains(char::is_whitespace);
            brief.push(if field == "now" && !b.is_empty() {
                format!("now: {b}")
            } else if word(a) && word(b) {
                format!("{field} {a} → {b}")
            } else {
                field.clone()
            });
            full += &format!("<li><b>{}</b> {}", esc(&label(field)), words(a, b));
            continue;
        }
        let mut parts = vec![];
        leaves("", from, to, &mut parts);
        for (path, a, b) in &parts {
            let show = |v: &Value| {
                let text = if simple(v) { plain(v) } else { v.to_string() };
                // Rows of a map are drawn with spaces.
                if path.contains("rows") {
                    text.replace(' ', "\u{a0}")
                } else {
                    text
                }
            };
            let name = path.trim_start_matches("map.");
            let name = if name.is_empty() { field.as_str() } else { name };
            let (words, html) = match (a, b) {
                (Value::Null, b) => (format!("+ {}", show(b)), format!("<ins>{}</ins>", esc(&show(b)))),
                (a, Value::Null) => (format!("− {}", show(a)), format!("<del>{}</del>", esc(&show(a)))),
                (a, b) => (
                    format!("{} → {}", show(a), show(b)),
                    format!("<del>{}</del> → <ins>{}</ins>", esc(&show(a)), esc(&show(b))),
                ),
            };
            brief.push(format!("{name} {words}"));
            full += &format!("<li><b>{}</b> {html}", esc(name));
        }
    }
    let more = brief.len().saturating_sub(3);
    brief.truncate(3);
    let mut brief = brief.join(" · ");
    if more > 0 {
        brief += &format!(" · {more} more");
    }
    Change {
        brief,
        full: format!("<ul class=diff>{full}</ul>"),
    }
}

/// The start of a text, cut between characters.
pub fn start(text: &str, length: usize) -> String {
    match text.char_indices().nth(length) {
        Some((i, _)) => format!("{}…", text[..i].trim_end()),
        None => text.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn changes_show_only_what_differs() {
        let sheet = json!({"hp": 9, "abilities": {"str": 3}, "items": ["rope"]});
        let after = json!({"hp": 4, "abilities": {"str": 3}, "items": ["rope", "<b>key</b>"]});
        let c = change(&json!({"stats": {"from": sheet, "to": after}}).to_string());
        assert_eq!(c.brief, "hp 9 → 4 · items + <b>key</b>");
        assert!(!c.full.contains("str") && !c.full.contains("<b>key"), "{}", c.full);
        let c = change(&json!({"text": {"from": "Odo lives here.", "to": "Odo died here."}}).to_string());
        assert!(
            c.full.contains("<del>lives</del>") && c.full.contains("<ins>died</ins>"),
            "{}",
            c.full
        );
    }

    #[test]
    fn stats_in_yaml_read_back_the_same() {
        let odd = json!({"cr": 0.25, "range": "1/4", "note": "no", "dice": "2", "a": {"b": ["- x", "y: z", "#", "", "null", "1e3"]},
            "rows": ["  ##  ", "~+/", "0123"], "long": "x ".repeat(200), "lines": "one\n\n two\n", "deep": [{"k": []}, {}]});
        assert_eq!(
            serde_saphyr::from_str::<Value>(&yaml(&odd)).unwrap(),
            odd,
            "{}",
            yaml(&odd)
        );
    }
}
