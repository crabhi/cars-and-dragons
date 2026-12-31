//! The dungeon master's tools.

use crate::dice::{Dice, Edge, die};
use crate::map::{self, Grid};
use crate::rules;
use crate::store::{self, CAMPAIGN, GUIDE, Page, STORIES};
use crate::text::{closest, slug};
use crate::{Ctx, Db, Error, Options, Result, stmt};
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

fn object(about: &str) -> Value {
    json!({"type": "object", "description": about})
}

/// Name, description, arguments, the names of required ones, and whether it only reads.
type Definition = (&'static str, &'static str, Value, &'static [&'static str], bool);

fn definitions() -> Vec<Definition> {
    let campaign = || text(CAMPAIGN_ARG);
    let campaign_if_any =
        || text("The campaign's ID. Always pass it once the campaign has started; leave it out only before that.");
    vec![
        (
            "list_campaigns",
            "List the campaigns in progress with their IDs, summaries and when they were last played. Call this first when players want to continue.",
            json!({}),
            &[],
            true,
        ),
        (
            "start_campaign",
            "Start a new campaign and get its ID, which every later call needs.",
            json!({
                "title": text("What the players would call this campaign."),
                "summary": text("One or two sentences: who the characters are and what it is about. No secrets, players may see it."),
                "story": text("The stories: page this campaign is based on, if any."),
            }),
            &["title", "summary"],
            false,
        ),
        (
            "search",
            "Search one book. guide has rules, monsters, spells, items and advice for running the game, all in English. stories has ready-made adventures. campaign has this campaign's own notes. Returns page IDs, types and summaries; open what you need with read_page. Leave the query empty to list pages.",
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
            &["book"],
            true,
        ),
        (
            "read_page",
            "Read a whole page: text, stats, and which pages link to it.",
            json!({"page": text(PAGE_ARG), "campaign": campaign_if_any()}),
            &["page"],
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
            &["campaign"],
            false,
        ),
        (
            "update_stats",
            "Change some stats of a campaign page, such as hit points, conditions, gold or spell slots, and leave the rest alone.",
            json!({
                "campaign": campaign(),
                "page": text(PAGE_ARG),
                "set": object("Stats to set, such as {\"conditions\": [\"prone\"]}. Use dots for nested ones, and null to remove one."),
                "add": object("Numbers to add or subtract, such as {\"hp\": -7}."),
            }),
            &["campaign", "page"],
            false,
        ),
        (
            "copy_page",
            "Copy a page into the campaign notes, with its stats and a link to the original. Use it to bring in monsters, ready-made characters and people from a story. Each copy then has its own hit points and notes.",
            json!({
                "campaign": campaign(),
                "from": text(PAGE_ARG),
                "title": text("The copy's name; the original's by default."),
                "count": number("How many numbered copies to make, 1 by default, 20 at most."),
            }),
            &["campaign", "from"],
            false,
        ),
        (
            "delete_page",
            "Delete a page from the campaign notes. The change log keeps its content.",
            json!({"campaign": campaign(), "page": text(PAGE_ARG)}),
            &["campaign", "page"],
            false,
        ),
        (
            "view_map",
            "Draw a map as text, with everything on it. Works for prepared maps in stories and for live maps in the campaign notes.",
            json!({"map": text(PAGE_ARG), "campaign": campaign_if_any()}),
            &["map"],
            true,
        ),
        (
            "edit_map",
            "Create or change a live map in the campaign notes with a list of changes, applied in order or not at all. Only draw what the players have seen. Changes for a location map: {op: new, width, height}; {op: reveal, source: a prepared map's page, from, to} copies an area (all of it without from and to); {op: room, from, to}; {op: fill, from, to, terrain}; {op: rows, at, rows: [text]}; {op: label, at, text}; {op: place, page, at, size} puts or moves a creature or object, size in squares; {op: remove, page}. Squares are named like C4. Terrain: # wall, . floor, + closed door, / open door, ~ water, comma difficult ground, T tree or pillar, o low obstacle, = bridge or stairs. Changes for a world map: {op: new_world}; {op: add_place, name, text, page}; {op: add_route, from, to, travel}; {op: remove_place, name}; {op: remove_route, from, to}.",
            json!({
                "campaign": campaign(),
                "map": text("The live map's page ID. A new page is created if there is none."),
                "title": text("Name for a new map."),
                "summary": text("Summary for a new map."),
                "changes": {"type": "array", "items": {"type": "object", "properties": {"op": {"type": "string"}}, "required": ["op"]}},
            }),
            &["campaign", "map", "changes"],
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
            &["map", "from", "to"],
            true,
        ),
        (
            "roll",
            "Roll dice. The result is final: narrate what it says. Decide what the roll means before making it.",
            json!({
                "campaign": campaign(),
                "dice": text("Dice such as 1d20+5 or 2d6+3."),
                "reason": text("Who rolls and what for, such as \"Goblin attacks Mira with a scimitar\"."),
                "advantage": choice(&["none", "advantage", "disadvantage"], "For d20 rolls."),
                "target": number("The AC or DC to compare with. The result then says whether it succeeds."),
                "critical": json!({"type": "boolean", "description": "Double the dice of a damage roll."}),
            }),
            &["campaign", "dice", "reason"],
            false,
        ),
        (
            "evaluate_action",
            "Work out what to roll for an attack, check, save or spell from the stats on the pages: bonus, target number, chance, damage, and advantage from conditions and range. It never rolls and never changes anything. Use what_if to try other circumstances.",
            json!({
                "campaign": campaign(),
                "kind": choice(&["attack", "check", "save", "spell"], "What kind of action it is."),
                "actor": text("The page of whoever attacks, tries, saves or casts."),
                "target": text("The page of whoever is attacked or affected by the spell."),
                "attack": text("Which of the actor's attacks to use; the first by default."),
                "spell": text("The spell's page, such as guide:fireball."),
                "skill": text("The skill for a check, in English, such as stealth."),
                "ability": text("The ability for a save or a plain check, such as dex."),
                "dc": number("The difficulty for a check or save."),
                "what_if": {"type": "object", "description": "Circumstances the stats do not show.", "properties": {
                    "advantage": {"type": "string", "enum": ["none", "advantage", "disadvantage"]},
                    "cover": {"type": "string", "enum": ["none", "half", "three-quarters", "total"]},
                    "target_ac": {"type": "integer"},
                    "bonus": {"type": "integer", "description": "Extra bonus or penalty to the roll."},
                    "distance": {"type": "integer", "description": "Feet, when there is no map."}
                }},
            }),
            &["campaign", "kind", "actor"],
            true,
        ),
    ]
}

