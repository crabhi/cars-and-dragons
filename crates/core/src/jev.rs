//! An optional second look at saved pages: does what a page now says contradict its own summary?
//!
//! The page is saved before anyone asks, so without a key, or if the service fails or is slow,
//! nothing is lost. The answer is kept with the change for the debug pages.

use crate::store::Page;
use crate::{Ctx, Db, Result, stmt};
use serde_json::{Map, Value, json};

/// From this probability on, the dungeon master hears about it.
const DOUBTFUL: f64 = 0.7;

const QUESTION: &str = "Does the text say something about how things are now that contradicts the summary? \
Something that only one of them mentions is not a contradiction.";

/// The body of a request with one question for each page.
fn question(pages: &[&Page]) -> Value {
    let mut state = Map::new();
    let mut questions = Map::new();
    for (i, p) in pages.iter().enumerate() {
        let id = format!("page_{}", i + 1);
        // What is true now comes from here if the page says so, and from the whole text if not.
        let text = if p.now.is_empty() { &p.body } else { &p.now };
        state.insert(
            id.clone(),
            json!({"title": p.title, "summary": p.summary, "text": text.chars().take(8000).collect::<String>()}),
        );
        questions.insert(
            id.clone(),
            json!({"type": "noul", "instructions": format!("Look only at `{id}`. {QUESTION}")}),
        );
    }
    json!({"model": "jev-latest", "state": state, "questions": questions})
}

/// Ask about pages that one call has just saved. Returns warnings for the dungeon master.
pub async fn check<D: Db>(ctx: &Ctx<'_, D>, pages: &[&Page], seq: Option<i64>) -> Result<Vec<String>> {
    let pages: Vec<&Page> = pages
        .iter()
        .filter(|p| !p.now.is_empty() || !p.body.is_empty())
        .copied()
        .collect();
    if pages.is_empty() {
        return Ok(vec![]);
    }
    let asked = question(&pages);
    let began = ctx.db.clock();
    let Some(answer) = ctx.db.ask_jev(&asked).await else {
        return Ok(vec![]);
    };
    let took = (ctx.db.clock() - began).round();
    let mut warnings = vec![];
    let mut stmts = vec![];
    for (i, p) in pages.iter().enumerate() {
        let id = format!("page_{}", i + 1);
        let mut verdict = json!({"asked": QUESTION, "about": asked["state"][&id], "milliseconds": took});
        let said = answer.as_ref().map_err(|e| e.0.clone()).and_then(|a| {
            let chance = a["answers"][&id]["noul"].as_f64();
            verdict["model"] = a["model"].clone();
            chance.ok_or_else(|| format!("the answer has no probability: {a}"))
        });
        match said {
            Ok(chance) => {
                verdict["contradicts"] = chance.into();
                verdict["result"] = if chance >= DOUBTFUL { "warning" } else { "fine" }.into();
                if chance >= DOUBTFUL {
                    warnings.push(format!(
                        "The summary of {} may contradict what the page now says. Read both and correct the one that is out of date.",
                        p.slug
                    ));
                }
            }
            Err(e) => {
                verdict["result"] = "not checked".into();
                verdict["error"] = e.into();
            }
        }
        stmts.push(stmt(
            "UPDATE wiki_log SET verdict = ? WHERE id = (SELECT max(id) FROM wiki_log WHERE scope = ? AND slug = ? AND seq IS ?)",
            vec![
                verdict.to_string().into(),
                p.scope.as_str().into(),
                p.slug.as_str().into(),
                seq.into(),
            ],
        ));
    }
    // The page is safe already, so a failure here must not look like a failed save.
    let _ = ctx.db.batch(stmts).await;
    Ok(warnings)
}
