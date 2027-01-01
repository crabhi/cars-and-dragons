//! The deterministic half of the rules: what to roll, against what, and why.
//! Nothing here rolls dice or changes state.

use crate::dice::{Dice, Edge};
use crate::text::fold;
use crate::{Error, Result};
use serde_json::{Value, json};

const SKILLS: &[(&str, &str)] = &[
    ("acrobatics", "dex"),
    ("animal handling", "wis"),
    ("arcana", "int"),
    ("athletics", "str"),
    ("deception", "cha"),
    ("history", "int"),
    ("insight", "wis"),
    ("intimidation", "cha"),
    ("investigation", "int"),
    ("medicine", "wis"),
    ("nature", "int"),
    ("perception", "wis"),
    ("performance", "cha"),
    ("persuasion", "cha"),
    ("religion", "int"),
    ("sleight of hand", "dex"),
    ("stealth", "dex"),
    ("survival", "wis"),
];
const ABILITIES: &[&str] = &["str", "dex", "con", "int", "wis", "cha"];

/// Stats of everyone involved, and what the DM said about the action.
pub struct Input<'a> {
    pub actor: &'a Value,
    pub target: Option<&'a Value>,
    pub spell: Option<&'a Value>,
    /// Feet between actor and target, if known.
    pub distance: Option<i32>,
    pub args: &'a Value,
}

/// What will be rolled and what it means.
#[derive(Debug, Default)]
pub struct Plan {
    pub label: String,
    pub bonus: i64,
    pub edge: Edge,
    /// The total that succeeds. Without it nothing is rolled to succeed, as with Magic Missile.
    pub needed: Option<i64>,
    /// An attack roll, where a natural 1 misses and a natural 20 is a critical hit.
    pub attack: bool,
    /// The target rolls to resist, so success is good for the target.
    pub target_saves: bool,
    pub always_critical: bool,
    pub always_fails: bool,
    pub half_on_save: bool,
    pub damage: Vec<Part>,
    /// Damage even if the attack misses, and the trait it comes from.
    pub on_miss: Option<(Part, String)>,
    /// Hit points the target regains.
    pub heal: Option<Dice>,
    /// What a target that fails its save suffers.
    pub condition: Option<String>,
    /// A ranged attack, or one made from out of reach.
    pub ranged: bool,
    /// Traits to bring up after the roll.
    pub reminders: Vec<Trait>,
    /// Where the numbers come from, and what was left out.
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub dice: Dice,
    pub kind: String,
    pub effect: Effect,
    /// Dice that show less count as this.
    pub lowest: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Effect {
    Full,
    Immune,
    Resistant,
    Vulnerable,
}

fn ability_key(text: &str) -> Result<&'static str> {
    let short: String = fold(text).chars().take(3).collect();
    ABILITIES.iter().find(|a| **a == short).copied().ok_or_else(|| {
        Error(format!(
            "unknown ability \"{text}\"; use one of {}",
            ABILITIES.join(", ")
        ))
    })
}

/// Accepts `{"score": 16, "mod": 3, "save": 5}` or a plain score.
pub fn ability(stats: &Value, key: &str, save: bool) -> Option<i64> {
    let a = &stats["abilities"][key];
    let from_score = |s: i64| (s - 10).div_euclid(2);
    let modifier = a["mod"]
        .as_i64()
        .or_else(|| a["score"].as_i64().map(from_score))
        .or_else(|| a.as_i64().map(from_score));
    if save {
        a["save"].as_i64().or(modifier)
    } else {
        modifier
    }
}

/// Accepts `{"stealth": 6}` or the stat block text `Stealth +6, Perception +2`.
fn skill(stats: &Value, wanted: &str) -> Option<i64> {
    let skills = &stats["skills"];
    if let Some(map) = skills.as_object() {
        return map
            .iter()
            .find(|(k, _)| fold(k).replace('_', " ") == wanted)
            .and_then(|(_, v)| v.as_i64());
    }
    skills.as_str()?.split(',').find_map(|part| {
        let (name, bonus) = part.trim().rsplit_once(' ')?;
        (fold(name) == wanted).then(|| bonus.replace('−', "-").replace('+', "").parse().ok())?
    })
}

fn listed(stats: &Value, field: &str, wanted: &str) -> bool {
    match &stats[field] {
        Value::String(s) => fold(s).contains(wanted),
        Value::Array(items) => items.iter().filter_map(Value::as_str).any(|s| fold(s) == wanted),
        _ => false,
    }
}

