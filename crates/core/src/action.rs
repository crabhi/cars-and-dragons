//! What a creature does in its turn: it moves, rolls, and passes the turn on. The numbers come from
//! the pages, and what follows goes back to them.

use crate::dice::{Dice, Edge};
use crate::fight;
use crate::map;
use crate::place::{Table, position};
use crate::rules::{self, Effect, Part, Plan, Trait};
use crate::store::{self, Page};
use crate::text::fold;
use crate::tools::{change_stats, gap};
use crate::{Ctx, Db, Error, Result};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

struct Action {
    actor: Page,
    /// Moves made and spell slots spent, already settled before any roll.
    first: Vec<String>,
    /// Everyone affected, each with their own plan. A check or save affects nobody else.
    targets: Vec<(Option<Page>, Plan)>,
    apply: bool,
    area: bool,
    /// The one who acts rolls the save themselves, so success is good for them.
    own_save: bool,
}

/// What follows from a roll for one of those affected.
struct Outcome {
    page: Page,
    works: bool,
}

/// A turn of the game, with everyone as they are after what came before.
struct Play<'a> {
    table: Table<'a>,
    /// Feet each has walked this turn.
    walked: HashMap<String, i32>,
}

/// Play the actions in order. All are tried out first without dice, so a mistake in one rolls none.
pub async fn run<D: Db>(ctx: &Ctx<'_, D>, campaign: &str, seq: Option<i64>, given: &[Value]) -> Result<String> {
    let mut actions = vec![];
    for (i, a) in given.iter().enumerate() {
        let times = a["times"].as_i64().unwrap_or(1).clamp(1, 10);
        for n in 1..=times {
            let mut a = a.clone();
            if n > 1 {
                // Moving and paying for it happens once.
                a["move_to"] = Value::Null;
                a["changes"] = Value::Null;
            }
            if n < times {
                a["next_turn"] = false.into();
            }
            actions.push((i + 1, a));
        }
    }
    if actions.iter().any(|(_, a)| ends(a)) && store::load(ctx.db, campaign, fight::PAGE).await?.is_none() {
        return Err("no fight is going, so there is no turn to pass on; leave out \"next_turn\"".into());
    }
    let start = || Play {
        table: Table::new(campaign),
        walked: HashMap::new(),
    };
    let mut trial = start();
    for (i, args) in &actions {
        attempt(ctx, args, &mut trial)
            .await
            .map_err(|e| Error(format!("action {i}, so nothing was rolled: {}", e.0)))?;
        if ends(args) {
            trial.walked.clear();
        }
    }

    let mut play = start();
    let mut out = vec![];
    let mut down: HashSet<String> = HashSet::new();
    let last = actions.iter().rposition(|(_, a)| ends(a));
    for (at, (i, args)) in actions.iter().enumerate() {
        let fallen = fallen(ctx, args, &play, &down).await?;
        let (lines, ask) = match &fallen {
            Some((line, _)) => (vec![line.clone()], None),
            None => perform(ctx, args, &mut play, &mut down)
                .await
                // Something rolled before has changed the situation.
                .unwrap_or_else(|e| (vec![format!("Not done: {}.", e.0.trim_end_matches('.'))], None)),
        };
        for line in lines {
            let line = if given.len() > 1 { format!("{i}. {line}") } else { line };
            // An attack that would be repeated says only once that there is no need.
            if fallen.is_none() || out.last() != Some(&line) {
                out.push(line);
            }
        }
        if let Some(ask) = ask {
            save(ctx, &play.table, seq).await?;
            let mut left: Vec<String> = actions[at + 1..].iter().map(|(i, _)| i.to_string()).collect();
            left.dedup();
            out.push(format!("\nStopped after this hit, in the middle of the turn. {ask}"));
            if !left.is_empty() {
                out.push(format!(
                    "Not done yet, so send again what still applies: action {}.",
                    left.join(", ")
                ));
            }
            return Ok(out.join("\n"));
        }
        if ends(args) {
            save(ctx, &play.table, seq).await?;
            play = start();
            // The turn of someone who fell is passed over already, so it must not end another one's.
            let only = fallen.and_then(|(_, actor)| actor);
            let next = fight::next(ctx, campaign, seq, only.as_deref(), last == Some(at)).await?;
            out.push(if last == Some(at) { format!("\n{next}") } else { next });
        }
    }
    save(ctx, &play.table, seq).await?;
    out.push(NOW_TELL.into());
    Ok(out.join("\n"))
}

