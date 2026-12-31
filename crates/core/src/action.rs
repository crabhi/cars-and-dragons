//! Rolls for what a creature does: the numbers come from the pages, and damage goes back to them.

use crate::dice::Edge;
use crate::map::{self, Grid};
use crate::rules::{self, Effect, Part, Plan};
use crate::store::{self, Page};
use crate::tools::gap;
use crate::{Ctx, Db, Error, Result, stmt};
use serde_json::Value;
use std::collections::BTreeMap;

struct Action {
    actor: Page,
    /// Everyone affected, each with their own plan. A check or save affects nobody else.
    targets: Vec<(Option<Page>, Plan)>,
    apply: bool,
    area: bool,
}

/// Everything is worked out before the first die is rolled, so a mistake in one action rolls none.
pub async fn run<D: Db>(ctx: &Ctx<'_, D>, campaign: &str, seq: Option<i64>, actions: &[Value]) -> Result<String> {
    let mut planned = vec![];
    for (i, args) in actions.iter().enumerate() {
        let action = prepare(ctx, campaign, args).await;
        planned.push(action.map_err(|e| Error(format!("action {}, so nothing was rolled: {}", i + 1, e.0)))?);
    }
    let mut hurt: BTreeMap<String, (Page, Page)> = BTreeMap::new();
    let mut out = vec![];
    for (i, action) in planned.iter().enumerate() {
        for line in resolve(action, &mut hurt)? {
            out.push(if planned.len() > 1 {
                format!("{}. {line}", i + 1)
            } else {
                line
            });
        }
    }
    let changes = hurt
        .values()
        .flat_map(|(before, now)| store::save(now, Some(before), seq, "stats", "play", &ctx.now))
        .collect::<Vec<_>>();
    if !changes.is_empty() {
        ctx.db.batch(changes).await?;
    }
    Ok(out.join("\n"))
}

async fn prepare<D: Db>(ctx: &Ctx<'_, D>, campaign: &str, args: &Value) -> Result<Action> {
    let actor = args["actor"].as_str().ok_or("\"actor\" is missing")?;
    let actor = store::find(ctx.db, campaign, actor).await?;
    let spell = match args["spell"].as_str().filter(|s| !s.is_empty()) {
        Some(s) if s.contains(':') => Some(store::find(ctx.db, campaign, s).await?),
        Some(s) => Some(store::find(ctx.db, campaign, &format!("guide:{s}")).await?),
        None => None,
    };
    let names: Vec<&str> = match &args["target"] {
        Value::String(s) if !s.is_empty() => vec![s],
        Value::Array(list) => list.iter().filter_map(Value::as_str).collect(),
        _ => vec![],
    };
    let mut targets = vec![];
    let input = |target: Option<&Page>, distance, args: &Value| {
        rules::plan(&rules::Input {
            actor: &actor.stats,
            target: target.map(|t| &t.stats),
            spell: spell.as_ref().map(|s| &s.stats),
            distance,
            args,
        })
    };
    if names.is_empty() || matches!(args["kind"].as_str(), Some("check" | "save")) {
        targets.push((None, input(None, None, args)?));
    } else {
        for name in names {
            let target = store::find(ctx.db, campaign, name).await?;
            let mut args = args.clone();
            let mut note = None;
            let mut distance = args["distance"].as_i64().map(|d| d as i32);
            if let Some(seen) = look(ctx, campaign, &actor, &target).await? {
                distance = distance.or(Some(seen.feet));
                if args["cover"].is_null() && args["kind"] != "check" {
                    if let Some(p) = seen.blocked {
                        return Err(format!(
                            "on the map {}, {} is out of sight behind {}. Move first, or pass \"cover\" if they can be hit",
                            seen.map, target.slug, map::name(p)
                        )
                        .into());
                    }
                    // Between neighbours nothing is in the way; further off, low things give half cover.
                    if !seen.between.is_empty() {
                        args["cover"] = "half".into();
                        note = Some(format!(
                            "half cover from {}; pass cover: none if it does not count",
                            seen.between.join(", ")
                        ));
                    }
                }
            }
            let mut plan = input(Some(&target), distance, &args)?;
            if plan.attack {
                plan.notes.extend(note);
            }
            targets.push((Some(target), plan));
        }
    }
    Ok(Action {
        actor,
        targets,
        apply: !matches!(args["apply_damage"], Value::Bool(false)),
        area: spell.is_some_and(|s| s.stats["save"].is_string()),
    })
}

struct Seen {
    map: String,
    feet: i32,
    blocked: Option<map::Point>,
    between: Vec<String>,
}

/// How the target looks from the actor on the latest live map that has both.
async fn look<D: Db>(ctx: &Ctx<'_, D>, campaign: &str, actor: &Page, target: &Page) -> Result<Option<Seen>> {
    let maps = ctx
        .db
        .query(stmt(
            "SELECT * FROM pages WHERE scope = ? AND deleted = 0 AND json_extract(stats, '$.map') IS NOT NULL ORDER BY updated DESC",
            vec![campaign.into()],
        ))
        .await?;
    for page in maps.iter().map(Page::from_row) {
        let Ok(grid) = Grid::from_json(&page.stats["map"]) else {
            continue;
        };
        if let (Some(a), Some(b)) = (grid.find(&actor.reference()), grid.find(&target.reference())) {
            let (feet, x, y) = gap(&grid, a.at, b.at);
            return Ok(Some(Seen {
                feet,
                blocked: grid.blocker(x, y),
                between: grid.between(x, y),
                map: page.slug,
            }));
        }
    }
    Ok(None)
}

