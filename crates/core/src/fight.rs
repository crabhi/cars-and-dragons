//! Turn order of the fight going on in a campaign, kept on the page `fight` so that the DM can also
//! read and correct it like any other page.

use crate::dice::{Dice, Edge};
use crate::place;
use crate::rules;
use crate::store::{self, Page};
use crate::{Ctx, Db, Error, Result};
use serde_json::{Value, json};

pub const PAGE: &str = "fight";

pub struct Call<'a> {
    pub action: &'a str,
    pub who: Vec<String>,
    pub advantage: Vec<String>,
    pub surprised: Vec<String>,
    pub campaign: &'a str,
    pub seq: Option<i64>,
}

/// One place in the turn order: a creature, or a group of the same creatures.
struct Entry {
    who: Vec<Page>,
    initiative: i64,
    bonus: i64,
}

impl Entry {
    fn is_character(&self) -> bool {
        self.who.iter().any(is_character)
    }

    /// Creatures at 0 hit points take no turns. Characters do: they make death saving throws.
    fn is_out(&self) -> bool {
        !self.who.is_empty() && self.who.iter().all(|p| !is_character(p) && is_down(p))
    }

    fn names(&self) -> String {
        self.who.iter().map(|p| p.title.as_str()).collect::<Vec<_>>().join(", ")
    }

    fn to_json(&self) -> Value {
        let who: Vec<&str> = self.who.iter().map(|p| p.slug.as_str()).collect();
        json!({"who": who, "initiative": self.initiative, "bonus": self.bonus})
    }
}

fn is_character(page: &Page) -> bool {
    page.kind == "character"
}

fn is_down(page: &Page) -> bool {
    page.stats["hp"].as_f64().is_some_and(|hp| hp <= 0.0)
}

fn conditions(page: &Page) -> Vec<String> {
    let listed = page.stats["conditions"].as_array().into_iter().flatten();
    listed.filter_map(Value::as_str).map(str::to_string).collect()
}

fn describe(page: &Page) -> String {
    let stat = |key: &str| (!page.stats[key].is_null()).then(|| page.stats[key].to_string().replace('"', ""));
    let mut parts = vec![];
    if let Some(hp) = stat("hp") {
        parts.push(match stat("max_hp") {
            Some(max) => format!("HP {hp}/{max}"),
            None => format!("HP {hp}"),
        });
    }
    if let Some(ac) = stat("ac") {
        parts.push(format!("AC {ac}"));
    }
    if let Some((_, o)) = place::position(page) {
        parts.push(format!("at {}", crate::map::name(o.at)));
    }
    parts.extend(conditions(page));
    format!("{} ({}): {}", page.title, store::short(&page.slug), parts.join(", "))
}

struct Fight {
    before: Option<Page>,
    round: i64,
    turn: usize,
    order: Vec<Entry>,
}

impl Fight {
    async fn load<D: Db>(ctx: &Ctx<'_, D>, campaign: &str) -> Result<Option<Fight>> {
        let Some(page) = store::load(ctx.db, campaign, PAGE).await? else {
            return Ok(None);
        };
        let mut order = vec![];
        for e in page.stats["order"].as_array().into_iter().flatten() {
            let mut who = vec![];
            for name in e["who"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                who.extend(store::load(ctx.db, campaign, name).await?);
            }
            order.push(Entry {
                who,
                initiative: e["initiative"].as_i64().unwrap_or(0),
                bonus: e["bonus"].as_i64().unwrap_or(0),
            });
        }
        // Pages deleted during the fight leave empty places, which keep the turn count right until here.
        let turn = page.stats["turn"].as_u64().unwrap_or(0) as usize;
        let gone = order.iter().take(turn).filter(|e| e.who.is_empty()).count();
        order.retain(|e| !e.who.is_empty());
        Ok(Some(Fight {
            round: page.stats["round"].as_i64().unwrap_or(1),
            turn: turn - gone.min(turn),
            before: Some(page),
            order,
        }))
    }

