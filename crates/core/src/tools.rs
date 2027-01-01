//! The dungeon master's tools.

use std::collections::HashSet;

use crate::action;
use crate::dice::{Dice, Edge, die};
use crate::fight;
use crate::jev;
use crate::map::{self, Grid};
use crate::place::{self, Table, is_story_map};
use crate::rules;
use crate::store::{self, CAMPAIGN, EVENT, GUIDE, Page, SESSION, STORIES};
use crate::text::{closest, fold, links, slug};
use crate::{Ctx, Db, Error, Result, stmt};
use serde_json::{Map, Value, json};

const SET_ARG: &str = "Stats to set, such as {\"hp\": 12}. null removes one.";
const ADD_ARG: &str = "Numbers to add or subtract, such as {\"hp\": -7}, or dice to roll for it, such as {\"hp\": \"1d10+1\"}, and items to put in a list, such as {\"conditions\": \"prone\"}. A trait or an attack replaces the one of the same name.";
const REMOVE_ARG: &str =
    "Items to take out of a list, such as {\"conditions\": \"prone\"}; of a trait or an attack, the name.";
const CAMPAIGN_ARG: &str = "The campaign's ID from open_game or start_campaign, such as amber-fox-lantern.";
const NOW_ARG: &str = "How things are now, in one to three sentences: where they are, what they want, what they know. It replaces the last one. No history, which events keep, and no numbers, which stats keep.";
const SUMMARY_NOTE: &str = "No values from the stats, such as level, hit points or gold, since those change.";
const PAGE_ARG: &str = "A page ID. Start it with guide: or stories: for those books; campaign notes need no prefix.";

fn text(about: &str) -> Value {
    json!({"type": "string", "description": about})
}

fn number(about: &str) -> Value {
    json!({"type": "integer", "description": about})
}

fn choice(options: &[&str], about: &str) -> Value {
    json!({"type": "string", "enum": options, "description": about})
}

fn list_of(items: Value, about: &str) -> Value {
    json!({"type": "array", "items": items, "description": about})
}

fn pages(about: &str) -> Value {
    list_of(json!({"type": "string"}), about)
}

fn edge() -> Value {
    choice(
        &["none", "advantage", "disadvantage"],
        "Beyond what the conditions on the pages already give.",
    )
}

fn object(about: &str) -> Value {
    json!({"type": "object", "description": about})
}

fn change(about: &str) -> Value {
    list_of(
        json!({"type": "object", "properties": {
            "page": {"type": "string"},
            "set": {"type": "object"},
            "add": {"type": "object"},
            "remove": {"type": "object"},
            "move_to": {"type": "string"},
        }, "additionalProperties": false}),
        about,
    )
}