/// The tool list as MCP describes it.
pub fn list(options: Options) -> Value {
    definitions()
        .into_iter()
        .map(|(name, about, mut properties, required, reads)| {
            if options.rationale {
                properties["why"] = text("One sentence on why you are making this call now.");
            }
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
    let why = given.remove("why");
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
        for key in required {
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
    let rows = ctx
        .db
        .query(stmt(
            "INSERT INTO call_log (campaign, seq, tool, args, why, at)
             SELECT ?1, coalesce(max(seq), 0) + 1, ?2, ?3, ?4, ?5 FROM call_log WHERE campaign = ?1 RETURNING seq",
            vec![
                campaign.as_str().into(),
                name.into(),
                Value::Object(logged).to_string().into(),
                why.unwrap_or_default(),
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
        "read_page" => read_page(ctx, args, campaign).await,
        "write_page" => write_page(ctx, args, campaign, seq).await,
        "update_stats" => update_stats(ctx, args, campaign, seq).await,
        "copy_page" => copy_page(ctx, args, campaign, seq).await,
        "delete_page" => delete_page(ctx, args, campaign, seq).await,
        "view_map" => view_map(ctx, args, campaign).await,
        "edit_map" => edit_map(ctx, args, campaign, seq).await,
        "measure" => measure(ctx, args, campaign).await,
        "roll" => roll(args),
        "evaluate_action" => evaluate_action(ctx, args, campaign).await,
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
        ctx.db
            .batch(vec![stmt(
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
            )])
            .await?;
        let mut out = format!("Started. The campaign's ID is {id}. Pass it to every call from now on.");
        if let Some(s) = story {
            let parts = ctx
                .db
                .query(stmt(
                    "SELECT * FROM pages WHERE scope = ? AND substr(slug, 1, ?) = ? AND deleted = 0 ORDER BY slug",
                    vec![
                        STORIES.into(),
                        (s.slug.chars().count() + 1).into(),
                        format!("{}/", s.slug).into(),
                    ],
                ))
                .await?;
            let parts: Vec<Page> = parts.iter().map(Page::from_row).collect();
            out += &format!(
                " It is based on {}, whose other pages are:\n{}",
                s.reference(),
                listing(&parts)
            );
        }
        return Ok(out);
    }
    Err("could not find a free campaign ID, try again".into())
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

async fn read_page<D: Db>(ctx: &Ctx<'_, D>, args: &Args<'_>, campaign: &str) -> Result<String> {
    let page = store::find(ctx.db, campaign, args.need("page")?).await?;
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
    let stats = shown_stats(&page);
    if !stats.is_empty() {
        out += &format!("\nStats: {stats}\n");
    }
    if !page.stats["map"].is_null() {
        out += "\nThis page has a map; use view_map to see it.\n";
    }
    let back = store::backlinks(ctx.db, campaign, &page).await?;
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

async fn missing_links<D: Db>(ctx: &Ctx<'_, D>, campaign: &str, page: &Page) -> Result<Vec<String>> {
    let mut missing = vec![];
    for link in crate::text::links(&page.body) {
        let found = match store::resolve(campaign, &link) {
            Ok((scope, name)) => store::load(ctx.db, &scope, &name).await?.is_some(),
            Err(_) => false,
        };
        if !found {
            missing.push(link);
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

async fn update_stats<D: Db>(ctx: &Ctx<'_, D>, args: &Args<'_>, campaign: &str, seq: Option<i64>) -> Result<String> {
    let before = own_page(ctx, campaign, args.need("page")?).await?;
    let mut page = before.clone();
    let (set, add) = (
        args.map("set")?.unwrap_or_default(),
        args.map("add")?.unwrap_or_default(),
    );
    if set.is_empty() && add.is_empty() {
        return Err("pass \"set\" or \"add\" with the stats to change".into());
    }
    let mut done = vec![];
    for (path, value) in set {
        if path == "map" || path.starts_with("map.") {
            return Err("change maps with edit_map".into());
        }
        let (map, key) = slot(&mut page.stats, &path)?;
        let old = if value.is_null() {
            map.remove(&key)
        } else {
            map.insert(key, value.clone())
        };
        done.push(format!("{path}: {} -> {value}", old.unwrap_or_default()));
    }
    for (path, value) in add {
        let (map, key) = slot(&mut page.stats, &path)?;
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
    let title = args.opt("title").unwrap_or(&from.title);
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
            ..from.clone()
        };
        stmts.extend(store::save(&page, None, seq, "copy", "play", &ctx.now));
        made.push(name);
    }
    ctx.db.batch(stmts).await?;
    let stats = shown_stats(&from);
    let mut out = format!("Copied {} to {}.", from.reference(), made.join(", "));
    if !from.body.is_empty() {
        out += &format!("\n\n{}\n", from.body);
    }
    if !stats.is_empty() {
        out += &format!("\nStats: {stats}");
    }
    Ok(out)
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
    notes.push(draw(&page)?);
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
            let at = grid.check(change["at"].as_str().or(change["to"].as_str()).unwrap_or(""))?;
            let name = page.reference();
            let old = grid.find(&name).map(|o| o.size);
            let size = change["size"]
                .as_i64()
                .map(|s| s.clamp(1, 6) as i32)
                .or(old)
                .unwrap_or(1);
            if matches!(grid.get(at), '#' | 'T') {
                notes.push(format!("Note: {} is inside a wall or pillar.", map::name(at)));
            }
            if let Some(o) = grid
                .objects
                .iter()
                .find(|o| o.page != name && grid.occupied(o).contains(&at))
            {
                notes.push(format!("Note: {} was already at {}.", o.page, map::name(at)));
            }
            grid.place(&name, at, size);
        }
        "remove" => {
            let (scope, name) = store::resolve(campaign, change["page"].as_str().unwrap_or(""))?;
            let name = store::reference(&scope, &name);
            if grid.find(&name).is_none() {
                return Err(format!("{name} is not on this map").into());
            }
            grid.objects.retain(|o| o.page != name);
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
fn gap(grid: &Grid, a: map::Point, b: map::Point) -> (i32, map::Point, map::Point) {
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

fn roll(args: &Args) -> Result<String> {
    let mut dice = Dice::parse(args.need("dice")?)?;
    if args.0.get("critical").is_some_and(|c| *c == true || *c == "true") {
        dice = dice.doubled();
    }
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

async fn evaluate_action<D: Db>(ctx: &Ctx<'_, D>, args: &Args<'_>, campaign: &str) -> Result<String> {
    let actor = store::find(ctx.db, campaign, args.need("actor")?).await?;
    let target = match args.opt("target") {
        Some(t) => Some(store::find(ctx.db, campaign, t).await?),
        None => None,
    };
    let spell = match args.opt("spell") {
        Some(s) => {
            let wanted = if s.contains(':') {
                s.to_string()
            } else {
                format!("{GUIDE}:{s}")
            };
            Some(store::find(ctx.db, campaign, &wanted).await?)
        }
        None => None,
    };
    let mut distance = args
        .0
        .get("what_if")
        .and_then(|w| w["distance"].as_i64())
        .map(|d| d as i32);
    let mut on_map = None;
    if let (None, Some(t)) = (distance, &target) {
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
            if let (Some(a), Some(b)) = (grid.find(&actor.reference()), grid.find(&t.reference())) {
                let (feet, x, y) = gap(&grid, a.at, b.at);
                distance = Some(feet);
                on_map = Some((page.slug.clone(), grid.blocker(x, y), grid.between(x, y)));
                break;
            }
        }
    }
    let all = Value::Object(args.0.clone());
    let mut out = rules::evaluate(&rules::Input {
        actor: &actor.stats,
        target: target.as_ref().map(|t| &t.stats),
        spell: spell.as_ref().map(|s| &s.stats),
        distance,
        args: &all,
    })?;
    if let Some(feet) = distance {
        out["distance_feet"] = feet.into();
    }
    if let Some((name, blocked, between)) = on_map {
        out["measured_on"] = name.into();
        if let Some(p) = blocked {
            out["line_of_sight"] = format!("blocked at {}", map::name(p)).into();
        } else if !between.is_empty() {
            out["possible_cover"] = between.into();
        }
    }
    serde_json::to_string_pretty(&out).map_err(|e| Error(e.to_string()))
}
