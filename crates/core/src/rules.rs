//! The deterministic half of the rules: what to roll and how likely it works.
//! Nothing here rolls dice or changes state.

use crate::dice::{Dice, Edge, chance};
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

pub struct Input<'a> {
    pub actor: &'a Value,
    pub target: Option<&'a Value>,
    pub spell: Option<&'a Value>,
    /// Feet between actor and target, when both stand on the same live map.
    pub distance: Option<i32>,
    pub args: &'a Value,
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
fn ability(stats: &Value, key: &str, save: bool) -> Option<i64> {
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

fn conditions(stats: &Value) -> Vec<String> {
    match &stats["conditions"] {
        Value::Array(items) => items.iter().filter_map(Value::as_str).map(fold).collect(),
        Value::String(s) => s.split(',').map(|c| fold(c.trim())).filter(|c| !c.is_empty()).collect(),
        _ => vec![],
    }
}

pub fn evaluate(input: &Input) -> Result<Value> {
    match input.args["kind"].as_str().unwrap_or("") {
        "attack" => attack(input),
        "check" => check(input),
        "save" => save(input, input.actor, None),
        "spell" => spell(input),
        other => Err(format!("unknown kind \"{other}\"; use attack, check, save or spell").into()),
    }
}

/// Collects reasons for advantage and disadvantage; several never add up.
#[derive(Default)]
struct Edges {
    good: Vec<String>,
    bad: Vec<String>,
}

impl Edges {
    fn result(&self) -> Edge {
        Edge::combine(!self.good.is_empty(), !self.bad.is_empty())
    }

    fn apply_override(&mut self, args: &Value) -> Result<()> {
        match Edge::parse(args["what_if"]["advantage"].as_str().unwrap_or(""))? {
            Edge::Advantage => self.good.push("given in what_if".into()),
            Edge::Disadvantage => self.bad.push("given in what_if".into()),
            Edge::None => {}
        }
        Ok(())
    }

    fn explain(&self) -> Value {
        json!({"advantage": self.good, "disadvantage": self.bad})
    }
}

fn odds(needed: i32, edge: Edge) -> Value {
    json!((chance(needed, edge) * 1000.0).round() / 10.0)
}

fn roll_text(bonus: i64, edge: Edge) -> Value {
    let mut roll = json!({"dice": Dice { groups: vec![(1, 20)], bonus: bonus as i32 }.to_string()});
    if edge != Edge::None {
        roll["advantage"] = edge.name().into();
    }
    roll
}

fn extra(args: &Value) -> i64 {
    args["what_if"]["bonus"].as_i64().unwrap_or(0)
}

fn attack(input: &Input) -> Result<Value> {
    let target = input.target.ok_or("an attack needs a target")?;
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
            "the actor has no attacks in its stats; add an \"attacks\" list with name, kind, bonus, reach or range, and damage".into()
        } else {
            format!("no attack called \"{wanted}\"; the actor has {}", names.join(", "))
        })
    })?;
    let bonus = chosen["bonus"].as_i64().ok_or("this attack has no \"bonus\"")?;
    let (ac, cover) = armour(input, target)?;
    let mut edges = Edges::default();
    let mut notes = vec![];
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
        match range[..] {
            [normal, long] if feet > reach => {
                if i64::from(feet) > long {
                    notes.push(format!("out of range: {feet} ft away, long range is {long} ft"));
                } else if i64::from(feet) > normal {
                    edges.bad.push(format!("long range ({feet} ft)"));
                }
            }
            _ if feet > reach => notes.push(format!("out of reach: {feet} ft away, reach is {reach} ft")),
            _ => {}
        }
        if ranged && feet <= 5 {
            edges.bad.push("ranged attack with an enemy within 5 ft".into());
        }
    }
    attack_edges(input, target, near, ranged, &mut edges, &mut notes);
    edges.apply_override(input.args)?;
    let edge = edges.result();
    let bonus = bonus + extra(input.args);
    // A natural 1 always misses and a natural 20 always hits.
    let needed = (ac - bonus).clamp(2, 20) as i32;
    let hits = damage(&chosen["damage"], target, edge == Edge::Advantage)?;
    let mut out = json!({
        "attack": chosen["name"],
        "roll": roll_text(bonus, edge),
        "succeeds_on_total": ac,
        "chance_percent": odds(needed, edge),
        "critical_on": "natural 20: roll the damage dice twice",
        "damage": hits,
        "because": edges.explain(),
        "rules": ["guide:combat-making-an-attack", "guide:combat-cover"],
    });
    if cover > 0 {
        out["cover_bonus_to_ac"] = cover.into();
    }
    if conditions(target)
        .iter()
        .any(|c| c == "paralyzed" || c == "unconscious")
        && near != Some(false)
    {
        notes.push("a hit from within 5 ft is a critical hit".into());
    }
    finish(out, notes, target)
}