/// Name, description, arguments, the names of required ones, and whether it only reads.
type Definition = (&'static str, &'static str, Value, Vec<&'static str>, bool);

/// Every tool takes a reason. It is required for dice, which have one for each roll, and for changes.
fn definitions() -> Vec<Definition> {
    let mut all = plain_definitions();
    for (name, _, properties, required, reads) in &mut all {
        if !name.starts_with("roll") {
            properties["reason"] = text("Why, in a few English words.");
            if !*reads {
                required.push("reason");
            }
        }
    }
    all
}

fn plain_definitions() -> Vec<Definition> {
    let campaign = || text(CAMPAIGN_ARG);
    let campaign_if_any =
        || text("The campaign's ID. Always pass it once the campaign has started; leave it out only before that.");
    vec![
        (
            "open_game",
            "Call this first, before you say anything to the players, also when they come back to a game. In one answer you get how to run the game, the campaign played last with its heroes, notes, map and fight, and the other campaigns and stories to choose from.",
            json!({
                "campaign": text("The ID of the campaign to continue; the one played last by default."),
                "language": text("The language the players speak, in English, such as Czech. Some have a page of advice."),
            }),
            vec![],
            true,
        ),
        (
            "start_campaign",
            "Start a new campaign and get its ID, which every later call needs. A story's pages are copied into the campaign notes, so you can change anything in it, and the answer shows them to you.",
            json!({
                "title": text("What the players would call this campaign."),
                "summary": text("One or two sentences: who the characters are and what it is about. No secrets, players may see it."),
                "story": text("The stories: page this campaign is based on, if any."),
            }),
            vec!["title", "summary"],
            false,
        ),
        (
            "search",
            "Search one book. guide has rules, monsters, spells, items and advice for running the game, all in English. stories has ready-made adventures to choose from before a campaign starts. campaign has this campaign's own notes, with its copy of the story. Returns page IDs, types and summaries; open what you need with read_page. Leave the query empty to list pages.",
            json!({
                "book": choice(&[GUIDE, STORIES, CAMPAIGN], "Which book to search."),
                "query": text("Words to look for. Inflected forms and missing diacritics are fine."),
                "type": text("Only pages of this type. guide: monster, spell, magic-item, weapon, rule, glossary, class, origin, craft. stories: story, place, npc, monster, map, item, character. campaign: whatever you used."),
                "filters": {
                    "type": "array",
                    "description": "Conditions on stats, such as {\"stat\": \"cr\", \"op\": \"<=\", \"value\": 1}.",
                    "items": {"type": "object", "properties": {
                        "stat": {"type": "string"},
                        "op": {"type": "string", "enum": ["=", "!=", "<", "<=", ">", ">="]},
                        "value": {}
                    }, "required": ["stat", "op", "value"]}
                },
                "limit": number("How many results to return, 10 by default, 50 at most."),
                "campaign": campaign_if_any(),
            }),
            vec!["book"],
            true,
        ),
        (
            "read_page",
            "Read whole pages: how things are now, text, stats, the latest events and which pages link to them. Read everything you need in one call; if it is too long, the answer says which pages are left.",
            json!({
                "pages": pages("Page IDs, starting with guide: or stories: for those books. End one with /* to read a story with all its parts, such as silent-mill/*."),
                "campaign": campaign_if_any(),
            }),
            vec!["pages"],
            true,
        ),
        (
            "save_event",
            "Save one thing that happened, once, with links to everyone and everything involved: it then shows on all their pages and in the session's record, so do not repeat it anywhere. In the same call, say how things are now on the pages it changed, and change their stats. Answer the players first, and call this after your words, in the same message. Save what will matter later: a promise, a discovery, a death, a deal, a clue found or missed.",
            json!({
                "campaign": campaign(),
                "what": text("What happened, in one or two short sentences, in the players' language."),
                "involved": pages("The campaign pages of everyone and everything it concerns. Pages in changes need not be repeated."),
                "changes": list_of(json!({"type": "object", "properties": {
                    "page": text("The page's ID."),
                    "now": text(NOW_ARG),
                    "summary": text(&format!("A new summary, only if the old one is no longer true. {SUMMARY_NOTE}")),
                    "set": object(SET_ARG),
                    "add": object(ADD_ARG),
                    "remove": object(REMOVE_ARG),
                }, "required": ["page"], "additionalProperties": false}), "Pages whose situation or stats this changes, if any."),
            }),
            vec!["campaign", "what"],
            false,
        ),
        (
            "write_page",
            "Create or change a page in the campaign notes. Keep a page for every character, creature, place, item or plot thread worth remembering, and link them with [[page-id]], [[guide:page-id]] or [[stories:page-id]]. A page has four parts: the summary says who or what it is, now says how things are at the moment, the text holds what stays true, and stats hold the numbers. What happened goes into save_event instead. To change a page, pass its ID and only the fields that change. Write in the players' language.",
            json!({
                "campaign": campaign(),
                "page": text("The ID of the page to change. Leave it out to create a page; its ID is then made from the title."),
                "title": text("The page's name. Required for a new page."),
                "type": text("A short type in English, such as character, npc, monster, place, item, thread or session. Required for a new page."),
                "summary": text(&format!("One or two sentences shown in search results. Required for a new page. {SUMMARY_NOTE}")),
                "now": text(NOW_ARG),
                "text": text("The full text, replacing what was there."),
                "append": text("Text to add at the end of what is there, instead of replacing it."),
                "stats": object("Structured data, replacing what was there. Creatures use the same names as guide monsters: ac, hp, max_hp, speed, abilities, skills, attacks, conditions, traits."),
            }),
            vec!["campaign"],
            false,
        ),
        (
            "update_stats",
            "Change some stats of a campaign page, such as hit points, conditions, gold or spell slots, and leave the rest alone. Use dots for nested ones, such as resources.slots_1. Give creatures traits here too, as strange as you like: add {\"traits\": {\"name\": \"Afraid of bells\", \"note\": \"Flees for a turn when one rings.\"}}. You are reminded of them when the creature's turn starts. A trait can also have \"when\", the rolls it matters for, such as attack or stealth; \"after\": hit, miss, roll or a number on the d20 such as 1, to be reminded only after the dice, or hurt for a reaction to being hit; \"ask\": true with after hit, to stop a hero's turn and ask until the player has used it once; \"resource\", such as heroic_inspiration, to stop when none is left; and \"effect\": {\"lowest_die\": 3} to count lower damage dice as 3, or {\"damage_on_miss\": 3}, or {\"resist\": \"slashing, piercing\", \"while\": \"raging\"}, all applied for you. A condition that says it lasts until its next turn, such as \"reckless until its next turn\", ends by itself in a fight.",
            json!({
                "campaign": campaign(),
                "page": text(PAGE_ARG),
                "set": object(SET_ARG),
                "add": object(ADD_ARG),
                "remove": object(REMOVE_ARG),
            }),
            vec!["campaign", "page"],
            false,
        ),
        (
            "copy_page",
            "Copy a page into the campaign notes, with its stats and a link to the original. Use it to bring in monsters and ready-made characters. Each copy then has its own hit points and notes.",
            json!({
                "campaign": campaign(),
                "from": text(PAGE_ARG),
                "title": text("The copy's name; the original's by default."),
                "count": number("How many numbered copies to make, 1 by default, 20 at most."),
                "set": object("Stats that differ from the original, such as {\"hp\": 5}, for every copy."),
                "map": text("A live map to put the copies on."),
                "at": pages("Their squares on that map, such as [\"C4\", \"D4\"], one for each copy."),
            }),
            vec!["campaign", "from"],
            false,
        ),
        (
            "delete_page",
            "Delete a page from the campaign notes. The change log keeps its content.",
            json!({"campaign": campaign(), "page": text(PAGE_ARG)}),
            vec!["campaign", "page"],
            false,
        ),
        (
            "view_map",
            "Draw a map as text, with everyone on it. A story map shows how a place was written, for you only; a live map shows the game as the players know it.",
            json!({"map": text(PAGE_ARG), "campaign": campaign_if_any()}),
            vec!["map"],
            true,
        ),
        (
            "edit_map",
            "Create or change a map in the campaign notes with a list of changes, applied in order or not at all. A live map is the one you play on: it grows as the players see more, and it need not match the story map. Creatures can only be on live maps, each on one at a time. Moving them returns only what moved; use view_map for the whole map. Changes for a location map: {op: new, width, height}; {op: reveal, source: a story map's page, from, to} copies the room or area that comes into view; {op: room, from, to}; {op: fill, from, to, terrain}; {op: rows, at, rows: [text]}; {op: label, at, text}; {op: place, page, at, size} puts or moves a creature or object, size in squares; {op: remove, page}. Squares are named like C4. Terrain: # wall, . floor, + closed door, / open door, ~ water, comma difficult ground, T tree or pillar, o low obstacle, = bridge or stairs. Changes for a world map: {op: new_world}; {op: add_place, name, text, page}; {op: add_route, from, to, travel}; {op: remove_place, name}; {op: remove_route, from, to}.",
            json!({
                "campaign": campaign(),
                "map": text("The map's page ID. A new page is created if there is none."),
                "use": choice(&["live", "story"], "For a new map: live, the default, or story for one you prepare ahead, to reveal parts of later."),
                "title": text("Name for a new map."),
                "summary": text("Summary for a new map."),
                "changes": {"type": "array", "items": {"type": "object", "properties": {"op": {"type": "string"}}, "required": ["op"]}},
            }),
            vec!["campaign", "map", "changes"],
            false,
        ),
        (
            "measure",
            "Measure between two squares or objects on a map: distance, walking distance around walls, line of sight and possible cover.",
            json!({
                "map": text(PAGE_ARG),
                "from": text("A square such as C4, or the page ID of an object on the map."),
                "to": text("A square such as C4, or the page ID of an object on the map."),
                "campaign": campaign_if_any(),
            }),
            vec!["map", "from", "to"],
            true,
        ),
        (
            "roll",
            "Roll plain dice. Use it for anything roll_action does not cover, and whenever you want chance to decide something unforeseen, such as whether the baker is still awake: settle what each result means first. The results are final.",
            json!({
                "campaign": campaign(),
                "rolls": list_of(json!({"type": "object", "properties": {
                    "reason": text("Who or what this is for, and what success and failure mean."),
                    "dice": text("Dice such as 1d20+5 or 2d6+3."),
                    "advantage": choice(&["none", "advantage", "disadvantage"], "For d20 rolls."),
                    "target": number("The number to reach. The result then says whether it succeeds."),
                }, "required": ["reason", "dice"], "additionalProperties": false}), "One or more rolls."),
            }),
            vec!["campaign", "rolls"],
            false,
        ),
        (
            "roll_action",
            "Play what creatures do: move, attack, check, save or cast a spell. Actions are played in order, each with everyone as the ones before left them, so put everything up to the next decision of a player into one call: the hero's turn, then the turns of the creatures that follow. Say with if_works and if_fails what follows from a roll, so that you need no second call for it. Bonuses, Armor Class, conditions, resistances, distance and cover come from the pages and the live map, and the answer explains them. A hit also rolls its damage and takes it off the target's hit points. A spell takes its slot, heals, sets its condition and starts concentration where its page says so. Whoever falls stops acting and is not attacked again. The results are final.",
            json!({
                "campaign": campaign(),
                "actions": list_of(json!({"type": "object", "properties": {
                    "reason": text("In English, in under 15 words: what is tried, and what success and failure mean."),
                    "kind": choice(&["attack", "check", "save", "spell", "move", "other"], "What it is. move only moves; other needs no check and only has its changes, such as giving inspiration or healing with Second Wind."),
                    "actor": {"type": ["string", "array"], "items": {"type": "string"}, "description": "The page of whoever attacks, tries, saves or casts; a list for a save or check that several make."},
                    "changes": change("What the action costs or brings with it whatever the dice say, before the roll, such as {\"add\": {\"resources.rage\": -1, \"conditions\": \"raging\"}}. For the actor unless it names a page."),
                    "move_to": text("A square such as C4 to move to first, on the live map the actor is on. You are told if it is too far."),
                    "target": {"type": ["string", "array"], "items": {"type": "string"}, "description": "The page of whoever is attacked or affected; a list for a spell or breath that affects several, who then share one damage roll."},
                    "attack": text("Which of the actor's attacks or save_actions to use; the first attack by default."),
                    "times": number("How often to repeat this attack, such as 2 for Multiattack."),
                    "spell": text("The spell's page, such as guide:fireball."),
                    "slot": number("The level of the spell slot; the spell's own by default. 0 for a ritual or another free casting."),
                    "skill": text("The skill for a check, in English, such as stealth."),
                    "ability": text("The ability for a save or a plain check, such as dex."),
                    "dc": number("The difficulty of a check or save: 10 easy, 15 medium, 20 hard. For an attack it replaces the Armor Class."),
                    "advantage": edge(),
                    "cover": choice(&["none", "half", "three-quarters", "total"], "Replaces what the map shows."),
                    "distance": number("Feet to the target. Replaces what the map shows."),
                    "bonus": number("Extra bonus or penalty to the d20 roll."),
                    "extra_damage": text("Extra damage dice such as 1d6, for Sneak Attack and the like."),
                    "use": text("The name of a trait of the actor that the player has chosen to use, such as Divine Smite: with an attack if they said so before, or with kind other if they were asked after the hit. none if they have said they want no such offer now."),
                    "damage_twice": {"type": "boolean", "description": "true to roll the damage twice and keep the better, as with Savage Attacker."},
                    "damage": text("For a save: what those who fail suffer, such as 6d6 fire, rolled once for all. Those who succeed take half."),
                    "half_on_save": {"type": "boolean", "description": "false if those who succeed take none of it."},
                    "apply_damage": {"type": "boolean", "description": "false to only roll the damage, when something may still change it."},
                    "if_works": change("What follows if the attack hits, the spell takes hold, or the check or save succeeds, such as {\"add\": {\"conditions\": \"grappled\"}}. For each target it worked on unless it names a page, or for the actor of a check or save."),
                    "if_fails": change("The same for when it does not."),
                    "next_turn": {"type": "boolean", "description": "true to end the turn in the fight after this action. Set it on the last action of each turn."}
                }, "required": ["reason", "kind", "actor"], "additionalProperties": false}), "One or more actions, in order."),
            }),
            vec!["campaign", "actions"],
            false,
        ),
        (
            "fight",
            "Keep the turns of a fight. start rolls initiative for everyone in who, the same creatures together, and says whose turn it is. next ends the turn and says who follows, with their traits. The rules apply to each turn in order, but one answer to the players can cover several turns, up to the next player who has not said what they do. join and leave change who takes part. show repeats the order. end closes the fight, deletes the creatures in who that are dead or gone for good, and lists what is left to tidy up.",
            json!({
                "campaign": campaign(),
                "action": choice(&["start", "next", "join", "leave", "show", "end"], "What to do."),
                "who": pages("Page IDs in the campaign notes: who fights, joins, leaves or is gone."),
                "advantage": pages("Those with Advantage on initiative, for start and join."),
                "surprised": pages("Those caught by surprise, who have Disadvantage on initiative."),
            }),
            vec!["campaign", "action"],
            false,
        ),
    ]
}

/// The tool list as MCP describes it.
pub fn list() -> Value {
    definitions()
        .into_iter()
        .map(|(name, about, properties, required, reads)| {
            json!({
                "name": name,
                "description": about,
                "inputSchema": {
                    "type": "object",
                    "properties": properties,
                    "required": required,
                    "additionalProperties": false,
                },
                "annotations": {"readOnlyHint": reads, "destructiveHint": name == "delete_page", "openWorldHint": false},
            })
        })
        .collect()
}

struct Args<'a>(&'a Map<String, Value>);

impl Args<'_> {
    fn opt(&self, key: &str) -> Option<&str> {
        self.0.get(key).and_then(Value::as_str).filter(|s| !s.trim().is_empty())
    }

    fn need(&self, key: &str) -> Result<&str> {
        self.opt(key).ok_or_else(|| Error(format!("\"{key}\" is missing")))
    }

    fn int(&self, key: &str) -> Option<i64> {
        self.0
            .get(key)
            .and_then(|v| v.as_i64().or_else(|| v.as_str()?.trim().parse().ok()))
    }

    /// A list of strings, or one string on its own.
    fn strings(&self, key: &str) -> Vec<String> {
        match self.0.get(key) {
            Some(Value::String(s)) if !s.trim().is_empty() => vec![s.clone()],
            Some(Value::Array(list)) => list.iter().filter_map(Value::as_str).map(str::to_string).collect(),
            _ => vec![],
        }
    }

    /// A list of 1 to 20 objects, each with its reason.
    fn items(&self, key: &str) -> Result<Vec<Args<'_>>> {
        let list: Vec<Args> = self
            .0
            .get(key)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_object)
            .map(Args)
            .collect();
        if !(1..=20).contains(&list.len()) {
            return Err(format!("\"{key}\" must be a list of 1 to 20 objects").into());
        }
        for item in &list {
            item.need("reason")?;
        }
        Ok(list)
    }

    fn map(&self, key: &str) -> Result<Option<Map<String, Value>>> {
        match self.0.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::Object(m)) => Ok(Some(m.clone())),
            _ => Err(format!("\"{key}\" must be an object").into()),
        }
    }
}