fn resolve(action: &Action, hurt: &mut BTreeMap<String, (Page, Page)>) -> Result<Vec<String>> {
    let mut out = vec![];
    // Everyone in an area takes the same damage roll.
    let shared = match action.targets.first() {
        Some((_, plan)) if action.area && action.targets.len() > 1 => Some(roll_damage(&plan.damage, false)?),
        _ => None,
    };
    for (target, plan) in &action.targets {
        let mut line = match target {
            Some(t) if plan.target_saves => format!("{} against {}: {}", t.title, action.actor.title, plan.label),
            Some(t) => format!("{} against {}: {}", action.actor.title, t.title, plan.label),
            None => format!("{}: {}", action.actor.title, plan.label),
        };
        let (success, critical, rolled) = roll_d20(plan)?;
        line += &rolled;
        let lands = success != plan.target_saves || plan.needed.is_none();
        if (lands || plan.half_on_save) && !plan.damage.is_empty() {
            let rolled = match &shared {
                Some(r) => r.clone(),
                None => roll_damage(&plan.damage, critical)?,
            };
            let mut total = 0;
            let mut parts = vec![];
            for (part, (value, dice)) in plan.damage.iter().zip(rolled) {
                let mut value = if lands { value } else { value / 2 };
                let effect = match part.effect {
                    Effect::Full => "",
                    Effect::Immune => {
                        value = 0;
                        " (immune)"
                    }
                    Effect::Resistant => {
                        value /= 2;
                        " (resistant, halved)"
                    }
                    Effect::Vulnerable => {
                        value *= 2;
                        " (vulnerable, doubled)"
                    }
                };
                total += value;
                parts.push(format!("{value} {}{effect} from {dice}", part.kind));
            }
            line += &format!(
                " Damage{}: {total} ({}).",
                if lands { "" } else { ", half" },
                parts.join("; ")
            );
            if let Some(t) = target {
                line += &if !action.apply {
                    format!(" Not applied to {}.", t.slug)
                } else {
                    apply(t, total.into(), hurt)
                };
            }
        }
        if !plan.notes.is_empty() {
            line += &format!(" [{}]", plan.notes.join("; "));
        }
        out.push(line);
    }
    Ok(out)
}

/// Whether the roll succeeded, whether it was critical, and the roll in words.
fn roll_d20(plan: &Plan) -> Result<(bool, bool, String)> {
    let Some(needed) = plan.needed else {
        return Ok((true, false, ".".into()));
    };
    if plan.always_fails {
        return Ok((false, false, ": failure.".into()));
    }
    let dice = crate::dice::Dice {
        groups: vec![(1, 20)],
        bonus: plan.bonus as i32,
    };
    let rolled = dice.roll(plan.edge)?;
    let natural = rolled.total - plan.bonus as i32;
    let mut success = i64::from(rolled.total) >= needed;
    let mut critical = false;
    if plan.attack {
        success = natural == 20 || (natural != 1 && success);
        critical = success && (natural == 20 || plan.always_critical);
    }
    let dropped = match rolled.dropped {
        Some(d) if plan.edge != Edge::None => format!(" ({}, dropped {d})", plan.edge.name()),
        _ => String::new(),
    };
    let verdict = match (plan.attack, success, critical) {
        (true, true, true) => "CRITICAL HIT",
        (true, true, false) => "hit",
        (true, false, _) => "miss",
        (false, true, _) => "success",
        (false, false, _) => "failure",
    };
    let text = format!(
        ", {natural}{:+}{dropped} = {} against {} {needed}: {verdict}.",
        plan.bonus,
        rolled.total,
        if plan.attack { "AC" } else { "DC" }
    );
    Ok((success, critical, text))
}

fn roll_damage(parts: &[Part], critical: bool) -> Result<Vec<(i32, String)>> {
    parts
        .iter()
        .map(|p| {
            let dice = if critical { p.dice.doubled() } else { p.dice.clone() };
            let rolled = dice.roll(Edge::None)?;
            let faces: Vec<String> = rolled.dice.iter().map(|d| d.1.to_string()).collect();
            Ok((rolled.total.max(0), format!("{dice}: {}", faces.join(", "))))
        })
        .collect()
}

/// Take damage off temporary hit points, then hit points, and say what follows from it.
fn apply(target: &Page, damage: i64, hurt: &mut BTreeMap<String, (Page, Page)>) -> String {
    if store::is_shared(&target.scope) {
        return " Not applied: the target is a page of a shared book. Bring it in with copy_page.".into();
    }
    let page = &mut hurt
        .entry(target.slug.clone())
        .or_insert_with(|| (target.clone(), target.clone()))
        .1;
    let Some(hp) = page.stats["hp"].as_i64() else {
        return format!(" Not applied: {} has no \"hp\" in its stats.", target.slug);
    };
    let spare = page.stats["temp_hp"].as_i64().unwrap_or(0).max(0);
    let mut out = String::new();
    if spare > 0 {
        let left = (spare - damage).max(0);
        page.stats["temp_hp"] = left.into();
        out += &format!(" {} temp_hp: {spare} -> {left}.", target.slug);
    }
    let now = if damage > spare {
        (hp - (damage - spare)).max(0).min(hp)
    } else {
        hp
    };
    page.stats["hp"] = now.into();
    out += &format!(" {} hp: {hp} -> {now}, saved.", target.slug);
    if now == 0 && target.kind == "character" {
        out += if hp > 0 {
            " They fall unconscious (guide:death-saving-throw)."
        } else {
            " Damage at 0 hit points is a failed death saving throw, two if critical."
        };
    }
    if damage > 0
        && rules::conditions(&page.stats)
            .iter()
            .any(|c| c.starts_with("concentrat"))
    {
        out += &format!(" Concentration: Constitution save, DC {}.", (damage / 2).clamp(10, 30));
    }
    out
}
