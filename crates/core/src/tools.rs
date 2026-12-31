//! The dungeon master's tools.

use crate::action;
use crate::dice::{Dice, Edge, die};
use crate::fight;
use crate::map::{self, Grid};
use crate::store::{self, CAMPAIGN, GUIDE, Page, STORIES};
use crate::text::{closest, fold, slug};
use crate::{Ctx, Db, Error, Result, stmt};
use serde_json::{Map, Value, json};

const CAMPAIGN_ARG: &str = "The campaign's ID from list_campaigns or start_campaign, such as amber-fox-lantern.";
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

/// Name, description, arguments, the names of required ones, and whether it only reads.
type Definition = (&'static str, &'static str, Value, Vec<&'static str>, bool);

/// Every tool takes a reason. It is required for dice, which have one for each roll, and for changes.
fn definitions() -> Vec<Definition> {
    let mut all = plain_definitions();
    for (name, _, properties, required, reads) in &mut all {
        if !name.starts_with("roll") {
            properties["reason"] = text("One sentence on why you are making this call now.");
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
            "list_campaigns",
            "List the campaigns in progress with their IDs, summaries and when they were last played. Call this first when players want to continue.",
            json!({}),
            vec![],
            true,
        ),
        (
            "start_campaign",
            "Start a new campaign and get its ID, which every later call needs. A story's pages are copied into the campaign notes, so you can change anything in it.",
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
            "Read whole pages: text, stats, and which pages link to them. Read everything you need in one call.",
            json!({
                "pages": pages("Page IDs, starting with guide: or stories: for those books. End one with /* to read a story with all its parts, such as silent-mill/*."),
                "campaign": campaign_if_any(),
            }),
            vec!["pages"],
            true,
        ),
        (
            "write_page",
            "Create or change a page in the campaign notes. Keep a page for every character, creature, place, item or plot thread worth remembering, and link them with [[page-id]], [[guide:page-id]] or [[stories:page-id]]. To change a page, pass its ID and only the fields that change. Write in the players' language.",
            json!({
                "campaign": campaign(),
                "page": text("The ID of the page to change. Leave it out to create a page; its ID is then made from the title."),
                "title": text("The page's name. Required for a new page."),
                "type": text("A short type in English, such as character, npc, monster, place, item, thread or session. Required for a new page."),
                "summary": text("One or two sentences shown in search results. Required for a new page."),
                "text": text("The full text, replacing what was there."),
                "append": text("Text to add at the end of what is there, instead of replacing it."),
                "stats": object("Structured data, replacing what was there. Creatures use the same names as guide monsters: ac, hp, max_hp, speed, abilities, skills, attacks, conditions."),
            }),
            vec!["campaign"],
            false,
        ),
        (
            "update_stats",
            "Change some stats of a campaign page, such as hit points, conditions, gold or spell slots, and leave the rest alone. Use dots for nested ones, such as resources.slots_1.",
            json!({
                "campaign": campaign(),
                "page": text(PAGE_ARG),
                "set": object("Stats to set, such as {\"hp\": 12}. null removes one."),
                "add": object("Numbers to add or subtract, such as {\"hp\": -7}, and items to put in a list, such as {\"conditions\": \"prone\"}."),
                "remove": object("Items to take out of a list, such as {\"conditions\": \"prone\"}."),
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
            "Draw a map as text, with everything on it. Works for prepared maps in stories and for live maps in the campaign notes.",
            json!({"map": text(PAGE_ARG), "campaign": campaign_if_any()}),
            vec!["map"],
            true,
        ),
        (
            "edit_map",
            "Create or change a live map in the campaign notes with a list of changes, applied in order or not at all. Moving things returns only what moved; use view_map for the whole map. Only draw what the players have seen. Changes for a location map: {op: new, width, height}; {op: reveal, source: a prepared map's page, from, to} copies an area (all of it without from and to); {op: room, from, to}; {op: fill, from, to, terrain}; {op: rows, at, rows: [text]}; {op: label, at, text}; {op: place, page, at, size} puts or moves a creature or object, size in squares; {op: remove, page}. Squares are named like C4. Terrain: # wall, . floor, + closed door, / open door, ~ water, comma difficult ground, T tree or pillar, o low obstacle, = bridge or stairs. Changes for a world map: {op: new_world}; {op: add_place, name, text, page}; {op: add_route, from, to, travel}; {op: remove_place, name}; {op: remove_route, from, to}.",
            json!({
                "campaign": campaign(),
                "map": text("The live map's page ID. A new page is created if there is none."),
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
            "Roll for what a creature does: an attack, check, save or spell. Bonuses, Armor Class, conditions, resistances, distance and cover come from the pages and the live map, and the answer explains them. A hit also rolls its damage and takes it off the target's hit points. Roll several together only if none of them could change another, such as the same save for a group. The results are final.",
            json!({
                "campaign": campaign(),
                "actions": list_of(json!({"type": "object", "properties": {
                    "reason": text("What is being tried, and what success and failure mean."),
                    "kind": choice(&["attack", "check", "save", "spell"], "What kind of roll it is."),
                    "actor": text("The page of whoever attacks, tries, saves or casts."),
                    "target": {"type": ["string", "array"], "items": {"type": "string"}, "description": "The page of whoever is attacked or affected; a list for a spell that affects several."},
                    "attack": text("Which of the actor's attacks to use; the first by default."),
                    "spell": text("The spell's page, such as guide:fireball."),
                    "skill": text("The skill for a check, in English, such as stealth."),
                    "ability": text("The ability for a save or a plain check, such as dex."),
                    "dc": number("The difficulty of a check or save: 10 easy, 15 medium, 20 hard. For an attack it replaces the Armor Class."),
                    "advantage": edge(),
                    "cover": choice(&["none", "half", "three-quarters", "total"], "Replaces what the map shows."),
                    "distance": number("Feet to the target. Replaces what the map shows."),
                    "bonus": number("Extra bonus or penalty to the d20 roll."),
                    "extra_damage": text("Extra damage dice such as 1d6, for Sneak Attack and the like."),
                    "apply_damage": {"type": "boolean", "description": "false to only roll the damage, when something may still change it."}
                }, "required": ["reason", "kind", "actor"], "additionalProperties": false}), "One or more actions."),
            }),
            vec!["campaign", "actions"],
            false,
        ),
        (
            "fight",
            "Keep the turns of a fight. start rolls initiative for everyone in who, the same creatures together, and says whose turn it is. next goes on to the next turn; resolve one turn at a time. join and leave change who takes part. show repeats the order. end closes the fight, deletes the creatures in who that are dead or gone for good, and lists what is left to tidy up.",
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
            "INSERT INTO call_log (campaign, seq, tool, args, reason, at)
             SELECT ?1, coalesce(max(seq), 0) + 1, ?2, ?3, ?4, ?5 FROM call_log WHERE campaign = ?1 RETURNING seq",
            vec![
                campaign.as_str().into(),
                name.into(),
                Value::Object(logged).to_string().into(),
                reason.unwrap_or_default(),
                ctx.now.as_str().into(),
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
        "list_campaigns" => list_campaigns(ctx).await,
        "start_campaign" => start_campaign(ctx, args).await,
        "search" => search(ctx, args, campaign).await,
        "read_page" => read_pages(ctx, args, campaign).await,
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

async fn list_campaigns<D: Db>(ctx: &Ctx<'_, D>) -> Result<String> {
    let rows = ctx
        .db
        .query(stmt(
            "SELECT * FROM campaigns WHERE owner = ? ORDER BY played DESC",
            vec![ctx.owner.as_str().into()],
        ))
        .await?;
    if rows.is_empty() {
        return Ok("There are no campaigns yet. Use start_campaign to begin one.".into());
    }
    let get = |r: &crate::Row, k: &str| r.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    Ok(rows
        .iter()
        .map(|r| {
            format!(
                "- {}: {}. {} Last played {}.",
                get(r, "id"),
                get(r, "title"),
                get(r, "summary"),
                get(r, "played")
            )
        })
        .collect::<Vec<_>>()
        .join("\n"))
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
        let (page, parts) = opening_pages(ctx, args, &id, story.as_ref()).await?;
        out += &format!(
            "\nThe page \"campaign\" holds what matters for the whole campaign: {}",
            shown_stats(&page)
        );
        if let Some(s) = &story {
            out += &format!(
                "\nThe story is now in the campaign notes, yours to change. Read all of it with read_page, pages: [\"{}/*\"].\n{}",
                s.slug,
                listing(&parts)
            );
        }
        let mut logged = args.0.clone();
        let reason = logged.remove("reason");
        let mut stmts = vec![
            stmt(
                "INSERT INTO campaigns (id, owner, title, summary, story, created, played) VALUES (?, ?, ?, ?, ?, ?, ?)",
                vec![
                    id.as_str().into(),
                    ctx.owner.as_str().into(),
                    args.need("title")?.into(),
                    args.need("summary")?.into(),
                    story.as_ref().map(Page::reference).into(),
                    ctx.now.as_str().into(),
                    ctx.now.as_str().into(),
                ],
            ),
            stmt(
                "INSERT INTO call_log (campaign, seq, tool, args, reason, result, at) VALUES (?, 1, 'start_campaign', ?, ?, ?, ?)",
                vec![
                    id.as_str().into(),
                    Value::Object(logged).to_string().into(),
                    reason.unwrap_or_default(),
                    out.as_str().into(),
                    ctx.now.as_str().into(),
                ],
            ),
        ];
        for p in parts.iter().chain([&page]) {
            stmts.extend(store::save(p, None, Some(1), "copy", "play", &ctx.now));
        }
        ctx.db.batch(stmts).await?;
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

async fn read_pages<D: Db>(ctx: &Ctx<'_, D>, args: &Args<'_>, campaign: &str) -> Result<String> {
    let wanted = args.strings("pages");
    let mut out = vec![];
    let mut found = 0;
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
                for page in pages {
                    found += 1;
                    out.push(show_page(ctx, &page, campaign).await?);
                }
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
    Ok(out.join("\n---\n\n"))
}

async fn show_page<D: Db>(ctx: &Ctx<'_, D>, page: &Page, campaign: &str) -> Result<String> {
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
    if !page.body.is_empty() {
        out += &format!("\n{}\n", page.body);
    }
    let stats = shown_stats(page);
    if !stats.is_empty() {
        out += &format!("\nStats: {stats}\n");
    }
    if !page.stats["map"].is_null() {
        out += "\nThis page has a map; use view_map to see it.\n";
    }
    let back = store::backlinks(ctx.db, campaign, page).await?;
    if !back.is_empty() {
        out += &format!("\nLinked from: {}\n", back.join(", "));
    }
    Ok(out)
}

/// Put or move something on a map, with a note if the square is odd.
fn put(grid: &mut Grid, name: &str, at: &str, size: Option<i64>, notes: &mut Vec<String>) -> Result<()> {
    let at = grid.check(at)?;
    let old = grid.find(name).map(|o| (o.at, o.size));
    let size = size.map(|s| s.clamp(1, 6) as i32).or(old.map(|o| o.1)).unwrap_or(1);
    if matches!(grid.get(at), '#' | 'T') {
        notes.push(format!("Note: {} is inside a wall or pillar.", map::name(at)));
    }
    let taken = grid
        .objects
        .iter()
        .find(|o| o.page != name && grid.occupied(o).contains(&at));
    if let Some(o) = taken {
        notes.push(format!("Note: {} was already at {}.", o.page, map::name(at)));
    }
    grid.place(name, at, size);
    let mark = grid.find(name).map_or('*', map::Object::mark);
    notes.push(match old {
        Some((from, _)) => format!("{name} ({mark}): {} -> {}", map::name(from), map::name(at)),
        None => format!("{name} ({mark}) at {}", map::name(at)),
    });
    Ok(())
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
    let stats = match args.map("stats")? {
        Some(mut new) => {
            // A map on the page is edited with edit_map and must not get lost here.
            if let Some(map) = before.as_ref().and_then(|p| p.stats.get("map")) {
                new.entry("map").or_insert_with(|| map.clone());
            }
            new.into()
        }
        None => before.as_ref().map_or(json!({}), |p| p.stats.clone()),
    };
    let page = Page {
        title: field("title", old(|p| &p.title))?,
        kind: slug(&field("type", old(|p| &p.kind))?),
        summary: field("summary", old(|p| &p.summary))?,
        source: before.as_ref().and_then(|p| p.source.clone()),
        scope,
        slug: name,
        body,
        stats,
    };
    let action = if before.is_some() { "change" } else { "create" };
    ctx.db
        .batch(store::save(&page, before.as_ref(), seq, action, "play", &ctx.now))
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
    Ok(out)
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
    for link in crate::text::links(&page.body) {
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

/// The place a dotted name such as `skills.stealth` points to.
fn slot<'a>(stats: &'a mut Value, path: &str) -> Result<(&'a mut Map<String, Value>, String)> {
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
        if path == "map" || path.starts_with("map.") {
            return Err("change maps with edit_map".into());
        }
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

async fn update_stats<D: Db>(ctx: &Ctx<'_, D>, args: &Args<'_>, campaign: &str, seq: Option<i64>) -> Result<String> {
    let before = own_page(ctx, campaign, args.need("page")?).await?;
    let mut page = before.clone();
    let part = |key: &str| args.map(key).map(Option::unwrap_or_default);
    let (set, add, remove) = (part("set")?, part("add")?, part("remove")?);
    if set.is_empty() && add.is_empty() && remove.is_empty() {
        return Err("pass \"set\", \"add\" or \"remove\" with the stats to change".into());
    }
    let mut done = set_stats(&mut page.stats, set)?;
    for (path, value) in remove {
        let (map, key) = slot(&mut page.stats, &path)?;
        let list = map
            .get_mut(&key)
            .and_then(Value::as_array_mut)
            .ok_or_else(|| Error(format!("{path} is not a list; use set or add")))?;
        for item in many(value) {
            let same = |v: &Value| *v == item || v.as_str().zip(item.as_str()).is_some_and(|(a, b)| fold(a) == fold(b));
            let at = list.iter().position(same).ok_or_else(|| {
                Error(format!(
                    "{item} is not in {path}, which is {}",
                    Value::from(list.clone())
                ))
            })?;
            list.remove(at);
        }
        done.push(format!("{path}: {}", Value::from(list.clone())));
    }
    for (path, value) in add {
        let (map, key) = slot(&mut page.stats, &path)?;
        let is_list = map.get(&key).is_some_and(Value::is_array);
        if is_list || (!map.contains_key(&key) && !value.is_number()) {
            let list = map.entry(key).or_insert_with(|| json!([]));
            if let Some(list) = list.as_array_mut() {
                list.extend(many(value));
            }
            done.push(format!("{path}: {list}"));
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
        done.push(format!("{path}: {old} -> {new}"));
    }
    ctx.db
        .batch(store::save(&page, Some(&before), seq, "stats", "play", &ctx.now))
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
            let grid = Grid::from_json(&page.stats["map"])?;
            Some((page, grid))
        }
        None if !squares.is_empty() => return Err("\"at\" needs \"map\", the live map's page".into()),
        None => None,
    };
    let mut stats = from.stats.clone();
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
        let page = Page {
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
        if let Some((_, grid)) = &mut live {
            put(grid, &name, &squares[made.len()], None, &mut notes)?;
        }
        stmts.extend(store::save(&page, None, seq, "copy", "play", &ctx.now));
        made.push(name);
    }
    let mut out = format!("Copied {} to {}.", from.reference(), made.join(", "));
    if !changed.is_empty() {
        out += &format!(" {}.", changed.join("; "));
    }
    if let Some((before, grid)) = live {
        let mut page = before.clone();
        page.stats["map"] = grid.to_json();
        stmts.extend(store::save(&page, Some(&before), seq, "map", "play", &ctx.now));
        out += &format!(" On {}: {}.", page.slug, squares.join(", "));
    }
    ctx.db.batch(stmts).await?;
    notes.insert(0, out);
    Ok(notes.join("\n"))
}

async fn delete_page<D: Db>(ctx: &Ctx<'_, D>, args: &Args<'_>, campaign: &str, seq: Option<i64>) -> Result<String> {
    let page = own_page(ctx, campaign, args.need("page")?).await?;
    ctx.db.batch(store::delete(&page, seq, &ctx.now)).await?;
    Ok(format!("Deleted {}.", page.slug))
}

async fn view_map<D: Db>(ctx: &Ctx<'_, D>, args: &Args<'_>, campaign: &str) -> Result<String> {
    let page = store::find(ctx.db, campaign, args.need("map")?).await?;
    draw(&page)
}

pub fn draw(page: &Page) -> Result<String> {
    let map = &page.stats["map"];
    if map["kind"] == "world" {
        Ok(map::draw_world(map))
    } else {
        Ok(Grid::from_json(map)?.draw())
    }
}

async fn edit_map<D: Db>(ctx: &Ctx<'_, D>, args: &Args<'_>, campaign: &str, seq: Option<i64>) -> Result<String> {
    let id = args.need("map")?;
    let (scope, name) = store::resolve(campaign, id)?;
    if store::is_shared(&scope) {
        return Err(
            "prepared maps do not change; use another ID for the live map and reveal parts of this one in it".into(),
        );
    }
    let before = store::load(ctx.db, &scope, &name).await?;
    let mut page = before.clone().unwrap_or_else(|| {
        let title = args.opt("title").unwrap_or(id).to_string();
        Page {
            scope: scope.clone(),
            slug: name.clone(),
            summary: args
                .opt("summary")
                .map_or_else(|| format!("Live map: {title}."), str::to_string),
            title,
            kind: "map".into(),
            body: String::new(),
            stats: json!({}),
            source: None,
        }
    });
    let changes = args
        .0
        .get("changes")
        .and_then(Value::as_array)
        .ok_or("\"changes\" must be a list")?;
    if changes.is_empty() {
        return Err("\"changes\" is empty".into());
    }
    let mut map = page.stats["map"].clone();
    let mut notes = vec![];
    for (i, change) in changes.iter().enumerate() {
        apply(ctx, campaign, &mut map, change, &mut notes)
            .await
            .map_err(|e| Error(format!("change {} failed, so nothing was saved: {}", i + 1, e.0)))?;
    }
    page.stats["map"] = map;
    ctx.db
        .batch(store::save(&page, before.as_ref(), seq, "map", "play", &ctx.now))
        .await?;
    let only_moves = |c: &Value| matches!(c["op"].as_str(), Some("place" | "move" | "remove"));
    if !changes.iter().all(only_moves) {
        notes = vec![draw(&page)?];
    }
    Ok(format!("Saved {}.\n{}", page.slug, notes.join("\n")))
}

async fn apply<D: Db>(
    ctx: &Ctx<'_, D>,
    campaign: &str,
    map: &mut Value,
    change: &Value,
    notes: &mut Vec<String>,
) -> Result<()> {
    let op = change["op"].as_str().unwrap_or("");
    match op {
        "new" => {
            let size = |k: &str| {
                change[k]
                    .as_i64()
                    .ok_or_else(|| Error(format!("\"new\" needs \"{k}\" in squares")))
            };
            *map = Grid::new(size("width")?, size("height")?)?.to_json();
            return Ok(());
        }
        "new_world" => {
            *map = json!({"kind": "world", "places": [], "routes": []});
            return Ok(());
        }
        _ => {}
    }
    if map["kind"] == "world" || (map.is_null() && op.starts_with("add_")) {
        if map.is_null() {
            *map = json!({"kind": "world", "places": [], "routes": []});
        }
        let world = map.as_object_mut().ok_or("the world map is damaged")?;
        return map::apply_world(world, op, change);
    }
    let prepared = if op == "reveal" {
        let source = change["source"]
            .as_str()
            .ok_or("\"reveal\" needs \"source\", the prepared map's page")?;
        Some(Grid::from_json(
            &store::find(ctx.db, campaign, source).await?.stats["map"],
        )?)
    } else {
        None
    };
    let mut grid = match (&prepared, map.is_null()) {
        (Some(p), true) => Grid::new(p.width.into(), p.height.into())?,
        (None, true) => {
            return Err("this map is empty; start with {op: new, width, height} or {op: reveal, source}".into());
        }
        _ => Grid::from_json(map)?,
    };
    match op {
        "reveal" => {
            if let Some(p) = &prepared {
                grid.reveal(p, change)?;
            }
        }
        "place" | "move" => {
            let page = store::find(ctx.db, campaign, change["page"].as_str().unwrap_or("")).await?;
            let at = change["at"].as_str().or(change["to"].as_str()).unwrap_or("");
            put(&mut grid, &page.reference(), at, change["size"].as_i64(), notes)?;
        }
        "remove" => {
            let (scope, name) = store::resolve(campaign, change["page"].as_str().unwrap_or(""))?;
            let name = store::reference(&scope, &name);
            if grid.find(&name).is_none() {
                return Err(format!("{name} is not on this map").into());
            }
            grid.objects.retain(|o| o.page != name);
            notes.push(format!("{name} removed"));
        }
        "fill" | "room" | "rows" | "label" => grid.apply(op, change)?,
        _ => {
            return Err(format!(
                "unknown op \"{op}\"; a location map takes new, reveal, room, fill, rows, label, place and remove"
            )
            .into());
        }
    }
    *map = grid.to_json();
    Ok(())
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
    let grid = Grid::from_json(&page.stats["map"])?;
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