pub fn conditions(stats: &Value) -> Vec<String> {
    match &stats["conditions"] {
        Value::Array(items) => items.iter().filter_map(Value::as_str).map(fold).collect(),
        Value::String(s) => s.split(',').map(|c| fold(c.trim())).filter(|c| !c.is_empty()).collect(),
        _ => vec![],
    }
}

pub fn plan(input: &Input) -> Result<Plan> {
    if let Some(c) = conditions(input.actor).into_iter().find(|c| {
        ["incapacitated", "paralyzed", "petrified", "stunned", "unconscious"].contains(&condition(c))
            && input.args["kind"] != "save"
    }) {
        return Err(format!("the actor is {c} and cannot act; clear the condition first if that has ended").into());
    }
    let mut plan = match input.args["kind"].as_str().unwrap_or("") {
        "attack" => attack(input)?,
        "check" => check(input)?,
        "save" => {
            let mut plan = save(input, input.actor, None)?;
            // Something that harms everyone who fails, such as a falling ceiling.
            if let Some(text) = input.args["damage"].as_str().filter(|d| !d.trim().is_empty()) {
                let (dice, kind) = text.trim().split_once(' ').unwrap_or((text.trim(), ""));
                let kind = kind.trim().trim_end_matches(" damage");
                let part = json!([{"dice": dice, "type": kind}]);
                harm(&part, input.actor, input.args, &mut plan)?;
                plan.half_on_save = input.args["half_on_save"] != false;
            }
            plan
        }
        "spell" => spell(input)?,
        other => return Err(format!("unknown kind \"{other}\"; use attack, check, save or spell").into()),
    };
    if let Some(more) = input.args["extra_damage"].as_str().filter(|m| !m.trim().is_empty()) {
        let kind = plan.damage.first().map_or(String::new(), |p| p.kind.clone());
        let effect = plan.damage.first().map_or(Effect::Full, |p| p.effect);
        plan.damage.push(Part {
            dice: Dice::parse(more)?,
            kind,
            effect,
            lowest: 0,
        });
    }
    let kind = input.args["kind"].as_str().unwrap_or("");
    let reach = match (kind, plan.ranged) {
        ("attack", true) => "ranged",
        ("attack", false) => "melee",
        _ => kind,
    };
    let label = fold(&plan.label);
    let used = fold(input.args["use"].as_str().unwrap_or(""));
    for t in traits(input.actor) {
        if t.after.as_ref().is_some_and(|after| after != "hurt")
            && (t.when.is_empty()
                || t.when
                    .iter()
                    .any(|w| [kind, reach, label.as_str()].contains(&w.as_str())))
            && fold(&t.name) != used
        {
            plan.reminders.push(t);
        }
    }
    Ok(plan)
}

/// Something special about a creature. Only the name and the note are needed, in the DM's own words.
#[derive(Debug, Clone, PartialEq)]
pub struct Trait {
    pub name: String,
    pub note: String,
    /// Which rolls it matters for, such as attack or stealth. Empty for any.
    pub when: Vec<String>,
    /// hit, miss, roll or a number on the d20, if the choice comes after the dice.
    pub after: Option<String>,
    /// Dice maths that the server does itself.
    pub effect: Value,
    /// The player has yet to learn that they can choose this, so a turn stops to ask them.
    pub ask: bool,
}

impl Trait {
    pub fn text(&self) -> String {
        let when = if self.when.is_empty() {
            String::new()
        } else {
            format!(" ({})", self.when.join(", "))
        };
        // Some monsters come with a whole paragraph; the page has the rest.
        let note: String = self.note.chars().take(300).collect();
        let more = if note.len() < self.note.len() { "…" } else { "" };
        format!("{}{when}: {note}{more}", self.name)
    }
}

