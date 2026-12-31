//! What a creature does in its turn: it moves, rolls, and passes the turn on. The numbers come from
//! the pages, and what follows goes back to them.

use crate::dice::{Dice, Edge};
use crate::fight;
use crate::map;
use crate::place::{Table, position};
use crate::rules::{self, Effect, Part, Plan};
use crate::store::{self, Page};
use crate::tools::gap;
use crate::{Ctx, Db, Error, Result};
use serde_json::{Value, json};
use std::collections::HashMap;

struct Action {
    actor: Page,
    /// Moves made and spell slots spent, already settled before any roll.
    first: Vec<String>,
    /// Everyone affected, each with their own plan. A check or save affects nobody else.
    targets: Vec<(Option<Page>, Plan)>,
    apply: bool,
    area: bool,
}

/// Everything is worked out before the first die is rolled, so a mistake in one action rolls none.
pub async fn run<D: Db>(
    ctx: &Ctx<'_, D>,
    campaign: &str,
    seq: Option<i64>,
    actions: &[Value],
    next_turn: bool,
) -> Result<String> {
    if next_turn && store::load(ctx.db, campaign, fight::PAGE).await?.is_none() {
        return Err("no fight is going, so there is no turn to pass on; leave out \"next_turn\"".into());
    }
    let mut table = Table::new(campaign);
    let mut walked = HashMap::new();
    let mut planned = vec![];
    for (i, args) in actions.iter().enumerate() {
        let action = prepare(ctx, args, &mut table, &mut walked).await;
        planned.push(action.map_err(|e| Error(format!("action {}, so nothing was rolled: {}", i + 1, e.0)))?);
    }
    let mut out = vec![];
    for (i, action) in planned.iter().enumerate() {
        for line in action.first.iter().cloned().chain(resolve(action, &mut table)?) {
            out.push(if planned.len() > 1 {
                format!("{}. {line}", i + 1)
            } else {
                line
            });
        }
    }
    let changes = table.save(seq, "stats", &ctx.now);
    if !changes.is_empty() {
        ctx.db.batch(changes).await?;
    }
    if next_turn {
        out.push(format!("\n{}", fight::next(ctx, campaign, seq).await?));
    }
    Ok(out.join("\n"))
}