    fn page(&self, campaign: &str) -> Page {
        Page {
            scope: campaign.into(),
            slug: PAGE.into(),
            title: "Fight".into(),
            kind: "fight".into(),
            summary: "Turn order of the fight going on now.".into(),
            body: String::new(),
            now: String::new(),
            stats: json!({
                "round": self.round,
                "turn": self.turn,
                "order": self.order.iter().map(Entry::to_json).collect::<Vec<_>>(),
            }),
            source: None,
        }
    }

    fn has(&self, slug: &str) -> bool {
        self.order.iter().any(|e| e.who.iter().any(|p| p.slug == slug))
    }

    /// Roll for newcomers and put them in order, without changing whose turn it is.
    fn add(&mut self, newcomers: Vec<Page>, call: &Call) -> Result<Vec<String>> {
        let mut groups: Vec<Vec<Page>> = vec![];
        for page in newcomers {
            let same = |g: &&mut Vec<Page>| page.source.is_some() && g[0].source == page.source && !is_character(&g[0]);
            match groups.iter_mut().find(same) {
                Some(group) if !is_character(&page) => group.push(page),
                _ => groups.push(vec![page]),
            }
        }
        let mut rolls = vec![];
        for who in groups {
            let named = |list: &[String]| who.iter().any(|p| list.contains(&p.slug));
            let edge = Edge::combine(named(&call.advantage), named(&call.surprised));
            let known = initiative(&who[0].stats);
            let bonus = known.unwrap_or(0);
            let rolled = Dice {
                bonus: bonus as i32,
                ..Dice::parse("1d20")?
            }
            .roll(edge)?;
            let entry = Entry {
                who,
                initiative: rolled.total.into(),
                bonus,
            };
            rolls.push(format!(
                "{}: {}{bonus:+} = {}{}{}",
                entry.names(),
                rolled.total - bonus as i32,
                rolled.total,
                rolled
                    .dropped
                    .map_or(String::new(), |d| format!(" with {}, dropping {d}", edge.name())),
                if known.is_none() {
                    " (no initiative or dex on the page, so without a bonus)"
                } else {
                    ""
                },
            ));
            let key = |e: &Entry| (e.initiative, e.is_character(), e.bonus);
            let at = self.order.iter().position(|e| key(e) < key(&entry));
            let at = at.unwrap_or(self.order.len());
            if self.before.is_some() && at <= self.turn {
                self.turn += 1;
            }
            self.order.insert(at, entry);
        }
        Ok(rolls)
    }

    /// Go on to the next one who can act. Returns the names of those passed over.
    fn next(&mut self) -> Vec<String> {
        let mut skipped = vec![];
        for _ in 0..self.order.len() {
            self.turn += 1;
            if self.turn >= self.order.len() {
                self.turn = 0;
                self.round += 1;
            }
            if !self.order[self.turn].is_out() {
                break;
            }
            skipped.push(self.order[self.turn].names());
        }
        skipped
    }

    fn draw(&self) -> String {
        let mut out = format!("Round {}.\n", self.round);
        for (i, e) in self.order.iter().enumerate() {
            let who: Vec<String> = e.who.iter().map(describe).collect();
            out += &format!(
                "{} {} {}\n",
                if i == self.turn { ">" } else { "-" },
                e.initiative,
                who.join("; ")
            );
        }
        let Some(now) = self.order.get(self.turn) else {
            return out + "Nobody is left in the fight. End it.";
        };
        out += &format!("It is the turn of {}.", now.names());
        for p in now.who.iter().filter(|p| is_character(p) && is_down(p)) {
            out += &format!(
                " {} is at 0 hit points and makes a death saving throw, unless stable (guide:death-saving-throw).",
                p.title
            );
        }
        // The same creatures share their traits.
        let mut traits: Vec<String> = vec![];
        for t in now.who.iter().flat_map(|p| rules::turn_traits(&p.stats)) {
            if !traits.contains(&t) {
                traits.push(t);
            }
        }
        if !traits.is_empty() {
            out += &format!("\nTheir traits:\n- {}\n", traits.join("\n- "));
        } else {
            out += " ";
        }
        out + "Resolve this turn, then go on to the next. If players have already said what they do, take their turns in the same answer, and stop where it no longer makes sense."
    }
}