/// Whether an action ends the turn.
fn ends(args: &Value) -> bool {
    args["next_turn"] == true || args["next_turn"] == "true"
}

/// Otherwise agents save the story of it first, while the players wait.
const NOW_TELL: &str = "\nUnless a creature still has to act, tell the players now and end with the question to them. Save the story of it in the next turn without a roll.";

async fn save<D: Db>(ctx: &Ctx<'_, D>, table: &Table<'_>, seq: Option<i64>) -> Result<()> {
    let changes = table.save(seq, "stats", &ctx.now);
    if !changes.is_empty() {
        ctx.db.batch(changes).await?;
    }
    Ok(())
}

/// Check an action without rolling, as if everything in it worked.
async fn attempt<D: Db>(ctx: &Ctx<'_, D>, args: &Value, play: &mut Play<'_>) -> Result<()> {
    let action = prepare(ctx, args, play).await?;
    let all = |works| {
        let pages = action
            .targets
            .iter()
            .map(|(t, _)| t.clone().unwrap_or(action.actor.clone()));
        pages.map(|page| Outcome { page, works }).collect::<Vec<_>>()
    };
    let mut failed = play.table.clone();
    follow(ctx, args, &all(false), &mut failed).await?;
    follow(ctx, args, &all(true), &mut play.table).await?;
    Ok(())
}

/// Whether the actor or the only target fell earlier in the same call, and if it was the actor, who it is.
/// Others at 0 hit points may have their reasons to act or to be attacked.
async fn fallen<D: Db>(
    ctx: &Ctx<'_, D>,
    args: &Value,
    play: &Play<'_>,
    down: &HashSet<String>,
) -> Result<Option<(String, Option<String>)>> {
    if down.is_empty() {
        return Ok(None);
    }
    for (key, what) in [("actor", "does nothing"), ("target", "is not attacked again")] {
        if key == "target" && args["kind"] != "attack" {
            continue;
        }
        if let Some(name) = args[key].as_str() {
            let page = play.table.find(ctx, name).await?;
            if down.contains(&page.slug) {
                let actor = (key == "actor").then(|| page.slug.clone());
                return Ok(Some((format!("{} is down and {what}.", page.title), actor)));
            }
        }
    }
    Ok(None)
}

async fn perform<D: Db>(
    ctx: &Ctx<'_, D>,
    args: &Value,
    play: &mut Play<'_>,
    down: &mut HashSet<String>,
) -> Result<(Vec<String>, Option<String>)> {
    let action = prepare(ctx, args, play).await?;
    let (mut lines, outcomes, choices) = resolve(&action, args["damage_twice"] == true, &mut play.table)?;
    lines.splice(0..0, action.first.iter().cloned());
    match follow(ctx, args, &outcomes, &mut play.table).await {
        Ok(more) => lines.extend(more),
        Err(e) => lines.push(format!("Not saved: {}.", e.0)),
    }
    for page in play.table.changed() {
        if page.stats["hp"].as_i64() == Some(0) {
            down.insert(page.slug.clone());
        } else {
            down.remove(&page.slug);
        }
    }
    let used = args["use"].as_str().unwrap_or("");
    if outcomes.is_empty() || outcomes.iter().any(|o| o.works) {
        learnt(&action.actor, used, &mut play.table);
    }
    let ask = !choices.is_empty() && action.actor.kind == "character" && fold(used) != "none";
    Ok((lines, ask.then(|| question(&action.actor, &choices))))
}

/// The player has used a trait, so they know it and need no question about it any more.
fn learnt(actor: &Page, used: &str, table: &mut Table<'_>) {
    let asks = |t: &Value| t["ask"] == true && t["name"].as_str().is_some_and(|n| fold(n) == fold(used));
    let has = |p: &Page| p.stats["traits"].as_array().is_some_and(|l| l.iter().any(asks));
    if !has(&table.latest(actor.clone())) {
        return;
    }
    for t in table.edit(actor).stats["traits"].as_array_mut().into_iter().flatten() {
        if asks(t) {
            t["ask"] = false.into();
        }
    }
}