async fn prepare<D: Db>(
    ctx: &Ctx<'_, D>,
    args: &Value,
    table: &mut Table<'_>,
    walked: &mut HashMap<String, i32>,
) -> Result<Action> {
    let campaign = table.campaign;
    let actor = args["actor"].as_str().ok_or("\"actor\" is missing")?;
    let mut actor = table.find(ctx, actor).await?;
    let mut first = vec![];
    if let Some(to) = args["move_to"].as_str().filter(|s| !s.trim().is_empty()) {
        first = walk(ctx, &actor, to, table, walked).await?;
        actor = table.find(ctx, &actor.reference()).await?;
    } else if args["kind"] == "move" {
        return Err("\"move\" needs \"move_to\", a square such as C4".into());
    }
    if args["kind"] == "move" {
        return Ok(Action {
            actor,
            first,
            targets: vec![],
            apply: false,
            area: false,
        });
    }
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
            let target = table.find(ctx, name).await?;
            let mut args = args.clone();
            let mut note = None;
            let mut distance = args["distance"].as_i64().map(|d| d as i32);
            if let Some(seen) = look(ctx, table, &actor, &target).await? {
                distance = distance.or(Some(seen.feet));
                if args["cover"].is_null() && args["kind"] != "check" {
                    if let Some(p) = seen.blocked {
                        return Err(format!(
                            "on the map {}, {} is out of sight behind {}. Move first with \"move_to\", or pass \"cover\" if they can be hit",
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
    if let (Some(s), true) = (&spell, args["kind"] == "spell") {
        first.extend(cast(&actor, s, args["slot"].as_i64(), table)?);
    }
    Ok(Action {
        actor,
        first,
        targets,
        apply: !matches!(args["apply_damage"], Value::Bool(false)),
        area: spell.is_some_and(|s| s.stats["save"].is_string()),
    })
}

/// Move someone on the live map they are on, and say if it is further than they can go.
async fn walk<D: Db>(
    ctx: &Ctx<'_, D>,
    actor: &Page,
    to: &str,
    table: &mut Table<'_>,
    walked: &mut HashMap<String, i32>,
) -> Result<Vec<String>> {
    let Some((map, from)) = position(actor) else {
        return Err(format!(
            "{} is not on a live map; put them on one with edit_map, or leave out \"move_to\"",
            actor.slug
        )
        .into());
    };
    let map = map.to_string();
    let page = store::find(ctx.db, table.campaign, &map).await?;
    let mut grid = table.grid(ctx, &page).await?;
    let path = grid.walk(from.at, grid.check(to)?);
    let mut notes = vec![];
    table.put(&mut grid, &map, actor, to, None, &mut notes)?;
    let mut line = notes.pop().unwrap_or_default();
    let speed = &actor.stats["speed"];
    let speed = speed.as_i64().or_else(|| {
        let text = speed.as_str()?;
        text.split(|c: char| !c.is_ascii_digit())
            .find(|s| !s.is_empty())?
            .parse()
            .ok()
    });
    if let Some(feet) = path {
        let total = walked.entry(actor.slug.clone()).or_insert(0);
        *total += feet;
        line += &format!(", {feet} feet");
        match speed {
            Some(s) if i64::from(*total) > s => {
                line += &format!(
                    ". Too far: {total} feet with a speed of {s}. It needs the Dash action (guide:dash-action) or a nearer square"
                );
            }
            Some(s) => line += &format!(" of {s}"),
            None => {}
        }
    } else {
        line += ". There is no known way to walk there";
    }
    line += ".";
    let stuck = [
        "grappled",
        "restrained",
        "paralyzed",
        "petrified",
        "stunned",
        "unconscious",
    ];
    if let Some(c) = rules::conditions(&actor.stats)
        .iter()
        .find(|c| stuck.contains(&c.as_str()))
    {
        line += &format!(" They are {c}, which should stop them from moving.");
    }
    notes.insert(0, line);
    Ok(notes)
}

/// Spend the slot and take up concentration.
fn cast(actor: &Page, spell: &Page, slot: Option<i64>, table: &mut Table<'_>) -> Result<Vec<String>> {
    let level = spell.stats["level"].as_i64().unwrap_or(0);
    let slot = slot.unwrap_or(level);
    if slot != 0 && slot < level {
        return Err(format!("{} needs a slot of level {level} or higher", spell.title).into());
    }
    let mut out = vec![];
    if store::is_shared(&actor.scope) {
        return Ok(out);
    }
    if level > 0 && slot > 0 {
        let key = format!("slots_{slot}");
        match actor.stats["resources"][&key].as_i64() {
            Some(n) if n < 1 => {
                return Err(format!(
                    "{} has no level {slot} spell slots left. Pass \"slot\": 0 if this one is free, such as a ritual",
                    actor.title
                )
                .into());
            }
            Some(n) => {
                table.edit(actor).stats["resources"][&key] = (n - 1).into();
                out.push(format!("{} {key}: {n} -> {}.", actor.slug, n - 1));
            }
            None => out.push(format!(
                "No spell slot was spent: {} has no resources.{key} in the stats.",
                actor.slug
            )),
        }
    }
    let lasts = spell.stats["duration"].as_str().unwrap_or("");
    if lasts.starts_with("Concentration") {
        let page = table.edit(actor);
        let mut line = format!("{} concentrates on {}.", actor.title, spell.title);
        if let Some(old) = page.stats["concentration"].as_str() {
            line += &format!(" Their concentration on {old} ends, and so does that spell.");
        }
        page.stats["concentration"] = spell.title.as_str().into();
        out.push(line);
    }
    Ok(out)
}

struct Seen {
    map: String,
    feet: i32,
    blocked: Option<map::Point>,
    between: Vec<String>,
}

/// How the target looks from the actor, if both are on the same live map.
async fn look<D: Db>(ctx: &Ctx<'_, D>, table: &Table<'_>, actor: &Page, target: &Page) -> Result<Option<Seen>> {
    let (Some((map, a)), Some((other, b))) = (position(actor), position(target)) else {
        return Ok(None);
    };
    if map != other {
        return Ok(None);
    }
    let Some(page) = store::load(ctx.db, table.campaign, map).await? else {
        return Ok(None);
    };
    let grid = table.grid(ctx, &page).await?;
    let (feet, x, y) = gap(&grid, a.at, b.at);
    Ok(Some(Seen {
        feet,
        blocked: grid.blocker(x, y),
        between: grid.between(x, y),
        map: page.slug,
    }))
}

fn resolve(action: &Action, table: &mut Table<'_>) -> Result<Vec<String>> {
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
                    hurt(t, total.into(), table)
                };
            }
        }
        if let (false, Some((part, name))) = (lands, &plan.on_miss)
            && part.effect != Effect::Immune
        {
            let (mut value, _) = roll_damage(std::slice::from_ref(part), false)?.swap_remove(0);
            match part.effect {
                Effect::Resistant => value /= 2,
                Effect::Vulnerable => value *= 2,
                _ => {}
            }
            line += &format!(" {name}: {value} {} damage even so.", part.kind);
            if let (Some(t), true) = (target, action.apply) {
                line += &hurt(t, value.into(), table);
            }
        }
        if let (Some(dice), Some(t)) = (&plan.heal, target) {
            let rolled = dice.roll(Edge::None)?;
            let faces: Vec<String> = rolled.dice.iter().map(|d| d.1.to_string()).collect();
            line += &format!(" Healing: {} from {dice}: {}.", rolled.total, faces.join(", "));
            if action.apply {
                line += &heal(t, rolled.total.into(), table);
            }
        }
        if let (Some(condition), Some(t), true) = (&plan.condition, target, lands && action.apply) {
            line += &suffer(t, condition, table);
        }
        let standing = match target {
            Some(t) => table.latest(t.clone()).stats["hp"].as_i64() != Some(0),
            None => true,
        };
        for (after, text) in &plan.reminders {
            let due = match after.as_str() {
                "hit" => lands && standing && !plan.damage.is_empty(),
                "miss" => !lands,
                _ => true,
            };
            if due {
                line += &format!(" Remember {text}");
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
    let dice = Dice {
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
            let mut total = rolled.total;
            let mut faces = vec![];
            for (_, face) in &rolled.dice {
                if *face < p.lowest {
                    total += (p.lowest - face) as i32;
                    faces.push(format!("{face} as {}", p.lowest));
                } else {
                    faces.push(face.to_string());
                }
            }
            Ok((total.max(0), format!("{dice}: {}", faces.join(", "))))
        })
        .collect()
}

const SHARED: &str = " Not applied: the target is a page of a shared book. Bring it in with copy_page.";

/// Take damage off temporary hit points, then hit points, and say what follows from it.
fn hurt(target: &Page, damage: i64, table: &mut Table<'_>) -> String {
    if store::is_shared(&target.scope) {
        return SHARED.into();
    }
    let page = table.edit(target);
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
    if now == 0 && hp > 0 {
        // Such as a zombie's Undead Fortitude.
        for t in rules::traits(&page.stats) {
            if t.note.to_lowercase().contains("0 hit points") {
                out += &format!(" Remember {}", t.text());
            }
        }
    }
    let held = page.stats["concentration"].as_str().map(str::to_string);
    let listed = rules::conditions(&page.stats)
        .iter()
        .any(|c| c.starts_with("concentrat"));
    if damage > 0 && (held.is_some() || listed) {
        if now == 0 {
            page.stats["concentration"] = Value::Null;
            out += &format!(" Concentration on {} ends.", held.as_deref().unwrap_or("their spell"));
        } else {
            let dc = (damage / 2).clamp(10, 30);
            out += &format!(
                " Concentration{}: Constitution save, DC {dc}.",
                held.map_or(String::new(), |s| format!(" on {s}"))
            );
        }
    }
    out
}

/// Give hit points back, up to the maximum.
fn heal(target: &Page, amount: i64, table: &mut Table<'_>) -> String {
    if store::is_shared(&target.scope) {
        return SHARED.into();
    }
    let page = table.edit(target);
    let Some(hp) = page.stats["hp"].as_i64() else {
        return format!(" Not applied: {} has no \"hp\" in its stats.", target.slug);
    };
    let max = page.stats["max_hp"].as_i64().unwrap_or(i64::MAX).max(hp);
    let now = (hp + amount.max(0)).min(max);
    page.stats["hp"] = now.into();
    let mut out = format!(" {} hp: {hp} -> {now}, saved.", target.slug);
    if hp <= 0 && now > 0 {
        if let Some(list) = page.stats["conditions"].as_array_mut() {
            list.retain(|c| c.as_str().is_none_or(|c| !c.eq_ignore_ascii_case("unconscious")));
        }
        out += " They are awake again.";
    }
    out
}

fn suffer(target: &Page, condition: &str, table: &mut Table<'_>) -> String {
    if store::is_shared(&target.scope) {
        return SHARED.into();
    }
    let page = table.edit(target);
    if !rules::conditions(&page.stats).iter().any(|c| c == condition) {
        match page.stats["conditions"].as_array_mut() {
            Some(list) => list.push(condition.into()),
            None => page.stats["conditions"] = json!([condition]),
        }
    }
    format!(" {} is {condition}, saved.", target.slug)
}
