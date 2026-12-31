//! Reads the guide and story files that ship with the server, one Markdown file for each page.
//!
//! The file starts with YAML between `---` markers: `title`, `type` and `summary`. A fenced
//! `yaml stats` block holds stats. A fenced `map` block holds the grid, then lines such as
//! `label C4: cold hearth` or `object D5: stories:mill/rat`.

use crate::map::{Grid, square};
use crate::store::Page;
use crate::text::slug;
use crate::{Error, Result};
use serde_json::{Value, json};

pub fn markdown(scope: &str, name: &str, text: &str) -> Result<Page> {
    let bad = |what: &str| Error(format!("{scope}/{name}: {what}"));
    let text = text.replace("\r\n", "\n");
    let (head, body) = text
        .strip_prefix("---\n")
        .and_then(|t| t.split_once("\n---\n"))
        .ok_or_else(|| bad("the page must start with a --- block"))?;
    let head: Value = serde_saphyr::from_str(head).map_err(|e| bad(&format!("the --- block is not YAML: {e}")))?;
    let field = |key: &str| {
        let value = head[key].as_str().map(str::trim).filter(|v| !v.is_empty());
        value.map(str::to_string).ok_or_else(|| bad(&format!("missing {key}")))
    };
    let (body, stats) = cut_block(body, "yaml stats");
    let (body, map) = cut_block(&body, "map");
    let mut stats: Value = match stats {
        Some(s) => serde_saphyr::from_str(&s).map_err(|e| bad(&format!("stats are not YAML: {e}")))?,
        None => json!({}),
    };
    if !stats.is_object() {
        return Err(bad("stats must be names with values"));
    }
    if let Some(m) = map {
        stats["map"] = grid(&m).map_err(|e| bad(&e.0))?;
    }
    Ok(Page {
        scope: scope.into(),
        slug: slug(name),
        title: field("title")?,
        kind: field("type")?,
        summary: field("summary")?,
        body: body.trim().to_string(),
        now: String::new(),
        stats,
        source: None,
    })
}

fn cut_block(body: &str, kind: &str) -> (String, Option<String>) {
    let open = format!("```{kind}\n");
    let Some((before, rest)) = body.split_once(&open) else {
        return (body.to_string(), None);
    };
    let Some((inside, after)) = rest.split_once("\n```") else {
        return (body.to_string(), None);
    };
    (format!("{}{after}", before), Some(inside.to_string()))
}

fn grid(text: &str) -> Result<Value> {
    let is_note = |l: &str| l.starts_with("label ") || l.starts_with("object ");
    let rows: Vec<&str> = text.lines().take_while(|l| !is_note(l) && !l.is_empty()).collect();
    let mut grid = Grid::from_json(&json!({"rows": rows}))?;
    for line in text.lines().filter(|l| is_note(l)) {
        let (what, rest) = line.split_once(' ').unwrap_or_default();
        let (at, value) = rest
            .split_once(':')
            .ok_or_else(|| Error(format!("cannot read \"{line}\"")))?;
        let at = square(at)?;
        if !grid.inside(at) {
            return Err(format!("\"{line}\" is outside the map").into());
        }
        let value = value.trim();
        if what == "label" {
            grid.labels.push((at, value.into()));
        } else {
            grid.place(value, at, 1);
        }
    }
    for c in grid.rows.iter().flatten() {
        crate::map::terrain(&c.to_string())?;
    }
    let mut map = grid.to_json();
    map["use"] = "story".into();
    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_page_with_stats_and_a_map() {
        let p = markdown(
            "stories",
            "mlyn/sklep",
            "---\ntitle: Sklep\ntype: map\nsummary: Vlhký sklep.\n---\nText.\n\n```yaml stats\ndc: 12\nattacks:\n- {name: Kousnutí, bonus: 4}\n```\n\n```map\n####\n#..#\n####\nlabel B2: studna\nobject C2: stories:mlyn/krysa\n```\n",
        )
        .unwrap();
        assert_eq!((p.slug.as_str(), p.body.as_str()), ("mlyn/sklep", "Text."));
        assert_eq!(p.stats["dc"], 12);
        assert_eq!(p.stats["attacks"], json!([{"name": "Kousnutí", "bonus": 4}]));
        assert_eq!(p.stats["map"]["labels"][0]["text"], "studna");
        assert_eq!(p.stats["map"]["objects"][0]["at"], "C2");
        assert!(markdown("stories", "x", "no front matter").is_err());
        assert!(markdown("stories", "x", "---\ntitle: X\ntype: y\n---\n").is_err());
    }
}