/// The initiative on the page, or the Dexterity modifier.
fn initiative(stats: &Value) -> Option<i64> {
    let own = &stats["initiative"];
    own.as_i64()
        .or_else(|| own.as_str()?.trim().trim_start_matches('+').parse().ok())
        .or_else(|| rules::ability(stats, "dex", false))
}

/// Pass the turn on, for actions that end one; with `only`, if it is that creature's turn.
/// Between turns of the same call a line is enough.
pub async fn next<D: Db>(
    ctx: &Ctx<'_, D>,
    campaign: &str,
    seq: Option<i64>,
    only: Option<&str>,
    last: bool,
) -> Result<String> {
    let mut fight = Fight::load(ctx, campaign).await?.ok_or("no fight is going")?;
    let mut out = String::new();
    let now = fight.order.get(fight.turn);
    if only.is_none_or(|slug| now.is_some_and(|e| e.who.iter().any(|p| p.slug == slug))) {
        out += &over(ctx, &mut fight, seq, true).await?;
        out += &passed_over(&fight.next());
        out += &over(ctx, &mut fight, seq, false).await?;
        keep(ctx, &fight, campaign, seq).await?;
    }
    if last {
        out += &fight.draw();
    } else if let Some(now) = fight.order.get(fight.turn) {
        out += &format!("Round {}, turn of {}.", fight.round, now.names());
    }
    Ok(out)
}

/// Take away what lasted until the start of this turn, or until its end.
async fn over<D: Db>(ctx: &Ctx<'_, D>, fight: &mut Fight, seq: Option<i64>, end: bool) -> Result<String> {
    let mut out = String::new();
    let turn = fight.turn;
    for page in fight.order.get_mut(turn).into_iter().flat_map(|e| &mut e.who) {
        let before = page.clone();
        let title = page.title.clone();
        let Some(list) = page.stats["conditions"].as_array_mut() else {
            continue;
        };
        let ends = |c: &Value| c.as_str().is_some_and(|c| rules::lasts_until(c, &title, end));
        let ended: Vec<String> = list.iter().filter(|c| ends(c)).map(|c| c.to_string()).collect();
        if ended.is_empty() {
            continue;
        }
        list.retain(|c| !ends(c));
        let saved = store::save(page, Some(&before), seq, "stats", "play", &ctx.now);
        ctx.db.batch(saved).await?;
        out += &format!("Over for {}: {}.\n", page.title, ended.join(", "));
    }
    Ok(out)
}

fn passed_over(skipped: &[String]) -> String {
    if skipped.is_empty() {
        return String::new();
    }
    format!("Passed over, at 0 hit points: {}.\n", skipped.join(", "))
}

pub async fn run<D: Db>(ctx: &Ctx<'_, D>, mut call: Call<'_>) -> Result<String> {
    let campaign = call.campaign;
    let mut named = vec![];
    for name in &call.who {
        let page = store::find(ctx.db, campaign, name).await?;
        if store::is_shared(&page.scope) {
            return Err(format!(
                "{0} is in a shared book; bring it in with copy_page first",
                page.reference()
            )
            .into());
        }
        if !named.iter().any(|p: &Page| p.slug == page.slug) {
            named.push(page);
        }
    }
    for list in [&mut call.advantage, &mut call.surprised] {
        for name in list {
            *name = store::find(ctx.db, campaign, name).await?.slug;
        }
    }
    let going = Fight::load(ctx, campaign).await?;
    if call.action == "start" {
        if let Some(f) = going {
            return Err(format!("a fight is already going; end it first, or use join.\n{}", f.draw()).into());
        }
        if named.is_empty() {
            return Err("\"who\" must list everyone in the fight".into());
        }
        let mut fight = Fight {
            before: None,
            round: 1,
            turn: 0,
            order: vec![],
        };
        let rolls = fight.add(named, &call)?;
        return save(ctx, &fight, &call, &rolls).await;
    }
    let Some(mut fight) = going else {
        return Err("no fight is going; use start".into());
    };
    let mut notes = vec![];
    match call.action {
        "show" => return Ok(fight.draw()),
        "next" => {
            let ended = over(ctx, &mut fight, call.seq, true).await?;
            let skipped = fight.next();
            let passed = ended + &passed_over(&skipped) + &over(ctx, &mut fight, call.seq, false).await?;
            notes.extend(passed.lines().map(str::to_string));
        }
        "join" => {
            if let Some(p) = named.iter().find(|p| fight.has(&p.slug)) {
                return Err(format!("{} is in the fight already", p.slug).into());
            }
            if named.is_empty() {
                return Err("\"who\" must list who joins".into());
            }
            notes = fight.add(named, &call)?;
        }
        "leave" => {
            if let Some(p) = named.iter().find(|p| !fight.has(&p.slug)) {
                return Err(format!("{} is not in the fight", p.slug).into());
            }
            if named.is_empty() {
                return Err("\"who\" must list who leaves".into());
            }
            let leaves = |p: &Page| named.iter().any(|n| n.slug == p.slug);
            let mut i = 0;
            while i < fight.order.len() {
                fight.order[i].who.retain(|p| !leaves(p));
                if fight.order[i].who.is_empty() {
                    fight.order.remove(i);
                    if i < fight.turn {
                        fight.turn -= 1;
                    }
                } else {
                    i += 1;
                }
            }
            if fight.turn >= fight.order.len() {
                fight.turn = 0;
                fight.round += 1;
            }
        }
        "end" => return end(ctx, fight, &named, &call).await,
        other => {
            return Err(format!("unknown action \"{other}\"; use start, next, join, leave, show or end").into());
        }
    }
    save(ctx, &fight, &call, &notes).await
}