/// Run a tool and log the call. Calls that name a campaign are numbered in it.
pub async fn call<D: Db>(ctx: &Ctx<'_, D>, name: &str, args: &Value) -> Result<String> {
    let all = definitions();
    let Some((_, _, properties, required, _)) = all.into_iter().find(|d| d.0 == name) else {
        return Err(format!("there is no tool \"{name}\"").into());
    };
    let mut given = args.as_object().cloned().unwrap_or_default();
    // Some agents send nested values as JSON text.
    for (key, value) in &mut given {
        let nested = matches!(properties[key]["type"].as_str(), Some("object" | "array"));
        if let (true, Some(Ok(parsed))) = (nested, value.as_str().map(serde_json::from_str::<Value>)) {
            *value = parsed;
        }
    }
    if name == "open_game" && given.get("campaign").and_then(Value::as_str).is_none_or(str::is_empty) {
        // So that the call is logged with the campaign it opens.
        if let Some(last) = campaigns(ctx).await?.first() {
            given.insert("campaign".into(), last["id"].clone());
        }
    }
    let campaign = match given.get("campaign").and_then(Value::as_str).filter(|c| !c.is_empty()) {
        Some(id) => {
            let row = store::campaign(ctx, id).await?;
            row["id"].as_str().unwrap_or("").to_string()
        }
        None => String::new(),
    };
    let check = || {
        for key in given.keys() {
            if properties.get(key).is_none() {
                let known: Vec<String> = properties
                    .as_object()
                    .into_iter()
                    .flatten()
                    .map(|p| p.0.clone())
                    .collect();
                return Err(Error(format!(
                    "{name} has no argument \"{key}\"; it takes {}",
                    known.join(", ")
                )));
            }
        }
        for key in &required {
            if given.get(*key).is_none_or(|v| v.is_null() || *v == "") {
                return Err(Error(format!("\"{key}\" is missing")));
            }
        }
        Ok(())
    };
    if campaign.is_empty() {
        check()?;
        return run(ctx, name, &Args(&given), "", None).await;
    }
    let mut logged = given.clone();
    logged.remove("campaign");
    let reason = logged.remove("reason");
    let rows = ctx
        .db
        .query(stmt(
            "INSERT INTO call_log (campaign, seq, tool, args, reason, at, user)
             SELECT ?1, coalesce(max(seq), 0) + 1, ?2, ?3, ?4, ?5, ?6 FROM call_log WHERE campaign = ?1 RETURNING seq",
            vec![
                campaign.as_str().into(),
                name.into(),
                Value::Object(logged).to_string().into(),
                reason.unwrap_or_default(),
                ctx.now.as_str().into(),
                ctx.user.email.as_str().into(),
            ],
        ))
        .await?;
    let seq = rows.first().and_then(|r| r["seq"].as_i64());
    let result = match check() {
        Ok(()) => run(ctx, name, &Args(&given), &campaign, seq).await,
        Err(e) => Err(e),
    };
    let (shown, failed) = match &result {
        Ok(t) => (t.as_str(), 0),
        Err(e) => (e.0.as_str(), 1),
    };
    ctx.db
        .batch(vec![
            stmt(
                "UPDATE call_log SET result = ?, failed = ? WHERE campaign = ? AND seq = ?",
                vec![shown.into(), failed.into(), campaign.as_str().into(), seq.into()],
            ),
            stmt(
                "UPDATE campaigns SET played = ? WHERE id = ?",
                vec![ctx.now.as_str().into(), campaign.as_str().into()],
            ),
        ])
        .await?;
    result
}

async fn run<D: Db>(ctx: &Ctx<'_, D>, name: &str, args: &Args<'_>, campaign: &str, seq: Option<i64>) -> Result<String> {
    match name {
        "open_game" => open_game(ctx, args, campaign).await,
        "start_campaign" => start_campaign(ctx, args).await,
        "search" => search(ctx, args, campaign).await,
        "read_page" => read_pages(ctx, args, campaign).await,
        "save_event" => save_event(ctx, args, campaign, seq).await,
        "write_page" => write_page(ctx, args, campaign, seq).await,
        "update_stats" => update_stats(ctx, args, campaign, seq).await,
        "copy_page" => copy_page(ctx, args, campaign, seq).await,
        "delete_page" => delete_page(ctx, args, campaign, seq).await,
        "view_map" => view_map(ctx, args, campaign).await,
        "edit_map" => edit_map(ctx, args, campaign, seq).await,
        "measure" => measure(ctx, args, campaign).await,
        "roll" => {
            let rolls = args.items("rolls")?;
            let done: Result<Vec<String>> = rolls.iter().map(|r| roll(r)).collect();
            Ok(numbered(done?))
        }
        "roll_action" => {
            let actions: Vec<Value> = args.items("actions")?.into_iter().map(|a| a.0.clone().into()).collect();
            action::run(ctx, campaign, seq, &actions).await
        }
        "fight" => {
            let call = fight::Call {
                action: args.need("action")?,
                who: args.strings("who"),
                advantage: args.strings("advantage"),
                surprised: args.strings("surprised"),
                campaign,
                seq,
            };
            fight::run(ctx, call).await
        }
        _ => Err(format!("there is no tool \"{name}\"").into()),
    }
}

/// Those of this user, the one played last first.
async fn campaigns<D: Db>(ctx: &Ctx<'_, D>) -> Result<Vec<crate::Row>> {
    ctx.db
        .query(stmt(
            "SELECT * FROM campaigns WHERE owner = ? ORDER BY played DESC, created DESC",
            vec![ctx.user.email.as_str().into()],
        ))
        .await
}

/// Everything a DM needs before the first word, so that players do not wait for one lookup after another.
async fn open_game<D: Db>(ctx: &Ctx<'_, D>, args: &Args<'_>, campaign: &str) -> Result<String> {
    let mut guide = String::new();
    let mut wanted = vec![
        "dungeon-mastering".to_string(),
        "craft/speaking".into(),
        "craft/running-fights".into(),
        "craft/sessions".into(),
    ];
    wanted.extend(args.opt("language").map(|l| format!("craft/playing-in-{}", slug(l))));
    for name in wanted {
        if let Some(p) = store::load(ctx.db, GUIDE, &name).await? {
            guide += &format!("# {}\nPage: {}\n\n{}\n\n---\n\n", p.title, p.reference(), p.body);
        }
    }
    let rows = campaigns(ctx).await?;
    let get = |r: &crate::Row, k: &str| r.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let others: Vec<String> = rows
        .iter()
        .filter(|r| r["id"] != campaign)
        .map(|r| format!("- {}: {}. {}", get(r, "id"), get(r, "title"), get(r, "summary")))
        .collect();
    let mut choose = String::new();
    if !others.is_empty() {
        choose += &format!(
            "# Other campaigns\nTo continue one of these instead, call open_game with its ID.\n{}\n\n",
            others.join("\n")
        );
    }
    let stories = ctx
        .db
        .query(stmt(
            "SELECT * FROM pages WHERE scope = ? AND type = 'story' AND deleted = 0 ORDER BY slug",
            vec![STORIES.into()],
        ))
        .await?;
    let stories: Vec<Page> = stories.iter().map(Page::from_row).collect();
    choose += &format!(
        "# Stories for a new game\nStart one with start_campaign, or make up your own.\n{}\n",
        listing(&stories)
    );
    if campaign.is_empty() {
        return Ok(format!(
            "{guide}# No game yet\nThere is no campaign to continue.\n\n{choose}"
        ));
    }
    let room = LONGEST_READ.saturating_sub(guide.len() + choose.len());
    let (pages, left) = shown(
        ctx,
        campaign,
        latest_pages(ctx, campaign).await?,
        room,
        &mut HashSet::new(),
    )
    .await?;
    let mut out = format!(
        "{guide}# The campaign played last: {campaign}\nPass this ID to every call. These are its pages that matter now.\n\n---\n\n{}\n---\n\n",
        pages.join("\n---\n\n")
    );
    if store::load(ctx.db, campaign, fight::PAGE).await?.is_some() {
        let call = fight::Call {
            action: "show",
            who: vec![],
            advantage: vec![],
            surprised: vec![],
            campaign,
            seq: None,
        };
        out += &format!("# A fight is going on\n{}\n\n", fight::run(ctx, call).await?);
    }
    if !left.is_empty() {
        out += &format!(
            "# Other pages of the campaign\nRead them when they come up: {}\n\n",
            left.join(", ")
        );
    }
    Ok(out + &choose)
}