pub fn traits(stats: &Value) -> Vec<Trait> {
    let text = |v: &Value| v.as_str().unwrap_or("").trim().to_string();
    let list = |v: &Value| match v {
        Value::Array(items) => items.iter().filter_map(Value::as_str).map(fold).collect(),
        Value::String(s) => s.split(',').map(|w| fold(w.trim())).filter(|w| !w.is_empty()).collect(),
        _ => vec![],
    };
    let mut out = vec![];
    for t in stats["traits"].as_array().into_iter().flatten() {
        // What has run out is not worth a reminder.
        let resources: Vec<&str> = match &t["resource"] {
            Value::Array(any) => any.iter().filter_map(Value::as_str).collect(),
            one => one.as_str().into_iter().collect(),
        };
        let empty = |r: &&str| stats["resources"][*r].as_i64().is_some_and(|n| n < 1);
        if !resources.is_empty() && resources.iter().all(empty) {
            continue;
        }
        out.push(match t {
            Value::String(s) => Trait {
                name: s.clone(),
                note: String::new(),
                when: vec![],
                after: None,
                effect: Value::Null,
                ask: false,
            },
            _ => Trait {
                name: text(&t["name"]),
                note: text(&t["note"]),
                when: list(&t["when"]),
                after: match &t["after"] {
                    Value::Number(n) => Some(n.to_string()),
                    other => other.as_str().map(fold),
                },
                effect: t["effect"].clone(),
                ask: t["ask"] == true,
            },
        });
    }
    out
}

/// Traits to bring up when the creature's turn starts: all but those that come up by themselves.
pub fn turn_traits(stats: &Value) -> Vec<String> {
    let all = traits(stats).into_iter();
    all.filter(|t| t.after.is_none() && t.effect.is_null())
        .map(|t| t.text())
        .collect()
}

/// The traits in a monster's page of the guide, written there as `**Name.** What it does.`
pub fn traits_in_text(body: &str) -> Vec<Value> {
    let Some((_, rest)) = body.split_once("### Traits\n") else {
        return vec![];
    };
    let section = rest.split("\n### ").next().unwrap_or("");
    let mut out: Vec<(String, String)> = vec![];
    for line in section.lines().map(str::trim).filter(|l| !l.is_empty()) {
        match line.strip_prefix("**").and_then(|l| l.split_once(".**")) {
            Some((name, note)) => out.push((name.into(), note.trim().into())),
            None => {
                if let Some(last) = out.last_mut() {
                    last.1 += &format!(" {line}");
                }
            }
        }
    }
    let made = out.into_iter().map(|(name, note)| json!({"name": name, "note": note}));
    made.collect()
}

/// Dice maths from traits: the lowest a weapon die can count as, and damage on a miss.
fn trait_effects(actor: &Value, attack: &str, plan: &mut Plan) -> Result<()> {
    for t in traits(actor) {
        let only = &t.effect["attack"];
        if only.as_str().is_some_and(|a| fold(a) != fold(attack)) {
            continue;
        }
        if let Some(lowest) = t.effect["lowest_die"].as_u64() {
            for part in &mut plan.damage {
                part.lowest = part.lowest.max(lowest as u32);
            }
            plan.notes
                .push(format!("{}: dice below {lowest} count as {lowest}", t.name));
        }
        let miss = &t.effect["damage_on_miss"];
        if let Some(amount) = miss
            .as_str()
            .map(str::to_string)
            .or(miss.as_i64().map(|n| n.to_string()))
            && let Some(first) = plan.damage.first()
        {
            let part = Part {
                dice: Dice::parse(&amount)?,
                lowest: 0,
                ..first.clone()
            };
            plan.on_miss = Some((part, t.name.clone()));
        }
    }
    Ok(())
}

/// Collects reasons for advantage and disadvantage; several never add up.
#[derive(Default)]
struct Edges {
    good: Vec<String>,
    bad: Vec<String>,
}

impl Edges {
    fn settle(mut self, args: &Value, plan: &mut Plan) -> Result<()> {
        match Edge::parse(args["advantage"].as_str().unwrap_or(""))? {
            Edge::Advantage => self.good.push("the DM's call".into()),
            Edge::Disadvantage => self.bad.push("the DM's call".into()),
            Edge::None => {}
        }
        plan.edge = Edge::combine(!self.good.is_empty(), !self.bad.is_empty());
        for (name, why) in [("advantage", self.good), ("disadvantage", self.bad)] {
            if !why.is_empty() {
                plan.notes.push(format!("{name}: {}", why.join(", ")));
            }
        }
        Ok(())
    }
}

fn extra(args: &Value) -> i64 {
    args["bonus"].as_i64().unwrap_or(0)
}