fn armour(input: &Input, target: &Value) -> Result<(i64, i64)> {
    let what_if = &input.args["what_if"];
    let ac = what_if["target_ac"]
        .as_i64()
        .or_else(|| target["ac"].as_i64())
        .ok_or("the target has no \"ac\" in its stats; set it, or pass what_if.target_ac")?;
    let cover = match what_if["cover"].as_str().unwrap_or("none") {
        "none" | "" => 0,
        "half" => 2,
        "three-quarters" => 5,
        "total" => return Err("a target behind total cover cannot be targeted directly".into()),
        _ => return Err("cover must be none, half, three-quarters or total".into()),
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
        match c.as_str() {
            "blinded" | "frightened" | "poisoned" | "prone" | "restrained" => {
                edges.bad.push(format!("attacker is {c}"));
            }
            "invisible" => edges.good.push("attacker is invisible".into()),
            "incapacitated" | "paralyzed" | "petrified" | "stunned" | "unconscious" => {
                notes.push(format!("the attacker is {c} and cannot act"));
            }
            _ => notes.push(format!("attacker condition \"{c}\" was not accounted for")),
        }
    }
    for c in conditions(target) {
        match c.as_str() {
            "blinded" | "paralyzed" | "petrified" | "restrained" | "stunned" | "unconscious" => {
                edges.good.push(format!("target is {c}"));
            }
            "invisible" | "dodging" => edges.bad.push(format!("target is {c}")),
            "prone" if near.unwrap_or(!ranged) => edges.good.push("target is prone within 5 ft".into()),
            "prone" => edges.bad.push("target is prone and further than 5 ft".into()),
            _ => notes.push(format!("target condition \"{c}\" was not accounted for")),
        }
    }
}

/// Damage parts with the target's resistances already explained.
fn damage(parts: &Value, target: &Value, advantage: bool) -> Result<Value> {
    let mut out = vec![];
    let mut total = 0.0;
    for part in parts.as_array().into_iter().flatten() {
        let dice = Dice::parse(part["dice"].as_str().unwrap_or(""))?;
        let kind = fold(part["type"].as_str().unwrap_or(""));
        let mut entry = json!({"dice": dice.to_string(), "type": kind});
        let mut average = dice.average();
        if let Some(when) = part["when"].as_str() {
            let applies = when.to_lowercase().contains("advantage");
            if applies && !advantage {
                continue;
            }
            if !applies {
                entry["only"] = when.into();
                average = 0.0;
            }
        }
        // Damage immunities come before the semicolon, conditions after it.
        let immune = target["immunities"].as_str().map_or_else(
            || listed(target, "immunities", &kind),
            |s| fold(s.split(';').next().unwrap_or("")).contains(&kind),
        );
        if !kind.is_empty() {
            if immune {
                entry["target"] = "immune: no damage".into();
                average = 0.0;
            } else if listed(target, "resistances", &kind) {
                entry["target"] = "resistant: halve the damage, rounded down".into();
                average = (average / 2.0).floor();
            } else if listed(target, "vulnerabilities", &kind) {
                entry["target"] = "vulnerable: double the damage".into();
                average *= 2.0;
            }
        }
        total += average;
        out.push(entry);
    }
    Ok(json!({"parts": out, "average": (total * 10.0).round() / 10.0}))
}