/// A campaign's pages, those that the next scene is most likely to need first. Events show on the others.
async fn latest_pages<D: Db>(ctx: &Ctx<'_, D>, campaign: &str) -> Result<Vec<Page>> {
    let rows = ctx
        .db
        .query(stmt(
            "SELECT * FROM pages WHERE scope = ? AND deleted = 0 AND type NOT IN (?, 'fight') ORDER BY slug",
            vec![campaign.into(), EVENT.into()],
        ))
        .await?;
    let pages: Vec<Page> = rows.iter().map(Page::from_row).collect();
    let number = |p: &Page| p.stats[SESSION].as_i64().unwrap_or(0);
    let session = pages.iter().filter(|p| p.kind == SESSION).max_by_key(|p| number(p));
    // Heroes in play have a situation; the others are still on offer.
    let playing = |p: &Page| p.kind == "character" && !p.now.is_empty();
    let anyone = pages.iter().any(playing);
    let hero = |p: &Page| if anyone { playing(p) } else { p.kind == "character" };
    let maps: HashSet<&str> = pages
        .iter()
        .filter(|p| hero(p))
        .filter_map(|p| p.stats["position"]["map"].as_str())
        .collect();
    let recent = ctx
        .db
        .query(stmt(
            "SELECT * FROM pages WHERE scope = ? AND type = ? AND deleted = 0 ORDER BY id DESC LIMIT 6",
            vec![campaign.into(), EVENT.into()],
        ))
        .await?;
    let mut near: Vec<String> = session.map_or(vec![], |s| links(&format!("{} {}", s.now, s.body)));
    near.extend(pages.iter().filter(|p| p.slug == CAMPAIGN).flat_map(|p| links(&p.body)));
    near.extend(recent.iter().map(Page::from_row).flat_map(|e| links(&e.body)));
    let near: Vec<String> = near
        .iter()
        .filter_map(|l| store::resolve(campaign, l).ok())
        .map(|(_, slug)| slug)
        .collect();
    let rank = |p: &Page| {
        if p.slug == CAMPAIGN {
            0
        } else if session.is_some_and(|s| s.slug == p.slug) {
            1
        } else if hero(p) {
            2
        } else if maps.contains(p.slug.as_str()) {
            3
        } else if let Some(i) = near.iter().position(|n| *n == p.slug) {
            10 + i
        } else if p.kind == "thread" {
            1000
        } else {
            2000
        }
    };
    let mut ranked: Vec<(usize, Page)> = pages.iter().map(|p| (rank(p), p.clone())).collect();
    ranked.sort_by_key(|(rank, _)| *rank);
    Ok(ranked.into_iter().map(|(_, p)| p).collect())
}

/// As many pages as fit, and the names of the rest.
async fn shown<D: Db>(
    ctx: &Ctx<'_, D>,
    campaign: &str,
    pages: Vec<Page>,
    room: usize,
    seen: &mut HashSet<String>,
) -> Result<(Vec<String>, Vec<String>)> {
    let (mut out, mut left, mut length) = (vec![], vec![], 0);
    for page in pages {
        if !left.is_empty() {
            left.push(page.reference());
            continue;
        }
        let before = seen.clone();
        let text = show_page(ctx, &page, campaign, seen).await?;
        if length + text.len() > room && (length > 0 || room < LONGEST_READ) {
            *seen = before;
            left.push(page.reference());
            continue;
        }
        length += text.len();
        out.push(text);
    }
    Ok((out, left))
}

const FIRST: &[&str] = &[
    "amber",
    "ancient",
    "autumn",
    "bold",
    "brave",
    "bright",
    "bronze",
    "calm",
    "clever",
    "copper",
    "coral",
    "crimson",
    "distant",
    "eager",
    "early",
    "emerald",
    "frozen",
    "gentle",
    "golden",
    "hidden",
    "hollow",
    "humble",
    "iron",
    "ivory",
    "jolly",
    "lively",
    "lonely",
    "lucky",
    "marble",
    "merry",
    "misty",
    "noble",
    "patient",
    "proud",
    "purple",
    "quiet",
    "rapid",
    "rusty",
    "scarlet",
    "secret",
    "silent",
    "silver",
    "sleepy",
    "stormy",
    "sunny",
    "velvet",
    "wandering",
    "wild",
];
const SECOND: &[&str] = &[
    "badger", "bear", "beaver", "crane", "crow", "deer", "dolphin", "eagle", "falcon", "ferret", "fox", "frog", "goat",
    "goose", "hare", "hawk", "hedgehog", "heron", "horse", "lizard", "lynx", "magpie", "marten", "mole", "moose",
    "otter", "owl", "panther", "pigeon", "rabbit", "raven", "robin", "salmon", "seal", "sparrow", "squirrel", "stork",
    "swan", "tiger", "toad", "trout", "turtle", "walrus", "weasel", "whale", "wolf", "wombat", "wren",
];
const THIRD: &[&str] = &[
    "anchor", "anvil", "arrow", "banner", "basket", "bell", "bridge", "candle", "castle", "chimney", "cloak",
    "compass", "crown", "drum", "feather", "flute", "forest", "garden", "goblet", "hammer", "harbor", "helmet",
    "island", "kettle", "key", "ladder", "lantern", "meadow", "mill", "mirror", "mountain", "needle", "orchard",
    "pepper", "quill", "river", "saddle", "shield", "spindle", "thimble", "torch", "tower", "tunnel", "valley",
    "wagon", "whistle", "window", "winter",
];