/// Damage for those who fail a save. How they roll says nothing about the damage.
fn harm(parts: &Value, who: &Value, args: &Value, plan: &mut Plan) -> Result<()> {
    plan.target_saves = true;
    let edge = std::mem::take(&mut plan.edge);
    damage(parts, who, &json!({}), args, plan)?;
    plan.edge = edge;
    Ok(())
}

/// An action that others save against, such as a dragon's breath.
fn save_action(input: &Input, target: &Value) -> Result<Option<Plan>> {
    let wanted = fold(input.args["attack"].as_str().unwrap_or(""));
    let mut all = input.actor["save_actions"].as_array().into_iter().flatten();
    let Some(chosen) = all.find(|a| !wanted.is_empty() && fold(a["name"].as_str().unwrap_or("")).contains(&wanted))
    else {
        return Ok(None);
    };
    let key = ability_key(chosen["ability"].as_str().unwrap_or(""))?;
    let dc = chosen["dc"].as_i64().ok_or("this action has no \"dc\"")?;
    let mut plan = save(input, target, Some((key, dc)))?;
    plan.label = format!("{}, {key} save", chosen["name"].as_str().unwrap_or(""));
    plan.half_on_save = chosen["half_on_save"] == true;
    harm(&chosen["damage"], target, input.args, &mut plan)?;
    Ok(Some(plan))
}

fn attack(input: &Input) -> Result<Plan> {
    let target = input.target.ok_or("an attack needs a \"target\"")?;
    if let Some(plan) = save_action(input, target)? {
        return Ok(plan);
    }
    let attacks = input.actor["attacks"].as_array().cloned().unwrap_or_default();
    let names: Vec<&str> = attacks.iter().filter_map(|a| a["name"].as_str()).collect();
    let wanted = input.args["attack"].as_str().unwrap_or("");
    let chosen = if wanted.is_empty() {
        attacks.first()
    } else {
        attacks.iter().find(|a| {
            let n = fold(a["name"].as_str().unwrap_or(""));
            n == fold(wanted) || n.contains(&fold(wanted))
        })
    }
    .ok_or_else(|| {
        Error(if names.is_empty() {
            "the actor has no attacks in its stats; add an \"attacks\" list with name, kind, bonus, reach or range, and damage, or use roll".into()
        } else {
            format!("no attack called \"{wanted}\"; the actor has {}. For anything else use roll", names.join(", "))
        })
    })?;
    let bonus = chosen["bonus"].as_i64().ok_or("this attack has no \"bonus\"")?;
    let (ac, cover) = armour(input, target)?;
    let mut edges = Edges::default();
    let mut notes = vec![];
    if cover > 0 {
        notes.push(format!("cover adds {cover} to AC"));
    }
    let kind = chosen["kind"].as_str().unwrap_or("melee");
    let near = input.distance.map(|d| d <= 5);
    let ranged = kind == "ranged" || (kind.contains("ranged") && near == Some(false));
    if let Some(feet) = input.distance {
        let reach = chosen["reach"].as_i64().unwrap_or(if ranged { 0 } else { 5 }) as i32;
        let range: Vec<i64> = chosen["range"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_i64)
            .collect();
        let too_far = |limit: i64| {
            Error(format!(
                "out of reach: the target is {feet} ft away and this attack reaches {limit} ft. Move first, or pass \"distance\" if the map is wrong"
            ))
        };
        match range[..] {
            [normal, long] if feet > reach => {
                if i64::from(feet) > long {
                    return Err(too_far(long));
                } else if i64::from(feet) > normal {
                    edges.bad.push(format!("long range ({feet} ft)"));
                }
            }
            _ if feet > reach => return Err(too_far(reach.into())),
            _ => {}
        }
        if ranged && feet <= 5 {
            edges.bad.push("ranged attack with an enemy within 5 ft".into());
        }
    }
    attack_edges(input, target, near, ranged, &mut edges, &mut notes);
    let mut plan = Plan {
        label: chosen["name"].as_str().unwrap_or("attack").into(),
        bonus: bonus + extra(input.args),
        needed: Some(ac),
        attack: true,
        ranged,
        always_critical: near != Some(false)
            && conditions(target)
                .iter()
                .any(|c| ["paralyzed", "unconscious"].contains(&condition(c))),
        notes,
        ..Plan::default()
    };
    edges.settle(input.args, &mut plan)?;
    damage(&chosen["damage"], target, input.actor, input.args, &mut plan)?;
    trait_effects(input.actor, chosen["name"].as_str().unwrap_or(""), &mut plan)?;
    Ok(plan)
}