fn question(actor: &Page, choices: &[Trait]) -> String {
    let (who, name) = (&actor.title, &choices[0].name);
    let all: Vec<String> = choices.iter().map(Trait::text).collect();
    format!(
        "The player of {who} may not know that they can choose: {}\nTell them about the hit and ask. If they want it, call roll_action with kind other, \"use\": \"{name}\", and in \"changes\" what it costs and does, such as {{\"page\": the target, \"add\": {{\"hp\": \"-2d8\"}}}}, with twice the dice after a critical hit. Nobody is asked again once they have used it. If they do not want it, go on with the turn.",
        all.join("; ")
    )
}

/// Save what the DM said follows from success or failure.
async fn follow<D: Db>(
    ctx: &Ctx<'_, D>,
    args: &Value,
    outcomes: &[Outcome],
    table: &mut Table<'_>,
) -> Result<Vec<String>> {
    let mut out = vec![];
    for (key, works) in [("if_works", true), ("if_fails", false)] {
        let those: Vec<&Page> = outcomes.iter().filter(|o| o.works == works).map(|o| &o.page).collect();
        for change in args[key].as_array().into_iter().flatten() {
            if change["page"].is_string() {
                if !those.is_empty() {
                    out.push(alter(ctx, change, None, table).await?);
                }
                continue;
            }
            for page in &those {
                out.push(alter(ctx, change, Some(page), table).await?);
            }
        }
    }
    Ok(out)
}

async fn alter<D: Db>(
    ctx: &Ctx<'_, D>,
    change: &Value,
    default: Option<&Page>,
    table: &mut Table<'_>,
) -> Result<String> {
    let page = match (change["page"].as_str(), default) {
        (Some(name), _) => table.find(ctx, name).await?,
        (None, Some(p)) => table.latest(p.clone()),
        (None, None) => return Err("a change needs a \"page\"".into()),
    };
    if store::is_shared(&page.scope) {
        return Err(format!(
            "{} is in a shared book; bring it in with copy_page first",
            page.reference()
        )
        .into());
    }
    let mut done = change_stats(&mut table.edit(&page).stats, change)?;
    if let Some(to) = change["move_to"].as_str().filter(|t| !t.is_empty()) {
        let page = table.latest(page.clone());
        let Some((map, _)) = position(&page) else {
            return Err(format!("{} is not on a live map, so it cannot be moved", page.slug).into());
        };
        let map = map.to_string();
        let mut grid = table
            .grid(ctx, &store::find(ctx.db, table.campaign, &map).await?)
            .await?;
        table.put(&mut grid, &map, &page, to, None, &mut done)?;
    }
    if done.is_empty() {
        return Err("a change needs \"set\", \"add\", \"remove\" or \"move_to\"".into());
    }
    Ok(format!("{}: {}, saved.", page.title, done.join("; ")))
}