async fn start_campaign<D: Db>(ctx: &Ctx<'_, D>, args: &Args<'_>) -> Result<String> {
    let story = match args.opt("story") {
        Some(s) => {
            let wanted = if s.contains(':') {
                s.to_string()
            } else {
                format!("{STORIES}:{s}")
            };
            Some(store::find(ctx.db, "", &wanted).await?)
        }
        None => None,
    };
    let pick = |words: &[&'static str]| -> Result<&'static str> { Ok(words[die(words.len() as u32)? as usize - 1]) };
    for _ in 0..20 {
        let id = format!("{}-{}-{}", pick(FIRST)?, pick(SECOND)?, pick(THIRD)?);
        let taken = ctx
            .db
            .query(stmt("SELECT 1 FROM campaigns WHERE id = ?", vec![id.as_str().into()]))
            .await?;
        if !taken.is_empty() {
            continue;
        }
        let mut out = format!("Started. The campaign's ID is {id}. Pass it to every call from now on.");
        let (page, mut parts) = opening_pages(ctx, args, &id, story.as_ref()).await?;
        out += " The page \"campaign\" holds the checklist for ending a session.";
        let mut logged = args.0.clone();
        let reason = logged.remove("reason");
        let mut stmts = vec![
            stmt(
                "INSERT INTO campaigns (id, owner, title, summary, story, created, played) VALUES (?, ?, ?, ?, ?, ?, ?)",
                vec![
                    id.as_str().into(),
                    ctx.user.email.as_str().into(),
                    args.need("title")?.into(),
                    args.need("summary")?.into(),
                    story.as_ref().map(Page::reference).into(),
                    ctx.now.as_str().into(),
                    ctx.now.as_str().into(),
                ],
            ),
            stmt(
                "INSERT INTO call_log (campaign, seq, tool, args, reason, result, at, user) VALUES (?, 1, 'start_campaign', ?, ?, ?, ?, ?)",
                vec![
                    id.as_str().into(),
                    Value::Object(logged).to_string().into(),
                    reason.unwrap_or_default(),
                    out.as_str().into(),
                    ctx.now.as_str().into(),
                    ctx.user.email.as_str().into(),
                ],
            ),
        ];
        for p in parts.iter().chain([&page]) {
            stmts.extend(store::save(ctx, p, None, Some(1), "copy", "play"));
        }
        ctx.db.batch(stmts).await?;
        if let Some(s) = &story {
            // The story itself first, then its parts in the order in which it mentions them.
            let main = parts.iter().find(|p| p.slug == s.slug);
            let named = main.map_or(vec![], |p| links(&p.body));
            parts.sort_by_key(|p| {
                let at = named.iter().position(|n| *n == p.slug);
                (p.slug != s.slug, at.unwrap_or(usize::MAX))
            });
            let (pages, left) = shown(ctx, &id, parts, LONGEST_READ, &mut HashSet::new()).await?;
            out += &format!(
                " The story is now in the campaign notes, yours to change:\n\n---\n\n{}",
                pages.join("\n---\n\n")
            );
            if !left.is_empty() {
                out += &format!(
                    "\n---\n\nNot shown, to read when they come up, or while the players choose their heroes: {}\n",
                    left.join(", ")
                );
            }
        }
        return Ok(out);
    }
    Err("could not find a free campaign ID, try again".into())
}

/// The campaign's own page, and its copy of the story with links that stay inside the campaign.
async fn opening_pages<D: Db>(
    ctx: &Ctx<'_, D>,
    args: &Args<'_>,
    id: &str,
    story: Option<&Page>,
) -> Result<(Page, Vec<Page>)> {
    const LIST: &str = "end_of_session";
    let mut checklist = store::load(ctx.db, GUIDE, "craft/sessions")
        .await?
        .map_or(Value::Null, |p| p.stats[LIST].clone());
    let mut parts = vec![];
    let mut stats = json!({});
    let mut body = String::new();
    if let Some(s) = story {
        parts = whole_story(ctx, STORIES, &s.slug).await?;
        let here = format!("{STORIES}:{}", s.slug);
        for p in &mut parts {
            p.source = Some(p.reference());
            p.scope = id.into();
            for end in ["/", "]]", "|"] {
                p.body = p.body.replace(&format!("[[{here}{end}"), &format!("[[{}{end}", s.slug));
            }
            let objects = p.stats.pointer_mut("/map/objects").and_then(Value::as_array_mut);
            for o in objects.into_iter().flatten() {
                if let Some(rest) = o["page"].as_str().and_then(|n| n.strip_prefix(&format!("{STORIES}:")))
                    && rest.starts_with(&s.slug)
                {
                    o["page"] = rest.to_string().into();
                }
            }
            if p.slug == s.slug {
                stats = std::mem::replace(&mut p.stats, json!({}));
            }
        }
        body = format!("Story: [[{}]].", s.slug);
        // What the story asks comes on top of what every session needs.
        if let (Some(all), Some(own)) = (checklist.as_object_mut(), stats[LIST].as_object()) {
            all.extend(own.clone());
        }
    }
    if checklist.is_object() {
        stats[LIST] = checklist;
    }
    let page = Page {
        scope: id.into(),
        slug: "campaign".into(),
        title: args.need("title")?.into(),
        kind: "campaign".into(),
        summary: args.need("summary")?.into(),
        body,
        now: String::new(),
        stats,
        source: None,
    };
    Ok((page, parts))
}

fn listing(pages: &[Page]) -> String {
    pages
        .iter()
        .map(|p| format!("- {} | {} ({}): {}", p.reference(), p.title, p.kind, p.summary))
        .collect::<Vec<_>>()
        .join("\n")
}

async fn search<D: Db>(ctx: &Ctx<'_, D>, args: &Args<'_>, campaign: &str) -> Result<String> {
    let book = args.need("book")?;
    let scope = match book {
        STORIES if !campaign.is_empty() => {
            return Err("this campaign has its own copy of its story in the campaign notes, so search the book campaign. To look for another story, leave out \"campaign\"".into());
        }
        GUIDE | STORIES => book,
        CAMPAIGN if campaign.is_empty() => return Err("searching campaign notes needs the \"campaign\" ID".into()),
        CAMPAIGN => campaign,
        _ => return Err("\"book\" must be guide, stories or campaign".into()),
    };
    let mut filters = vec![];
    for f in args.0.get("filters").and_then(Value::as_array).into_iter().flatten() {
        let op = match f["op"].as_str().unwrap_or("=") {
            "=" | "==" => "=",
            "!=" => "<>",
            "<" => "<",
            "<=" => "<=",
            ">" => ">",
            ">=" => ">=",
            other => return Err(format!("unknown op \"{other}\"").into()),
        };
        filters.push((f["stat"].as_str().unwrap_or("").to_string(), op, f["value"].clone()));
    }
    let query = args.opt("query").unwrap_or("");
    let kind = args.opt("type").map(slug);
    let limit = args.int("limit").unwrap_or(10).clamp(1, 50);
    let wanted = store::Search {
        scope,
        query,
        kind: kind.as_deref(),
        filters: &filters,
        limit,
    };
    let (pages, total) = store::search(ctx.db, &wanted).await?;
    if pages.is_empty() {
        let mut out = format!("Nothing found in {book}.");
        let kinds = ctx
            .db
            .query(stmt(
                "SELECT type, count(*) AS n FROM pages WHERE scope = ? AND deleted = 0 GROUP BY type ORDER BY n DESC",
                vec![scope.into()],
            ))
            .await?;
        let kinds: Vec<String> = kinds
            .iter()
            .map(|r| format!("{} ({})", r["type"].as_str().unwrap_or("?"), r["n"]))
            .collect();
        if !kinds.is_empty() {
            out += &format!(" It has these types of pages: {}.", kinds.join(", "));
        }
        if book == GUIDE {
            out += " The guide is in English, so use English terms.";
        }
        return Ok(out);
    }
    let mut out = listing(&pages);
    if total > pages.len() as i64 {
        out += &format!("\n{} of {total} results shown.", pages.len());
    }
    Ok(out)
}

/// Stats without the map, which view_map draws better than JSON does.
fn shown_stats(page: &Page) -> String {
    let mut stats = page.stats.clone();
    if let Some(m) = stats.as_object_mut() {
        m.remove("map");
    }
    if stats.as_object().is_none_or(Map::is_empty) {
        String::new()
    } else {
        stats.to_string()
    }
}

/// A story's page and all its parts.
async fn whole_story<D: Db>(ctx: &Ctx<'_, D>, scope: &str, name: &str) -> Result<Vec<Page>> {
    let below = format!("{name}/");
    let rows = ctx
        .db
        .query(stmt(
            "SELECT * FROM pages WHERE scope = ? AND (slug = ? OR substr(slug, 1, ?) = ?) AND deleted = 0 ORDER BY slug",
            vec![scope.into(), name.into(), below.len().into(), below.as_str().into()],
        ))
        .await?;
    Ok(rows.iter().map(Page::from_row).collect())
}

/// Clients cut long answers down to a useless start; Claude Code does it at
/// about 50 kB. What does not fit is listed instead, to be read next.
const LONGEST_READ: usize = 40_000;

async fn read_pages<D: Db>(ctx: &Ctx<'_, D>, args: &Args<'_>, campaign: &str) -> Result<String> {
    let wanted = args.strings("pages");
    let mut out = vec![];
    let mut found = 0;
    let mut seen = HashSet::new();
    let mut length = 0;
    let mut left = vec![];
    for name in &wanted {
        let pages = match name.trim().strip_suffix("/*") {
            Some(story) => {
                let (scope, story) = store::resolve(campaign, story)?;
                let pages = whole_story(ctx, &scope, &story).await?;
                if pages.is_empty() {
                    Err(Error(format!("there are no pages under \"{name}\"")))
                } else {
                    Ok(pages)
                }
            }
            None => store::find(ctx.db, campaign, name).await.map(|p| vec![p]),
        };
        match pages {
            Ok(pages) => {
                found += pages.len();
                if !left.is_empty() {
                    left.extend(pages.iter().map(Page::reference));
                    continue;
                }
                let room = LONGEST_READ.saturating_sub(length);
                let (texts, more) = shown(ctx, campaign, pages, room, &mut seen).await?;
                length += texts.iter().map(String::len).sum::<usize>();
                out.extend(texts);
                left = more;
            }
            Err(e) => out.push(format!("Error: {}", e.0)),
        }
    }
    if found == 0 {
        let problem = out.join("\n");
        let problem = problem.trim_start_matches("Error: ");
        return Err(if problem.is_empty() {
            "\"pages\" must be a list of page IDs"
        } else {
            problem
        }
        .into());
    }
    if !left.is_empty() {
        out.push(format!(
            "The answer would be too long, so these pages are not shown. Read those you need in another call: {}\n",
            left.join(", ")
        ));
    }
    Ok(out.join("\n---\n\n"))
}

/// `seen` holds the events already shown in the same answer.
async fn show_page<D: Db>(ctx: &Ctx<'_, D>, page: &Page, campaign: &str, seen: &mut HashSet<String>) -> Result<String> {
    let mut out = format!(
        "# {} ({})\nPage: {}\nSummary: {}\n",
        page.title,
        page.kind,
        page.reference(),
        page.summary
    );
    if let Some(source) = &page.source {
        out += &format!("Copied from: {source}\n");
    }
    if !page.now.is_empty() {
        out += &format!("Now: {}\n", page.now);
    }
    if !page.body.is_empty() {
        out += &format!("\n{}\n", page.body);
    }
    let stats = shown_stats(page);
    if !stats.is_empty() {
        out += &format!("\nStats: {stats}\n");
    }
    if !page.stats["map"].is_null() {
        out += &format!("\n{}\n", draw(ctx, page).await?);
    }
    if !store::is_shared(&page.scope) && page.kind != EVENT {
        // A session's record is whole; elsewhere the latest are enough.
        let limit = if page.kind == SESSION { 100 } else { 10 };
        let (events, total) = store::events(ctx.db, page, limit).await?;
        if !events.is_empty() {
            out += "\nWhat happened, oldest first:\n";
            if total > events.len() as i64 {
                out += &format!(
                    "({} earlier ones not shown; search the campaign with type: event)\n",
                    total - events.len() as i64
                );
            }
            let mut above = 0;
            for e in &events {
                if seen.insert(e.slug.clone()) {
                    out += &format!("- Session {}: {}\n", e.stats["session"], e.summary);
                } else {
                    above += 1;
                }
            }
            if above > 0 {
                out += &format!("- {above} more, already listed above under other pages\n");
            }
        }
    }
    let back = store::backlinks(ctx.db, campaign, page).await?;
    if !back.is_empty() {
        out += &format!("\nLinked from: {}\n", back.join(", "));
    }
    Ok(out)
}

/// Pages in the shared books cannot change during play.
async fn own_page<D: Db>(ctx: &Ctx<'_, D>, campaign: &str, name: &str) -> Result<Page> {
    let page = store::find(ctx.db, campaign, name).await?;
    if store::is_shared(&page.scope) {
        return Err(format!(
            "{} is in a shared book and cannot change during play; use copy_page to bring it into the campaign",
            page.reference()
        )
        .into());
    }
    Ok(page)
}

async fn save_event<D: Db>(ctx: &Ctx<'_, D>, args: &Args<'_>, campaign: &str, seq: Option<i64>) -> Result<String> {
    let what = args.need("what")?.trim();
    let session = store::session(ctx.db, campaign).await?;
    let mut table = Table::new(campaign);
    let mut involved: Vec<String> = vec![];
    let mut add = |slug: &str| {
        if !involved.iter().any(|s| s == slug) {
            involved.push(slug.to_string());
        }
    };
    let (mut said, mut numbers) = (vec![], vec![]);
    let changes = args.0.get("changes").and_then(Value::as_array);
    for c in changes.into_iter().flatten() {
        let page = own_page(ctx, campaign, c["page"].as_str().unwrap_or("")).await?;
        let page = table.find(ctx, &page.slug).await?;
        let after = table.edit(&page);
        let given = |key: &str| c[key].as_str().map(str::trim).filter(|s| !s.is_empty());
        let stats = change_stats(&mut after.stats, c)?;
        if let Some(now) = given("now") {
            after.now = now.to_string();
            said.push(page.slug.clone());
        } else if stats.is_empty() && given("summary").is_none() {
            return Err(format!("the change to {} needs \"now\" or stats to change", page.slug).into());
        }
        if !stats.is_empty() {
            numbers.push(format!("{}: {}", page.title, stats.join("; ")));
        }
        if let Some(summary) = given("summary") {
            after.summary = summary.to_string();
        }
        add(&page.slug);
    }
    for name in args.strings("involved") {
        add(&store::find(ctx.db, campaign, &name).await?.reference());
    }
    if involved.is_empty() {
        return Err("\"involved\" must name at least one page".into());
    }
    let rows = ctx
        .db
        .query(stmt(
            "SELECT count(*) AS n FROM pages WHERE scope = ? AND substr(slug, 1, 6) = 'event-'",
            vec![campaign.into()],
        ))
        .await?;
    let mut n = rows.first().and_then(|r| r["n"].as_i64()).unwrap_or(0) + 1;
    while store::load(ctx.db, campaign, &format!("event-{n}")).await?.is_some() {
        n += 1;
    }
    let links: Vec<String> = involved.iter().map(|s| format!("[[{s}]]")).collect();
    let event = Page {
        scope: campaign.into(),
        slug: format!("event-{n}"),
        title: format!("Event {n}"),
        kind: EVENT.into(),
        summary: what.into(),
        body: format!("Involved: {}.", links.join(", ")),
        now: String::new(),
        stats: json!({"session": session}),
        source: None,
    };
    let mut stmts = store::save(ctx, &event, None, seq, "event", "play");
    stmts.extend(table.save(ctx, seq, "change"));
    ctx.db.batch(stmts).await?;
    let mut out = format!(
        "Saved {} of session {session}. It shows on {}.",
        event.slug,
        involved.join(", ")
    );
    let changed = table.changed();
    if !changed.is_empty() {
        if !said.is_empty() {
            out += &format!(" Now is up to date on {}.", said.join(", "));
        }
        for line in numbers {
            out += &format!("\n{line}");
        }
        for warning in jev::check(ctx, &changed, seq).await? {
            out += &format!("\n{warning}");
        }
    }
    Ok(out + AFTERWARDS)
}

/// Agents like to sum up once more after the last call, and the players would hear it. But what they wrote
/// between a roll and this call, the players did not hear.
const AFTERWARDS: &str = "\nIf you rolled in this turn, tell the players the result now, even if you wrote it before this call: words between two calls do not reach them. Otherwise end with only the question to them, and repeat nothing.";

async fn write_page<D: Db>(ctx: &Ctx<'_, D>, args: &Args<'_>, campaign: &str, seq: Option<i64>) -> Result<String> {
    let id = args
        .opt("page")
        .or(args.opt("title"))
        .ok_or("pass \"page\" to change a page, or \"title\" for a new one")?;
    let (scope, name) = match args.opt("page") {
        Some(p) => store::resolve(campaign, p)?,
        None => (campaign.to_string(), slug(id)),
    };
    if store::is_shared(&scope) {
        own_page(ctx, campaign, id).await?;
    }
    if name.is_empty() {
        return Err("the title needs at least one letter or digit".into());
    }
    let before = store::load(ctx.db, &scope, &name).await?;
    if before.is_some() && args.opt("page").is_none() {
        return Err(format!(
            "there already is a page \"{name}\"; pass page: \"{name}\" to change it, or use another title"
        )
        .into());
    }
    let old = |f: fn(&Page) -> &String| before.as_ref().map(|p| f(p).clone());
    let field = |key: &str, old: Option<String>| {
        args.opt(key)
            .map(str::to_string)
            .or(old)
            .ok_or_else(|| Error(format!("a new page needs \"{key}\"")))
    };
    let mut body = match args.0.get("text").and_then(Value::as_str) {
        Some(t) => t.trim().to_string(),
        None => old(|p| &p.body).unwrap_or_default(),
    };
    if let Some(more) = args.opt("append") {
        body = format!("{body}\n\n{}", more.trim()).trim().to_string();
    }
    let mut stats = match args.map("stats")? {
        Some(mut new) => {
            // Maps and places on them have their own tools and must not get lost or changed here.
            for key in ["map", "position"] {
                match before.as_ref().and_then(|p| p.stats.get(key)) {
                    Some(old) => new.insert(key.into(), old.clone()),
                    None => new.remove(key),
                };
            }
            new.into()
        }
        None => before.as_ref().map_or(json!({}), |p| p.stats.clone()),
    };
    let kind = slug(&field("type", old(|p| &p.kind))?);
    if kind == EVENT && before.is_none() {
        return Err("use save_event for what happened".into());
    }
    if kind == SESSION && stats[SESSION].is_null() {
        // The session's events are found by this number.
        stats[SESSION] = store::session(ctx.db, campaign).await?.into();
    }
    let page = Page {
        title: field("title", old(|p| &p.title))?,
        kind,
        summary: field("summary", old(|p| &p.summary))?,
        source: before.as_ref().and_then(|p| p.source.clone()),
        scope,
        slug: name,
        body,
        now: match args.0.get("now").and_then(Value::as_str) {
            Some(t) => t.trim().to_string(),
            None => old(|p| &p.now).unwrap_or_default(),
        },
        stats,
    };
    let page = full_links(ctx, campaign, page).await?;
    let action = if before.is_some() { "change" } else { "create" };
    ctx.db
        .batch(store::save(ctx, &page, before.as_ref(), seq, action, "play"))
        .await?;
    let mut out = format!(
        "{} {}.",
        if before.is_some() { "Changed" } else { "Created" },
        page.slug
    );
    let missing = missing_links(ctx, campaign, &page).await?;
    if !missing.is_empty() {
        out += &format!(
            " These links lead to pages that do not exist yet: {}.",
            missing.join(", ")
        );
    }
    let said = |p: &Page| (p.summary.clone(), p.now.clone(), p.body.clone());
    if before.as_ref().is_none_or(|b| said(b) != said(&page)) {
        for warning in jev::check(ctx, &[&page], seq).await? {
            out += &format!("\n{warning}");
        }
    }
    Ok(out)
}

/// Complete links that name a page only by the last part of its ID.
async fn full_links<D: Db>(ctx: &Ctx<'_, D>, campaign: &str, mut page: Page) -> Result<Page> {
    for link in links(&format!("{} {}", page.now, page.body)) {
        let Ok(found) = store::find(ctx.db, campaign, &link).await else {
            continue;
        };
        let full = found.reference();
        if full != link && store::short(&full) == link {
            for field in [&mut page.now, &mut page.body] {
                for end in ["]]", "|"] {
                    *field = field.replace(&format!("[[{link}{end}"), &format!("[[{full}{end}"));
                }
            }
        }
    }
    Ok(page)
}

async fn slugs<D: Db>(ctx: &Ctx<'_, D>, scope: &str) -> Result<Vec<String>> {
    let rows = ctx
        .db
        .query(stmt(
            "SELECT slug FROM pages WHERE scope = ? AND deleted = 0",
            vec![scope.into()],
        ))
        .await?;
    Ok(rows
        .iter()
        .filter_map(|r| r["slug"].as_str())
        .map(str::to_string)
        .collect())
}

async fn missing_links<D: Db>(ctx: &Ctx<'_, D>, campaign: &str, page: &Page) -> Result<Vec<String>> {
    let mut missing = vec![];
    let mut known: Option<Vec<String>> = None;
    for link in links(&format!("{} {}", page.now, page.body)) {
        let found = match store::resolve(campaign, &link) {
            Ok((scope, name)) => store::load(ctx.db, &scope, &name).await?.is_some(),
            Err(_) => false,
        };
        if !found {
            let known = match &known {
                Some(k) => k,
                None => known.insert(slugs(ctx, campaign).await?),
            };
            let near = closest(link.rsplit(':').next().unwrap_or(&link), known, 1);
            missing.push(match near.first() {
                Some(n) => format!("{link} (did you mean {n}?)"),
                None => link,
            });
        }
    }
    Ok(missing)
}

/// Maps and places on them have their own tools, which keep them right.
fn not_maps(path: &str) -> Result<()> {
    match path.split('.').next() {
        Some("map") => Err("change maps with edit_map".into()),
        Some("position") => Err("move creatures with roll_action or edit_map".into()),
        _ => Ok(()),
    }
}

/// The place a dotted name such as `skills.stealth` points to.
fn slot<'a>(stats: &'a mut Value, path: &str) -> Result<(&'a mut Map<String, Value>, String)> {
    not_maps(path)?;
    let mut parts: Vec<&str> = path.split('.').collect();
    let last = parts.pop().unwrap_or("").to_string();
    let mut here = stats;
    for part in parts {
        if !here[part].is_object() {
            if !here[part].is_null() {
                return Err(format!("\"{part}\" in \"{path}\" is not a group of stats").into());
            }
            here[part] = json!({});
        }
        here = &mut here[part];
    }
    let map = here.as_object_mut().ok_or("this page's stats are damaged")?;
    Ok((map, last))
}