fn armour(input: &Input, target: &Value) -> Result<(i64, i64)> {
    let ac = input.args["dc"]
        .as_i64()
        .or_else(|| target["ac"].as_i64())
        .ok_or("the target has no \"ac\" in its stats; set it, or pass it as \"dc\"")?;
    let cover = match input.args["cover"].as_str().unwrap_or("none") {
        "none" | "" => 0,
        "half" => 2,
        "three-quarters" => 5,
        "total" => return Err("a target behind total cover cannot be targeted directly".into()),
        _ => return Err("\"cover\" must be none, half, three-quarters or total".into()),
    };
    Ok((ac + cover, cover))
}

fn attack_edges(
    input: &Input,
    target: &Value,
    near: Option<bool>,
    ranged: bool,
    edges: &mut Edges,
    notes: &mut Vec<String>,
) {
    for c in conditions(input.actor) {
        match condition(&c) {
            "blinded" | "frightened" | "poisoned" | "prone" | "restrained" => {
                edges.bad.push(format!("attacker is {c}"));
            }
            "invisible" => edges.good.push("attacker is invisible".into()),
            "reckless" => edges.good.push("attacker is reckless".into()),
            _ => notes.push(format!("condition \"{c}\" of the attacker is not counted")),
        }
    }
    for c in conditions(target) {
        match condition(&c) {
            "blinded" | "paralyzed" | "petrified" | "restrained" | "stunned" | "unconscious" => {
                edges.good.push(format!("target is {c}"));
            }
            "reckless" => edges.good.push("target is reckless".into()),
            "invisible" | "dodging" | "dodge" => edges.bad.push(format!("target is {c}")),
            "prone" if near.unwrap_or(!ranged) => edges.good.push("target is prone within 5 ft".into()),
            "prone" => edges.bad.push("target is prone and further than 5 ft".into()),
            _ => notes.push(format!("condition \"{c}\" of the target is not counted")),
        }
    }
}

/// Damage parts that apply, with the target's resistances. Parts that depend on something the stats
/// do not show are left out and mentioned.
fn damage(parts: &Value, target: &Value, actor: &Value, args: &Value, plan: &mut Plan) -> Result<()> {
    for part in parts.as_array().into_iter().flatten() {
        let dice = Dice::parse(part["dice"].as_str().unwrap_or(""))?;
        let kind = fold(part["type"].as_str().unwrap_or(""));
        if let Some(when) = part["when"].as_str() {
            let state = fold(when.trim().trim_start_matches("while "));
            let known = when.to_lowercase().contains("advantage") && plan.edge == Edge::Advantage
                || has(&conditions(actor), &state);
            if !known && args["extra_damage"].is_string() {
                continue;
            }
            if !known {
                plan.notes.push(format!(
                    "not added: {dice} {kind}, {when}; pass it as extra_damage if it applies"
                ));
                continue;
            }
        }
        // Damage immunities come before the semicolon, conditions after it.
        let immune = target["immunities"].as_str().map_or_else(
            || listed(target, "immunities", &kind),
            |s| fold(s.split(';').next().unwrap_or("")).contains(&kind),
        );
        let effect = if kind.is_empty() {
            Effect::Full
        } else if immune {
            Effect::Immune
        } else if listed(target, "resistances", &kind) || resists(target, &kind) {
            Effect::Resistant
        } else if listed(target, "vulnerabilities", &kind) {
            Effect::Vulnerable
        } else {
            Effect::Full
        };
        plan.damage.push(Part {
            dice,
            kind,
            effect,
            lowest: 0,
        });
    }
    Ok(())
}

/// Resistance that comes from a trait, perhaps only under a condition, such as rage.
fn resists(target: &Value, kind: &str) -> bool {
    traits(target).iter().any(|t| {
        let holds = t.effect["while"]
            .as_str()
            .is_none_or(|c| has(&conditions(target), &fold(c)));
        holds && listed(&t.effect, "resist", kind)
    })
}

/// The condition itself. It often carries a remark, such as `reckless until its next turn`.
fn condition(text: &str) -> &str {
    text.split([' ', ':', ',', ';', '(']).next().unwrap_or_default()
}

fn has(conditions: &[String], wanted: &str) -> bool {
    conditions.iter().any(|c| condition(c) == wanted)
}