fn check(input: &Input) -> Result<Value> {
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
        (key.to_string(), ability(input.actor, key, false))
    };
    let modifier = modifier.ok_or("the actor has no ability scores in its stats")?;
    let mut edges = Edges::default();
    for c in conditions(input.actor) {
        match c.as_str() {
            "poisoned" | "frightened" => edges.bad.push(format!("actor is {c}")),
            _ => notes.push(format!("condition \"{c}\" was not accounted for")),
        }
    }
    edges.apply_override(input.args)?;
    let edge = edges.result();
    let bonus = modifier + extra(input.args);
    let out = json!({
        "check": label,
        "roll": roll_text(bonus, edge),
        "succeeds_on_total": dc,
        "chance_percent": odds((dc - bonus) as i32, edge),
        "because": edges.explain(),
        "rules": ["guide:d20-tests-ability-checks"],
    });
    finish(out, notes, &Value::Null)
}

fn save(input: &Input, who: &Value, against: Option<(&'static str, i64)>) -> Result<Value> {
    let (key, dc) = match against {
        Some(x) => x,
        None => (
            ability_key(input.args["ability"].as_str().ok_or("a save needs an \"ability\"")?)?,
            input.args["dc"].as_i64().ok_or("a save needs a \"dc\"")?,
        ),
    };
    let mut notes = vec![];
    let bonus =
        ability(who, key, true).ok_or("whoever saves has no ability scores in their stats")? + extra(input.args);
    let mut edges = Edges::default();
    for c in conditions(who) {
        match (c.as_str(), key) {
            ("paralyzed" | "petrified" | "stunned" | "unconscious", "str" | "dex") => {
                notes.push(format!("the save fails automatically: {c}"));
            }
            ("restrained", "dex") => edges.bad.push("restrained".into()),
            ("dodging", "dex") => edges.good.push("dodging".into()),
            ("poisoned" | "prone" | "frightened" | "blinded" | "restrained" | "dodging", _) => {}
            _ => notes.push(format!("condition \"{c}\" was not accounted for")),
        }
    }
    edges.apply_override(input.args)?;
    let edge = edges.result();
    let out = json!({
        "save": key,
        "roll": roll_text(bonus, edge),
        "succeeds_on_total": dc,
        "chance_percent": odds((dc - bonus) as i32, edge),
        "because": edges.explain(),
        "rules": ["guide:d20-tests-saving-throws"],
    });
    finish(out, notes, &Value::Null)
}

fn spell(input: &Input) -> Result<Value> {
    let spell = input
        .spell
        .ok_or("a spell needs \"spell\": a page such as guide:fireball")?;
    let target = input
        .target
        .ok_or("name the creature the spell affects as \"target\"; evaluate one at a time")?;
    let need = |key: &str| {
        input.actor[key].as_i64().ok_or_else(|| {
            Error(format!(
                "the caster has no \"{key}\" in their stats; set it with update_stats"
            ))
        })
    };
    let hits;
    let mut out;
    if let Some(key) = spell["save"].as_str() {
        out = save(input, target, Some((ability_key(key)?, need("spell_dc")?)))?;
        out["who_rolls"] = "the target".into();
        hits = damage(&spell["damage"], target, false)?;
        out["on_success"] = if spell["half_on_save"] == true {
            "half damage"
        } else {
            "see the spell's page"
        }
        .into();
    } else if spell["attack"].is_string() {
        let bonus = need("spell_attack")?;
        let as_attack = json!({"attacks": [{
            "name": "spell attack", "kind": spell["attack"], "bonus": bonus, "damage": spell["damage"],
            "range": [600, 600],
        }], "conditions": input.actor["conditions"]});
        let mut args = input.args.clone();
        args["attack"] = Value::Null;
        out = attack(&Input {
            actor: &as_attack,
            args: &args,
            ..*input
        })?;
        out["who_rolls"] = "the caster".into();
        hits = out["damage"].clone();
    } else {
        out = json!({"who_rolls": "nobody: this spell needs no attack roll or saving throw"});
        hits = damage(&spell["damage"], target, false)?;
    }
    out["damage"] = hits;
    let mut notes: Vec<String> = out["not_accounted_for"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect();
    notes.push("range, higher spell slots and other effects: read the spell's page".into());
    out["not_accounted_for"] = notes.into();
    Ok(out)
}

fn finish(mut out: Value, notes: Vec<String>, target: &Value) -> Result<Value> {
    if let Some(hp) = target["hp"].as_i64() {
        out["target_hp"] = hp.into();
    }
    if !notes.is_empty() {
        out["not_accounted_for"] = notes.into();
    }
    Ok(out)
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

    fn run(actor: &Value, target: Option<&Value>, distance: Option<i32>, args: Value) -> Result<Value> {
        evaluate(&Input {
            actor,
            target,
            spell: None,
            distance,
            args: &args,
        })
    }

    #[test]
    fn the_example_from_the_plan() {
        let hero = json!({"ac": 15, "hp": 12});
        let r = run(
            &goblin(),
            Some(&hero),
            None,
            json!({"kind": "attack", "attack": "scimitar"}),
        )
        .unwrap();
        assert_eq!(r["roll"]["dice"], "1d20+4");
        assert_eq!(r["succeeds_on_total"], 15);
        assert_eq!(r["chance_percent"], 50.0);
        assert_eq!(r["damage"]["parts"], json!([{"dice": "1d6+2", "type": "slashing"}]));
        assert_eq!(r["damage"]["average"], 5.5);
    }

    #[test]
    fn advantage_adds_its_damage_and_cancels_out() {
        let prone = json!({"ac": 15, "conditions": ["prone"]});
        let r = run(&goblin(), Some(&prone), Some(5), json!({"kind": "attack"})).unwrap();
        assert_eq!(r["roll"]["advantage"], "advantage");
        assert_eq!(r["chance_percent"], 75.0);
        assert_eq!(r["damage"]["average"], 8.0);
        let r = run(
            &goblin(),
            Some(&prone),
            Some(5),
            json!({"kind": "attack", "what_if": {"advantage": "disadvantage"}}),
        )
        .unwrap();
        assert_eq!(r["chance_percent"], 50.0);
    }

    #[test]
    fn range_cover_and_resistance() {
        let skeleton = json!({"ac": 13, "resistances": "Piercing", "immunities": "Poison; Slashing jokes"});
        let r = run(
            &goblin(),
            Some(&skeleton),
            Some(100),
            json!({"kind": "attack", "attack": "bow", "what_if": {"cover": "half"}}),
        )
        .unwrap();
        assert_eq!(r["roll"]["advantage"], "disadvantage");
        assert_eq!(r["succeeds_on_total"], 15);
        assert_eq!(r["damage"]["average"], 2.0);
        let r = run(&goblin(), Some(&skeleton), Some(10), json!({"kind": "attack"})).unwrap();
        assert!(r["not_accounted_for"][0].as_str().unwrap().contains("out of reach"));
        assert_eq!(r["damage"]["average"], 5.5, "words after ; are conditions");
    }

    #[test]
    fn checks_and_saves() {
        let r = run(
            &goblin(),
            None,
            None,
            json!({"kind": "check", "skill": "Stealth", "dc": 12}),
        )
        .unwrap();
        assert_eq!(r["roll"]["dice"], "1d20+6");
        assert_eq!(r["chance_percent"], 75.0);
        let hero = json!({"abilities": {"str": 17}, "skills": {"athletics": 5}, "conditions": ["poisoned"]});
        let r = run(
            &hero,
            None,
            None,
            json!({"kind": "check", "ability": "strength", "dc": 13}),
        )
        .unwrap();
        assert_eq!(r["roll"], json!({"dice": "1d20+3", "advantage": "disadvantage"}));
        let r = run(&hero, None, None, json!({"kind": "save", "ability": "str", "dc": 13})).unwrap();
        assert_eq!(r["chance_percent"], 55.0);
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
        let r = evaluate(&input).unwrap();
        assert_eq!(r["roll"]["dice"], "1d20+2");
        assert_eq!(r["chance_percent"], 40.0);
        assert_eq!(r["damage"]["average"], 28.0);
        let bolt = json!({"attack": "ranged", "damage": [{"dice": "1d10", "type": "fire"}]});
        let r = evaluate(&Input {
            spell: Some(&bolt),
            distance: Some(60),
            ..input
        })
        .unwrap();
        assert_eq!(r["roll"]["dice"], "1d20+7");
        assert_eq!(r["who_rolls"], "the caster");
    }
}