fn many(value: Value) -> Vec<Value> {
    match value {
        Value::Array(items) => items,
        one => vec![one],
    }
}

fn set_stats(stats: &mut Value, set: Map<String, Value>) -> Result<Vec<String>> {
    let mut done = vec![];
    for (path, value) in set {
        let (map, key) = slot(stats, &path)?;
        let old = if value.is_null() {
            map.remove(&key)
        } else {
            map.insert(key, value.clone())
        };
        done.push(format!("{path}: {} -> {value}", old.unwrap_or_default()));
    }
    Ok(done)
}

/// Apply `set`, `remove` and `add`, and say what has changed.
/// A list for an answer. Of traits and attacks, which can be long, only the names.
fn brief(list: &Value) -> String {
    let names = list
        .as_array()
        .map(|l| l.iter().filter_map(|v| v["name"].as_str()).collect::<Vec<_>>());
    match names {
        Some(names) if !names.is_empty() => names.join(", "),
        _ => list.to_string(),
    }
}

pub fn change_stats(stats: &mut Value, change: &Value) -> Result<Vec<String>> {
    let part = |key: &str| match &change[key] {
        Value::Null => Ok(Map::new()),
        Value::Object(o) => Ok(o.clone()),
        Value::String(s) => serde_json::from_str(s).map_err(|_| Error(format!("\"{key}\" must be an object"))),
        _ => Err(Error(format!("\"{key}\" must be an object"))),
    };
    let (set, add, remove) = (part("set")?, part("add")?, part("remove")?);
    let mut done = set_stats(stats, set)?;
    for (path, value) in remove {
        let (map, key) = slot(stats, &path)?;
        let list = map
            .get_mut(&key)
            .and_then(Value::as_array_mut)
            .ok_or_else(|| Error(format!("{path} is not a list; use set or add")))?;
        for item in many(value) {
            let same = |v: &Value| {
                let name = v.as_str().or(v["name"].as_str());
                *v == item || name.zip(item.as_str()).is_some_and(|(a, b)| fold(a) == fold(b))
            };
            let at = list.iter().position(same).ok_or_else(|| {
                Error(format!(
                    "{item} is not in {path}, which is {}",
                    Value::from(list.clone())
                ))
            })?;
            list.remove(at);
        }
        done.push(format!("{path}: {}", brief(&Value::from(list.clone()))));
    }
    for (path, value) in add {
        let most = (path == "hp").then(|| stats["max_hp"].as_i64()).flatten();
        let (map, key) = slot(stats, &path)?;
        let is_list = map.get(&key).is_some_and(Value::is_array);
        let dice = value.as_str().filter(|_| !is_list).and_then(|v| Dice::parse(v).ok());
        if let Some(dice) = dice {
            let old = map.get(&key).and_then(Value::as_i64).unwrap_or(0);
            let rolled = dice.roll(Edge::None)?;
            let new = old + i64::from(rolled.total);
            let new = most.map_or(new, |m| new.min(m.max(old)));
            let new = if path == "hp" { new.max(0) } else { new };
            map.insert(key, new.into());
            done.push(format!("{path}: {old} -> {new} ({dice} = {})", rolled.total));
            continue;
        }
        if is_list || (!map.contains_key(&key) && !value.is_number()) {
            let list = map.entry(key).or_insert_with(|| json!([]));
            if let Some(list) = list.as_array_mut() {
                for item in many(value) {
                    // A trait or an attack replaces the one of the same name.
                    let same = |v: &&mut Value| item["name"].is_string() && v["name"] == item["name"];
                    match list.iter_mut().find(same) {
                        Some(old) => *old = item,
                        None => list.push(item),
                    }
                }
            }
            done.push(format!("{path}: {}", brief(list)));
            continue;
        }
        let old = map.get(&key).cloned().unwrap_or(0.into());
        let new: Value = match (old.as_i64(), value.as_i64()) {
            (Some(a), Some(b)) => (a + b).into(),
            _ => match (old.as_f64(), value.as_f64()) {
                (Some(a), Some(b)) => (a + b).into(),
                _ => return Err(format!("cannot add {value} to {path}, which is {old}").into()),
            },
        };
        map.insert(key, new.clone());
        let short = path.starts_with("resources.") && new.as_f64().is_some_and(|n| n < 0.0);
        let note = if short { ", which is more than there was" } else { "" };
        done.push(format!("{path}: {old} -> {new}{note}"));
    }
    Ok(done)
}