/// Whether a condition says it lasts until the start, or the end, of the next turn of whoever has it.
/// It may name them, but a duration that names anyone else is left to the dungeon master.
pub fn lasts_until(text: &str, whose: &str, end: bool) -> bool {
    let c = fold(text);
    let Some((_, rest)) = c.split_once("until ") else {
        return false;
    };
    let Some((when, _)) = rest.split_once("next turn") else {
        return false;
    };
    let (at_end, owner) = match when.trim().trim_start_matches("the ").split_once("of ") {
        Some((edge, owner)) => (edge.trim() == "end", owner),
        None => (false, when),
    };
    let owner = owner.trim();
    let named = owner.trim_end_matches("'s").trim_end_matches("’s");
    at_end == end && (["its", "his", "her", "their"].contains(&owner) || fold(whose).split(' ').any(|n| n == named))
}

fn check(input: &Input) -> Result<Plan> {
    let dc = input.args["dc"]
        .as_i64()
        .ok_or("a check needs a \"dc\": 10 is easy, 15 medium, 20 hard")?;
    let mut notes = vec![];
    let skill_name = input.args["skill"].as_str().map(|s| fold(s).replace(['_', '-'], " "));
    let (label, modifier) = if let Some(name) = skill_name {
        let (known, default) = SKILLS.iter().find(|(s, _)| *s == name).ok_or_else(|| {
            let all: Vec<&str> = SKILLS.iter().map(|s| s.0).collect();
            Error(format!("unknown skill \"{name}\"; use one of {}", all.join(", ")))
        })?;
        let key = match input.args["ability"].as_str() {
            Some(a) => ability_key(a)?,
            None => default,
        };
        let value = match skill(input.actor, known) {
            Some(v) => Some(v),
            None => {
                notes.push(format!("no {known} bonus in the stats, so plain {key} was used"));
                ability(input.actor, key, false)
            }
        };
        ((*known).to_string(), value)
    } else {
        let key = ability_key(
            input.args["ability"]
                .as_str()
                .ok_or("a check needs a \"skill\" or an \"ability\"")?,
        )?;
        (format!("{key} check"), ability(input.actor, key, false))
    };
    let modifier = modifier.ok_or("the actor has no ability scores in its stats")?;
    let mut edges = Edges::default();
    for c in conditions(input.actor) {
        match condition(&c) {
            "poisoned" | "frightened" => edges.bad.push(format!("actor is {c}")),
            _ => notes.push(format!("condition \"{c}\" is not counted")),
        }
    }
    let mut plan = Plan {
        label,
        bonus: modifier + extra(input.args),
        needed: Some(dc),
        notes,
        ..Plan::default()
    };
    edges.settle(input.args, &mut plan)?;
    Ok(plan)
}