async fn prepare<D: Db>(ctx: &Ctx<'_, D>, args: &Value, play: &mut Play<'_>) -> Result<Action> {
    let Play { table, walked } = play;
    let campaign = table.campaign;
    let everyone: Vec<&str> = match &args["actor"] {
        Value::Array(list) => list.iter().filter_map(Value::as_str).collect(),
        one => one.as_str().into_iter().collect(),
    };
    let mut actor = match everyone[..] {
        [] => return Err("\"actor\" is missing".into()),
        [_, _, ..] if args["kind"] != "save" && args["kind"] != "check" => {
            return Err("several actors can only share a save or a check; give each its own action".into());
        }
        [name, ..] => table.find(ctx, name).await?,
    };
    let mut first = vec![];
    for change in args["changes"].as_array().into_iter().flatten() {
        first.push(alter(ctx, change, Some(&actor), table).await?);
        actor = table.latest(actor);
    }
    if let Some(to) = args["move_to"].as_str().filter(|s| !s.trim().is_empty()) {
        first = walk(ctx, &actor, to, table, walked).await?;
        actor = table.find(ctx, &actor.reference()).await?;
    } else if args["kind"] == "move" {
        return Err("\"move\" needs \"move_to\", a square such as C4".into());
    }
    if let Some(used) = args["use"].as_str().filter(|u| !u.is_empty() && fold(u) != "none") {
        let names: Vec<&str> = actor.stats["traits"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|t| t["name"].as_str().or(t.as_str()))
            .collect();
        if !names.iter().any(|n| fold(n) == fold(used)) {
            return Err(format!("{} has no trait \"{used}\"; it has {}", actor.slug, names.join(", ")).into());
        }
    }
    if args["kind"] == "other" && first.is_empty() && !ends(args) {
        return Err("\"other\" needs \"changes\", what it costs or brings".into());
    }
    if args["kind"] == "move" || args["kind"] == "other" {
        return Ok(Action {
            actor,
            first,
            targets: vec![],
            apply: false,
            area: false,
            own_save: false,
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
    if let Some("check" | "save") = args["kind"].as_str() {
        for name in everyone {
            let who = table.find(ctx, name).await?;
            let plan = rules::plan(&rules::Input {
                actor: &who.stats,
                target: None,
                spell: None,
                distance: None,
                args,
            })?;
            targets.push((Some(who), plan));
        }
    } else if names.is_empty() {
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
        apply: !matches!(args["apply_damage"], Value::Bool(false)),
        area: targets.iter().all(|(_, plan)| plan.target_saves),
        own_save: matches!(args["kind"].as_str(), Some("check" | "save")),
        targets,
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

fn resolve(action: &Action, twice: bool, table: &mut Table<'_>) -> Result<(Vec<String>, Vec<Outcome>, Vec<Trait>)> {
    let mut out = vec![];
    let mut outcomes = vec![];
    let mut choices: Vec<Trait> = vec![];
    let roll_damage = |parts: &[Part], critical: bool| {
        let first = roll_damage(parts, critical)?;
        if !twice {
            return Ok::<_, Error>(first);
        }
        let second = crate::action::roll_damage(parts, critical)?;
        let sum = |all: &[(i32, String)]| all.iter().map(|r| r.0).sum::<i32>();
        let (mut best, other) = if sum(&second) > sum(&first) {
            (second, first)
        } else {
            (first, second)
        };
        if let Some(part) = best.last_mut() {
            part.1 += &format!("; the better of two rolls, the other made {}", sum(&other));
        }
        Ok(best)
    };
    // Everyone in an area takes the same damage roll.
    let shared = match action.targets.first() {
        Some((_, plan)) if action.area && action.targets.len() > 1 => Some(roll_damage(&plan.damage, false)?),
        _ => None,
    };
    for (target, plan) in &action.targets {
        let mut line = match target {
            Some(t) if action.own_save => format!("{}: {}", t.title, plan.label),
            Some(t) if plan.target_saves => format!("{} against {}: {}", t.title, action.actor.title, plan.label),
            Some(t) => format!("{} against {}: {}", action.actor.title, t.title, plan.label),
            None => format!("{}: {}", action.actor.title, plan.label),
        };
        let (success, critical, rolled) = roll_d20(plan)?;
        line += &rolled;
        let digits = rolled.trim_start_matches([',', ':', ' ']);
        let natural = digits.split(|c: char| !c.is_ascii_digit()).next().unwrap_or_default();
        let lands = success != plan.target_saves || plan.needed.is_none();
        outcomes.push(Outcome {
            page: target.clone().unwrap_or(action.actor.clone()),
            works: if action.own_save { success } else { lands },
        });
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
        for t in &plan.reminders {
            let after = t.after.as_deref().unwrap_or_default();
            let due = match after {
                "hit" => lands && standing && !plan.damage.is_empty(),
                "miss" => !lands,
                // A number on the d20.
                n if n.parse::<u32>().is_ok() => plan.needed.is_some() && natural == after,
                _ => true,
            };
            if due && t.ask && after == "hit" {
                if !choices.contains(t) {
                    choices.push(t.clone());
                }
            } else if due {
                line += &format!(" Remember {}", t.text());
            }
        }
        if !plan.notes.is_empty() {
            line += &format!(" [{}]", plan.notes.join("; "));
        }
        out.push(line);
    }
    Ok((out, outcomes, choices))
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
    if damage > 0 && now > 0 {
        // A reaction that softens the blow is the player's choice, so the damage stands until they make it.
        for t in rules::traits(&page.stats) {
            if t.after.as_deref() == Some("hurt") {
                out += &format!(
                    " {} could use {} If so, give the hit points back in \"changes\" of the next action, dice included.",
                    target.title,
                    t.text()
                );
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