async fn update_stats<D: Db>(ctx: &Ctx<'_, D>, args: &Args<'_>, campaign: &str, seq: Option<i64>) -> Result<String> {
    let before = own_page(ctx, campaign, args.need("page")?).await?;
    let mut page = before.clone();
    let done = change_stats(&mut page.stats, &args.0.clone().into())?;
    if done.is_empty() {
        return Err("pass \"set\", \"add\" or \"remove\" with the stats to change".into());
    }
    ctx.db
        .batch(store::save(ctx, &page, Some(&before), seq, "stats", "play"))
        .await?;
    Ok(format!("{}: {}", page.title, done.join("; ")))
}

async fn copy_page<D: Db>(ctx: &Ctx<'_, D>, args: &Args<'_>, campaign: &str, seq: Option<i64>) -> Result<String> {
    let from = store::find(ctx.db, campaign, args.need("from")?).await?;
    let count = args.int("count").unwrap_or(1);
    if !(1..=20).contains(&count) {
        return Err("\"count\" must be 1 to 20".into());
    }
    let squares = args.strings("at");
    let mut live = match args.opt("map") {
        Some(m) => {
            if squares.len() as i64 != count {
                return Err(format!("\"at\" needs {count} squares, one for each copy").into());
            }
            let page = own_page(ctx, campaign, m).await?;
            playable(&page)?;
            let grid = place::grid(ctx, &page).await?;
            Some((page, grid))
        }
        None if !squares.is_empty() => return Err("\"at\" needs \"map\", the live map's page".into()),
        None => None,
    };
    let mut stats = from.stats.clone();
    if let Some(s) = stats.as_object_mut() {
        s.remove("position");
        // The guide's text stays there, so what is special about a monster comes along as traits.
        let traits = rules::traits_in_text(&from.body);
        if from.scope == GUIDE && !traits.is_empty() && !s.contains_key("traits") {
            s.insert("traits".into(), traits.into());
        }
    }
    let mut table = Table::new(campaign);
    let changed = set_stats(&mut stats, args.map("set")?.unwrap_or_default())?;
    let title = args.opt("title").unwrap_or(&from.title);
    let mut notes = vec![];
    let mut stmts = vec![];
    let mut made = vec![];
    let mut n = 0;
    while (made.len() as i64) < count {
        n += 1;
        let (title, name) = if count == 1 && n == 1 {
            (title.to_string(), slug(title))
        } else {
            (format!("{title} {n}"), format!("{}-{n}", slug(title)))
        };
        if name.is_empty() {
            return Err("the title needs at least one letter or digit".into());
        }
        if store::load(ctx.db, campaign, &name).await?.is_some() {
            continue;
        }
        let mut page = Page {
            scope: campaign.into(),
            slug: name.clone(),
            title,
            // Guide text stays in the guide; people and places from a story grow their own.
            body: if from.scope == GUIDE {
                String::new()
            } else {
                from.body.clone()
            },
            source: Some(from.reference()),
            stats: stats.clone(),
            ..from.clone()
        };
        if let Some((map, grid)) = &mut live {
            table.put(grid, &map.slug, &page, &squares[made.len()], None, &mut notes)?;
            page = table.edit(&page).clone();
        }
        stmts.extend(store::save(ctx, &page, None, seq, "copy", "play"));
        made.push(name);
    }
    let mut out = format!("Copied {} to {}.", from.reference(), made.join(", "));
    if !changed.is_empty() {
        out += &format!(" {}.", changed.join("; "));
    }
    if let Some((page, _)) = live {
        out += &format!(" On {}: {}.", page.slug, squares.join(", "));
    }
    ctx.db.batch(stmts).await?;
    notes.insert(0, out);
    Ok(notes.join("\n"))
}

async fn delete_page<D: Db>(ctx: &Ctx<'_, D>, args: &Args<'_>, campaign: &str, seq: Option<i64>) -> Result<String> {
    let page = own_page(ctx, campaign, args.need("page")?).await?;
    let mut table = Table::new(campaign);
    if !page.stats["map"].is_null() {
        for o in table.on(ctx, &page.slug).await? {
            let there = table.find(ctx, &o.page).await?;
            table.take(&there);
        }
    }
    let mut stmts = table.save(ctx, seq, "map");
    stmts.extend(store::delete(ctx, &page, seq));
    ctx.db.batch(stmts).await?;
    Ok(format!("Deleted {}.", page.slug))
}

async fn view_map<D: Db>(ctx: &Ctx<'_, D>, args: &Args<'_>, campaign: &str) -> Result<String> {
    let page = store::find(ctx.db, campaign, args.need("map")?).await?;
    draw(ctx, &page).await
}

/// The map as text, saying first which kind it is.
pub async fn draw<D: Db>(ctx: &Ctx<'_, D>, page: &Page) -> Result<String> {
    let map = &page.stats["map"];
    let kind = if is_story_map(page) {
        "Story map, for reference only: nobody can be placed here."
    } else {
        "Live map."
    };
    let drawn = if map["kind"] == "world" {
        map::draw_world(map)
    } else {
        place::grid(ctx, page).await?.draw()
    };
    Ok(format!("{kind}\n{drawn}"))
}

/// Refuse to put anyone on a story map.
fn playable(page: &Page) -> Result<()> {
    if is_story_map(page) {
        return Err(format!(
            "{} is a story map, which only shows how the place was written. Make a live map with another ID and reveal what the players see",
            page.reference()
        )
        .into());
    }
    Ok(())
}