fn save(input: &Input, who: &Value, against: Option<(&'static str, i64)>) -> Result<Plan> {
    let (key, dc) = match against {
        Some(x) => x,
        None => (
            ability_key(input.args["ability"].as_str().ok_or("a save needs an \"ability\"")?)?,
            input.args["dc"].as_i64().ok_or("a save needs a \"dc\"")?,
        ),
    };
    let mut plan = Plan {
        label: format!("{key} save"),
        bonus: ability(who, key, true).ok_or("whoever saves has no ability scores in their stats")? + extra(input.args),
        needed: Some(dc),
        ..Plan::default()
    };
    let mut edges = Edges::default();
    for c in conditions(who) {
        match (c.as_str(), key) {
            ("paralyzed" | "petrified" | "stunned" | "unconscious", "str" | "dex") => {
                plan.always_fails = true;
                plan.notes.push(format!("fails automatically: {c}"));
            }
            ("restrained", "dex") => edges.bad.push("restrained".into()),
            ("dodging" | "dodge", "dex") => edges.good.push("dodging".into()),
            ("poisoned" | "prone" | "frightened" | "blinded" | "restrained" | "dodging" | "dodge", _) => {}
            _ => plan.notes.push(format!("condition \"{c}\" is not counted")),
        }
    }
    edges.settle(input.args, &mut plan)?;
    Ok(plan)
}

fn spell(input: &Input) -> Result<Plan> {
    let spell = input
        .spell
        .ok_or("a spell needs \"spell\": a page such as guide:fireball")?;
    let need = |key: &str| {
        input.actor[key].as_i64().ok_or_else(|| {
            Error(format!(
                "the caster has no \"{key}\" in their stats; set it with update_stats"
            ))
        })
    };
    let affects = spell["save"].is_string() || spell["attack"].is_string() || !spell["damage"].is_null();
    let target = match input.target {
        Some(t) => t,
        None if affects || !spell["heal"].is_null() => {
            return Err("name whoever the spell affects as \"target\"".into());
        }
        // Light, Detect Magic and the like.
        None => &Value::Null,
    };
    let mut plan = if let Some(key) = spell["save"].as_str() {
        let mut plan = save(input, target, Some((ability_key(key)?, need("spell_dc")?)))?;
        plan.half_on_save = spell["half_on_save"] == true;
        harm(&spell["damage"], target, input.args, &mut plan)?;
        plan.condition = spell["condition"].as_str().map(str::to_string);
        plan
    } else if spell["attack"].is_string() {
        let as_attack = json!({"attacks": [{
            "name": "spell attack", "kind": spell["attack"], "bonus": need("spell_attack")?, "damage": spell["damage"],
            "range": [600, 600],
        }], "conditions": input.actor["conditions"]});
        let mut args = input.args.clone();
        args["attack"] = Value::Null;
        attack(&Input {
            actor: &as_attack,
            args: &args,
            ..*input
        })?
    } else {
        let mut plan = Plan {
            label: "no roll needed".into(),
            ..Plan::default()
        };
        damage(&spell["damage"], target, input.actor, input.args, &mut plan)?;
        plan
    };
    // Levels above the spell's own make some spells stronger.
    let above = input.args["slot"].as_i64().unwrap_or(0) - spell["level"].as_i64().unwrap_or(0);
    let higher = |dice: &mut Dice| -> Result<()> {
        if above > 0
            && let Some(more) = spell["higher"].as_str()
        {
            let more = Dice::parse(more)?;
            for _ in 0..above {
                dice.groups.extend(more.groups.clone());
                dice.bonus += more.bonus;
            }
        }
        Ok(())
    };
    if let Some(dice) = spell["heal"].as_str() {
        let mut dice = Dice::parse(dice)?;
        // The spellcasting ability modifier is what is left of the attack bonus.
        dice.bonus += (need("spell_attack")? - need("proficiency")?) as i32;
        higher(&mut dice)?;
        plan.heal = Some(dice);
    } else if let Some(first) = plan.damage.first_mut() {
        higher(&mut first.dice)?;
    }
    let done = plan.heal.is_some() || plan.condition.is_some();
    plan.notes
        .push(if plan.needed.is_none() && plan.damage.is_empty() && !done {
            "read the spell for what it does; use roll for other dice and update_stats for the effects".into()
        } else {
            "not counted: the spell's range and any other effects".into()
        });
    Ok(plan)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn goblin() -> Value {
        json!({"ac": 15, "hp": 10, "skills": "Stealth +6",
            "abilities": {"dex": {"score": 15, "mod": 2, "save": 2}, "str": {"score": 8, "mod": -1, "save": -1}},
            "attacks": [
                {"name": "Scimitar", "kind": "melee", "bonus": 4, "reach": 5, "damage": [
                    {"dice": "1d6+2", "type": "slashing"},
                    {"dice": "1d4", "type": "slashing", "when": "if the attack roll had Advantage"}]},
                {"name": "Shortbow", "kind": "ranged", "bonus": 4, "range": [80, 320],
                 "damage": [{"dice": "1d6+2", "type": "piercing"}]}]})
    }

    fn run(actor: &Value, target: Option<&Value>, distance: Option<i32>, args: Value) -> Result<Plan> {
        plan(&Input {
            actor,
            target,
            spell: None,
            distance,
            args: &args,
        })
    }

    #[test]
    fn a_plain_attack() {
        let hero = json!({"ac": 15, "hp": 12});
        let p = run(
            &goblin(),
            Some(&hero),
            None,
            json!({"kind": "attack", "attack": "scimitar"}),
        )
        .unwrap();
        assert_eq!((p.bonus, p.needed, p.edge, p.attack), (4, Some(15), Edge::None, true));
        assert_eq!(p.damage.len(), 1);
        assert_eq!(p.damage[0].dice.to_string(), "1d6+2");
        assert!(p.notes[0].contains("not added: 1d4 slashing"), "{:?}", p.notes);
    }

    #[test]
    fn advantage_adds_its_damage_and_cancels_out() {
        let prone = json!({"ac": 15, "conditions": ["prone"]});
        let p = run(&goblin(), Some(&prone), Some(5), json!({"kind": "attack"})).unwrap();
        assert_eq!((p.edge, p.damage.len()), (Edge::Advantage, 2));
        let args = json!({"kind": "attack", "advantage": "disadvantage", "extra_damage": "2d6"});
        let p = run(&goblin(), Some(&prone), Some(5), args).unwrap();
        assert_eq!((p.edge, p.damage.len()), (Edge::None, 2));
        assert_eq!(p.damage[1].kind, "slashing");
        assert!(!p.notes.iter().any(|n| n.contains("not added")), "{:?}", p.notes);
    }

    #[test]
    fn range_cover_and_resistance() {
        let skeleton = json!({"ac": 13, "resistances": "Piercing", "immunities": "Poison; Slashing jokes"});
        let args = json!({"kind": "attack", "attack": "bow", "cover": "half"});
        let p = run(&goblin(), Some(&skeleton), Some(100), args).unwrap();
        assert_eq!((p.edge, p.needed), (Edge::Disadvantage, Some(15)));
        assert_eq!(p.damage[0].effect, Effect::Resistant);
        let far = run(&goblin(), Some(&skeleton), Some(10), json!({"kind": "attack"}));
        assert!(far.unwrap_err().0.contains("out of reach"));
        let p = run(&goblin(), Some(&skeleton), Some(5), json!({"kind": "attack"})).unwrap();
        assert_eq!(p.damage[0].effect, Effect::Full, "words after ; are conditions");
        let asleep = json!({"ac": 10, "conditions": ["unconscious"]});
        assert!(
            run(&goblin(), Some(&asleep), Some(5), json!({"kind": "attack"}))
                .unwrap()
                .always_critical
        );
        assert!(run(&asleep, Some(&goblin()), Some(5), json!({"kind": "attack"})).is_err());
    }

    #[test]
    fn checks_and_saves() {
        let p = run(
            &goblin(),
            None,
            None,
            json!({"kind": "check", "skill": "Stealth", "dc": 12}),
        )
        .unwrap();
        assert_eq!((p.bonus, p.needed), (6, Some(12)));
        let hero = json!({"abilities": {"str": 17}, "skills": {"athletics": 5}, "conditions": ["poisoned"]});
        let p = run(
            &hero,
            None,
            None,
            json!({"kind": "check", "ability": "strength", "dc": 13}),
        )
        .unwrap();
        assert_eq!((p.bonus, p.edge), (3, Edge::Disadvantage));
        let p = run(&hero, None, None, json!({"kind": "save", "ability": "str", "dc": 13})).unwrap();
        assert_eq!((p.bonus, p.edge), (3, Edge::None));
        let stunned = json!({"abilities": {"dex": 17}, "conditions": ["stunned"]});
        assert!(
            run(&stunned, None, None, json!({"kind": "save", "ability": "dex", "dc": 5}))
                .unwrap()
                .always_fails
        );
        assert!(run(&hero, None, None, json!({"kind": "check", "skill": "cooking", "dc": 1})).is_err());
    }

    #[test]
    fn spells() {
        let fireball = json!({"save": "dex", "half_on_save": true, "damage": [{"dice": "8d6", "type": "fire"}]});
        let args = json!({"kind": "spell"});
        let mage = json!({"spell_dc": 15, "spell_attack": 7});
        let g = goblin();
        let input = Input {
            actor: &mage,
            target: Some(&g),
            spell: Some(&fireball),
            distance: None,
            args: &args,
        };
        let p = plan(&input).unwrap();
        assert_eq!(
            (p.bonus, p.needed, p.half_on_save, p.target_saves),
            (2, Some(15), true, true)
        );
        let bolt = json!({"attack": "ranged", "damage": [{"dice": "1d10", "type": "fire"}]});
        let p = plan(&Input {
            spell: Some(&bolt),
            distance: Some(60),
            ..input
        })
        .unwrap();
        assert_eq!((p.bonus, p.attack, p.target_saves), (7, true, false));
        let missile = json!({"damage": [{"dice": "1d4+1", "type": "force"}]});
        let p = plan(&Input {
            spell: Some(&missile),
            ..input
        })
        .unwrap();
        assert_eq!((p.needed, p.damage.len()), (None, 1));
    }
}
