//! Who is where. A creature's position is kept in its own stats, so it is only ever in one place,
//! and live maps are drawn from there.

use crate::map::{self, Grid, Object};
use crate::store::{self, Page, STORIES};
use crate::{Ctx, Db, Error, Result, Stmt, stmt};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// Story maps show how a place was written. Only live maps show the game, and only they hold creatures.
pub fn is_story_map(page: &Page) -> bool {
    match page.stats["map"]["use"].as_str() {
        Some(kind) => kind == "story",
        None => store::is_shared(&page.scope) || page.source.as_ref().is_some_and(|s| s.starts_with(STORIES)),
    }
}

/// The live map a page is on, and its place there.
pub fn position(page: &Page) -> Option<(&str, Object)> {
    let p = &page.stats["position"];
    Some((
        p["map"].as_str()?,
        Object {
            page: page.reference(),
            at: map::square(p["at"].as_str()?).ok()?,
            size: p["size"].as_i64().unwrap_or(1).clamp(1, 6) as i32,
            number: p["mark"].as_u64().unwrap_or(1).max(1) as usize,
        },
    ))
}

/// Pages changed by one call, so that its later steps see the earlier ones and all is saved together.
#[derive(Clone)]
pub struct Table<'a> {
    pub campaign: &'a str,
    changed: BTreeMap<String, (Page, Page)>,
}

impl<'a> Table<'a> {
    pub fn new(campaign: &'a str) -> Table<'a> {
        Table {
            campaign,
            changed: BTreeMap::new(),
        }
    }

    pub async fn find<D: Db>(&self, ctx: &Ctx<'_, D>, name: &str) -> Result<Page> {
        let page = store::find(ctx.db, self.campaign, name).await?;
        Ok(self.latest(page))
    }

    pub fn latest(&self, page: Page) -> Page {
        match self.changed.get(&page.slug) {
            Some((_, now)) if now.scope == page.scope => now.clone(),
            _ => page,
        }
    }

    /// The page as it is now, to change in place. Pages of the shared books must not get here.
    pub fn edit(&mut self, page: &Page) -> &mut Page {
        let entry = self.changed.entry(page.slug.clone());
        &mut entry.or_insert_with(|| (page.clone(), page.clone())).1
    }

    pub fn save<D: Db>(&self, ctx: &Ctx<'_, D>, seq: Option<i64>, action: &str) -> Vec<Stmt> {
        let changed = self.changed.values().filter(|(before, after)| before != after);
        changed
            .flat_map(|(before, after)| store::save(ctx, after, Some(before), seq, action, "play"))
            .collect()
    }

    pub fn changed(&self) -> Vec<&Page> {
        self.changed.values().map(|(_, after)| after).collect()
    }

    /// The map with everyone who is on it.
    pub async fn grid<D: Db>(&self, ctx: &Ctx<'_, D>, page: &Page) -> Result<Grid> {
        let mut grid = Grid::from_json(&page.stats["map"])?;
        if is_story_map(page) {
            return Ok(grid);
        }
        grid.objects = self.on(ctx, &page.slug).await?;
        Ok(grid)
    }

    pub async fn on<D: Db>(&self, ctx: &Ctx<'_, D>, map: &str) -> Result<Vec<Object>> {
        let rows = ctx
            .db
            .query(stmt(
                "SELECT * FROM pages WHERE scope = ? AND deleted = 0 AND json_extract(stats, '$.position.map') = ?",
                vec![self.campaign.into(), map.into()],
            ))
            .await?;
        let mut pages: BTreeMap<String, Page> = rows
            .iter()
            .map(Page::from_row)
            .map(|p| (p.slug.clone(), self.latest(p)))
            .collect();
        for (_, page) in self.changed.values() {
            pages.insert(page.slug.clone(), page.clone());
        }
        let here = pages.values().filter_map(position).filter(|(m, _)| *m == map);
        let mut objects: Vec<Object> = here.map(|(_, o)| o).collect();
        objects.sort_by_key(|o| o.number);
        Ok(objects)
    }

    /// Put someone on a live map or move them, with a note if the square is odd.
    pub fn put(
        &mut self,
        grid: &mut Grid,
        map: &str,
        page: &Page,
        at: &str,
        size: Option<i64>,
        notes: &mut Vec<String>,
    ) -> Result<()> {
        if store::is_shared(&page.scope) {
            return Err(Error(format!(
                "{} is in a shared book; bring it in with copy_page first",
                page.reference()
            )));
        }
        let at = grid.check(at)?;
        let name = page.slug.as_str();
        let old = position(page);
        let size = size
            .map(|s| s.clamp(1, 6) as i32)
            .or(old.as_ref().map(|(_, o)| o.size))
            .unwrap_or(1);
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
        let Some(new) = grid.find(name) else {
            return Err("the map is damaged".into());
        };
        let to = map::name(at);
        notes.push(match &old {
            Some((m, o)) if *m == map => format!("{name} ({}): {} -> {to}", new.mark(), map::name(o.at)),
            Some((m, _)) => format!("{name} ({}) at {to}, no longer on {m}", new.mark()),
            None => format!("{name} ({}) at {to}", new.mark()),
        });
        let mut position = json!({"map": map, "at": to, "mark": new.number});
        if size > 1 {
            position["size"] = size.into();
        }
        self.edit(page).stats["position"] = position;
        Ok(())
    }

    /// Take someone off whatever map they are on.
    pub fn take(&mut self, page: &Page) {
        if let Some(stats) = self.edit(page).stats.as_object_mut() {
            stats.remove("position");
        }
    }
}

/// The map's page as others see it, with objects filled in for drawing.
pub async fn grid<D: Db>(ctx: &Ctx<'_, D>, page: &Page) -> Result<Grid> {
    Table::new(&page.scope).grid(ctx, page).await
}

/// What is stored of a live map: the ground and labels, never who is on it.
pub fn live(grid: &Grid) -> Value {
    let mut map = grid.to_json();
    if let Some(m) = map.as_object_mut() {
        m.remove("objects");
        m.insert("use".into(), "live".into());
    }
    map
}