async fn edit_map<D: Db>(ctx: &Ctx<'_, D>, args: &Args<'_>, campaign: &str, seq: Option<i64>) -> Result<String> {
    let id = args.need("map")?;
    let (scope, name) = store::resolve(campaign, id)?;
    if store::is_shared(&scope) {
        return Err("maps in the shared books do not change; use another ID for the live map and reveal parts of this one in it".into());
    }
    let before = store::load(ctx.db, &scope, &name).await?;
    let mut page = before.clone().unwrap_or_else(|| {
        let title = args.opt("title").unwrap_or(id).to_string();
        Page {
            scope: scope.clone(),
            slug: name.clone(),
            summary: args
                .opt("summary")
                .map_or_else(|| format!("Map: {title}."), str::to_string),
            title,
            kind: "map".into(),
            body: String::new(),
            now: String::new(),
            stats: json!({}),
            source: None,
        }
    });
    let story = if page.stats["map"].is_null() {
        args.opt("use") == Some("story")
    } else {
        let story = is_story_map(&page);
        if args.opt("use").is_some_and(|u| (u == "story") != story) {
            return Err(format!(
                "{name} is a {} map already; use another ID",
                if story { "story" } else { "live" }
            )
            .into());
        }
        story
    };
    let changes = args
        .0
        .get("changes")
        .and_then(Value::as_array)
        .ok_or("\"changes\" must be a list")?;
    if changes.is_empty() {
        return Err("\"changes\" is empty".into());
    }
    let mut edit = MapEdit {
        name: &name,
        story,
        map: page.stats["map"].clone(),
        table: Table::new(campaign),
        notes: vec![],
    };
    for (i, change) in changes.iter().enumerate() {
        edit.apply(ctx, change)
            .await
            .map_err(|e| Error(format!("change {} failed, so nothing was saved: {}", i + 1, e.0)))?;
    }
    let MapEdit {
        map, table, mut notes, ..
    } = edit;
    page.stats["map"] = map;
    let mut stmts = table.save(ctx, seq, "map");
    if before.as_ref().is_none_or(|b| *b != page) {
        stmts.extend(store::save(ctx, &page, before.as_ref(), seq, "map", "play"));
    }
    ctx.db.batch(stmts).await?;
    let only_moves = |c: &Value| matches!(c["op"].as_str(), Some("place" | "move" | "remove"));
    if !changes.iter().all(only_moves) {
        notes = vec![draw(ctx, &page).await?];
    }
    Ok(format!("Saved {}.\n{}", page.slug, notes.join("\n")))
}

struct MapEdit<'a> {
    name: &'a str,
    story: bool,
    map: Value,
    table: Table<'a>,
    notes: Vec<String>,
}

impl MapEdit<'_> {
    async fn apply<D: Db>(&mut self, ctx: &Ctx<'_, D>, change: &Value) -> Result<()> {
        /// Up to this many squares, a story map is one room that can come into view at once.
        const ONE_ROOM: i32 = 150;
        let op = change["op"].as_str().unwrap_or("");
        let kind = if self.story { "story" } else { "live" };
        match op {
            "new" => {
                let size = |k: &str| {
                    change[k]
                        .as_i64()
                        .ok_or_else(|| Error(format!("\"new\" needs \"{k}\" in squares")))
                };
                let grid = Grid::new(size("width")?, size("height")?)?;
                for o in self.table.on(ctx, self.name).await? {
                    let there = self.table.find(ctx, &o.page).await?;
                    self.table.take(&there);
                }
                self.map = grid.to_json();
                self.map["use"] = kind.into();
                return Ok(());
            }
            "new_world" => {
                self.map = json!({"kind": "world", "use": kind, "places": [], "routes": []});
                return Ok(());
            }
            _ => {}
        }
        if self.map["kind"] == "world" || (self.map.is_null() && op.starts_with("add_")) {
            if self.map.is_null() {
                self.map = json!({"kind": "world", "use": kind, "places": [], "routes": []});
            }
            let world = self.map.as_object_mut().ok_or("the world map is damaged")?;
            return map::apply_world(world, op, change);
        }
        let prepared = if op == "reveal" {
            let source = change["source"]
                .as_str()
                .ok_or("\"reveal\" needs \"source\", the story map's page")?;
            let source = store::find(ctx.db, self.table.campaign, source).await?;
            Some(Grid::from_json(&source.stats["map"])?)
        } else {
            None
        };
        let mut grid = match (&prepared, self.map.is_null()) {
            (Some(p), true) => Grid::new(p.width.into(), p.height.into())?,
            (None, true) => {
                return Err(
                    "this map is empty; start with {op: new, width, height} or {op: reveal, source, from, to}".into(),
                );
            }
            _ => Grid::from_json(&self.map)?,
        };
        if !self.story {
            grid.objects = self.table.on(ctx, self.name).await?;
        }
        match op {
            "reveal" => {
                if let Some(p) = &prepared {
                    let (a, b) = p.area(change).map_err(|e| {
                        Error(format!(
                            "{}. Pass \"from\" and \"to\", the corners of the room or area that comes into view",
                            e.0
                        ))
                    })?;
                    let all = (b.0 - a.0 + 1) * (b.1 - a.1 + 1) == p.width * p.height;
                    if all && p.width * p.height > ONE_ROOM && !self.story {
                        return Err(
                            "that is the whole story map; reveal only the room or area that comes into view".into(),
                        );
                    }
                    grid.reveal(p, change)?;
                }
            }
            "place" | "move" => {
                if self.story {
                    return Err(format!(
                        "{} is a story map, where nobody can be placed; use a live map",
                        self.name
                    )
                    .into());
                }
                let page = self.table.find(ctx, change["page"].as_str().unwrap_or("")).await?;
                let at = change["at"].as_str().or(change["to"].as_str()).unwrap_or("");
                self.table.put(
                    &mut grid,
                    self.name,
                    &page,
                    at,
                    change["size"].as_i64(),
                    &mut self.notes,
                )?;
            }
            "remove" => {
                let (scope, name) = store::resolve(self.table.campaign, change["page"].as_str().unwrap_or(""))?;
                let name = store::reference(&scope, &name);
                if grid.find(&name).is_none() {
                    return Err(format!("{name} is not on this map").into());
                }
                grid.objects.retain(|o| o.page != name);
                if !self.story {
                    let page = self.table.find(ctx, &name).await?;
                    self.table.take(&page);
                }
                self.notes.push(format!("{name} removed"));
            }
            "fill" | "room" | "rows" | "label" => grid.apply(op, change)?,
            _ => {
                return Err(format!(
                    "unknown op \"{op}\"; a location map takes new, reveal, room, fill, rows, label, place and remove"
                )
                .into());
            }
        }
        self.map = if self.story {
            let mut map = grid.to_json();
            map["use"] = "story".into();
            map
        } else {
            place::live(&grid)
        };
        Ok(())
    }
}

fn locate(grid: &Grid, campaign: &str, text: &str) -> Result<map::Point> {
    if let Ok(p) = map::square(text) {
        return if grid.inside(p) { Ok(p) } else { grid.check(text) };
    }
    let (scope, name) = store::resolve(campaign, text)?;
    let name = store::reference(&scope, &name);
    grid.find(&name).map(|o| o.at).ok_or_else(|| {
        let known: Vec<String> = grid.objects.iter().map(|o| o.page.clone()).collect();
        let near = closest(&name, &known, 3);
        Error(format!(
            "{name} is not on this map{}",
            if near.is_empty() {
                String::new()
            } else {
                format!("; did you mean {}?", near.join(", "))
            }
        ))
    })
}

/// Distance between the nearest squares of two objects, or of plain squares.
pub fn gap(grid: &Grid, a: map::Point, b: map::Point) -> (i32, map::Point, map::Point) {
    let squares = |p: map::Point| {
        grid.objects
            .iter()
            .find(|o| o.at == p)
            .map_or(vec![p], |o| grid.occupied(o))
    };
    let mut best = (i32::MAX, a, b);
    for x in squares(a) {
        for y in squares(b) {
            let d = map::feet(x, y);
            if d < best.0 {
                best = (d, x, y);
            }
        }
    }
    best
}

async fn measure<D: Db>(ctx: &Ctx<'_, D>, args: &Args<'_>, campaign: &str) -> Result<String> {
    let page = store::find(ctx.db, campaign, args.need("map")?).await?;
    let grid = place::grid(ctx, &page).await?;
    let a = locate(&grid, campaign, args.need("from")?)?;
    let b = locate(&grid, campaign, args.need("to")?)?;
    let (feet, near_a, near_b) = gap(&grid, a, b);
    let mut out = format!(
        "{} to {}: {feet} feet in a straight line.\n",
        map::name(a),
        map::name(b)
    );
    out += &match grid.walk(near_a, near_b) {
        Some(walk) => format!(
            "Movement needed to walk there: {walk} feet, counting difficult ground and opening doors, ignoring creatures.\n"
        ),
        None => "There is no known way to walk there.\n".into(),
    };
    out += &match grid.blocker(near_a, near_b) {
        Some(p) => format!("Line of sight: blocked at {}.", map::name(p)),
        None => {
            let between = grid.between(near_a, near_b);
            if between.is_empty() {
                "Line of sight: clear.".into()
            } else {
                format!("Line of sight: clear, but with possible cover: {}.", between.join(", "))
            }
        }
    };
    Ok(out)
}

fn numbered(lines: Vec<String>) -> String {
    if lines.len() == 1 {
        return lines.concat();
    }
    let lines = lines.iter().enumerate().map(|(i, l)| format!("{}. {l}", i + 1));
    lines.collect::<Vec<_>>().join("\n")
}

fn roll(args: &Args) -> Result<String> {
    let dice = Dice::parse(args.need("dice")?)?;
    let edge = Edge::parse(args.opt("advantage").unwrap_or(""))?;
    let rolled = dice.roll(edge)?;
    let faces: Vec<String> = rolled.dice.iter().map(|(_, v)| v.to_string()).collect();
    let mut out = format!("{dice} = {} (dice: {})", rolled.total, faces.join(", "));
    if let Some(d) = rolled.dropped {
        out += &format!(", with {}, dropping {d}", edge.name());
    }
    let single_d20 = dice.groups == [(1, 20)];
    let natural = rolled.total - dice.bonus;
    if single_d20 && (natural == 20 || natural == 1) {
        out += &format!(". Natural {natural}!");
    }
    if let Some(target) = args.int("target") {
        let success = i64::from(rolled.total) >= target;
        out += &format!(". {} against {target}", if success { "Success" } else { "Failure" });
        if single_d20 && natural == 20 && !success {
            out += " (but if this is an attack, a natural 20 hits)";
        } else if single_d20 && natural == 1 && success {
            out += " (but if this is an attack, a natural 1 misses)";
        }
    }
    Ok(out + ".")
}