async fn keep<D: Db>(ctx: &Ctx<'_, D>, fight: &Fight, campaign: &str, seq: Option<i64>) -> Result<()> {
    let page = fight.page(campaign);
    let saved = store::save(&page, fight.before.as_ref(), seq, "fight", "play", &ctx.now);
    ctx.db.batch(saved).await
}

async fn save<D: Db>(ctx: &Ctx<'_, D>, fight: &Fight, call: &Call<'_>, notes: &[String]) -> Result<String> {
    keep(ctx, fight, call.campaign, call.seq).await?;
    let mut out = notes.join("\n");
    if !out.is_empty() {
        out += "\n\n";
    }
    Ok(out + &fight.draw())
}

/// Clear the turn order, take away creatures that are gone for good, and say what is left to tidy.
async fn end<D: Db>(ctx: &Ctx<'_, D>, fight: Fight, gone: &[Page], call: &Call<'_>) -> Result<String> {
    if let Some(p) = gone.iter().find(|p| is_character(p)) {
        return Err(Error(format!(
            "{} is a character, whose page should stay; leave it out of \"who\"",
            p.slug
        )));
    }
    let mut stmts = vec![];
    for page in fight.before.iter().chain(gone) {
        stmts.extend(store::delete(page, call.seq, &ctx.now));
    }
    let left: Vec<&Page> = fight
        .order
        .iter()
        .flat_map(|e| &e.who)
        .filter(|p| !gone.iter().any(|g| g.slug == p.slug))
        .collect();
    let mut maps: Vec<&str> = vec![];
    for (map, _) in left.iter().filter_map(|p| place::position(p)) {
        if !maps.contains(&map) {
            maps.push(map);
        }
    }
    ctx.db.batch(stmts).await?;
    let mut out = format!("The fight is over after {} rounds.", fight.round);
    if !gone.is_empty() {
        let names: Vec<&str> = gone.iter().map(|p| p.slug.as_str()).collect();
        out += &format!(" Removed: {}.", names.join(", "));
    }
    out += "\nStill in the notes:\n";
    for p in &left {
        out += &format!("- {}\n", describe(p));
    }
    let mut check = vec![];
    if left.iter().any(|p| !conditions(p).is_empty()) {
        check.push("clear conditions that ended with the fight".to_string());
    }
    if left.iter().any(|p| !is_character(p)) {
        check.push("write what became of the creatures that remain".to_string());
    }
    if !maps.is_empty() {
        check.push(format!("move those who leave the map {}", maps.join(", ")));
    }
    if !check.is_empty() {
        out += &format!("If it applies: {}.", check.join("; "));
    }
    Ok(out.trim_end().to_string())
}
