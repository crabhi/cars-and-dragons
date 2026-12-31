//! Grid maps of five-foot squares, and world maps of places and routes.

use crate::{Error, Result};
use serde_json::{Map, Value, json};
use std::collections::{BinaryHeap, HashMap};

pub const FEET: i32 = 5;
pub const TERRAIN: &[(char, &str)] = &[
    ('#', "wall"),
    ('.', "floor"),
    ('+', "closed door"),
    ('/', "open door"),
    ('~', "water, difficult"),
    (',', "difficult ground"),
    ('T', "tree or pillar, blocks movement and sight"),
    ('o', "furniture or low obstacle, difficult"),
    ('=', "bridge or stairs"),
    (' ', "unexplored"),
];

pub type Point = (i32, i32);

#[derive(Debug, Clone, PartialEq)]
pub struct Object {
    pub page: String,
    pub at: Point,
    pub size: i32,
    /// Its mark on the drawn map, kept for as long as it is there.
    pub number: usize,
}

const MARKS: &[u8] = b"123456789ABCDEFGHIJKLMNOPQRSUVWXYZ";

impl Object {
    pub fn mark(&self) -> char {
        MARKS.get(self.number - 1).map_or('*', |b| char::from(*b))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Grid {
    pub width: i32,
    pub height: i32,
    pub rows: Vec<Vec<char>>,
    pub objects: Vec<Object>,
    pub labels: Vec<(Point, String)>,
}

/// Squares are named like a chessboard: column letters, then the row number.
pub fn square(text: &str) -> Result<Point> {
    let bad = || {
        Error(format!(
            "\"{text}\" is not a square; name squares like C4 (column letter, row number)"
        ))
    };
    let clean = text.trim().to_uppercase();
    let split = clean.find(|c: char| c.is_ascii_digit()).ok_or_else(bad)?;
    let (letters, digits) = clean.split_at(split);
    if letters.is_empty() || letters.len() > 2 || !letters.chars().all(|c| c.is_ascii_uppercase()) {
        return Err(bad());
    }
    let x = letters.bytes().fold(0, |n, b| n * 26 + i32::from(b - b'A') + 1) - 1;
    let y: i32 = digits.parse().map_err(|_| bad())?;
    if !(1..=999).contains(&y) {
        return Err(bad());
    }
    Ok((x, y - 1))
}

pub fn name((x, y): Point) -> String {
    format!("{}{}", column(x), y + 1)
}

fn column(x: i32) -> String {
    let letter = |n: i32| char::from(b'A' + n as u8);
    if x < 26 {
        letter(x).to_string()
    } else {
        format!("{}{}", letter(x / 26 - 1), letter(x % 26))
    }
}

impl Grid {
    pub fn new(width: i64, height: i64) -> Result<Grid> {
        if !(1..=100).contains(&width) || !(1..=100).contains(&height) {
            return Err("a location map can be 1 to 100 squares wide and high".into());
        }
        Ok(Grid {
            width: width as i32,
            height: height as i32,
            rows: vec![vec![' '; width as usize]; height as usize],
            objects: vec![],
            labels: vec![],
        })
    }

    pub fn from_json(v: &Value) -> Result<Grid> {
        let rows: Vec<Vec<char>> = v["rows"]
            .as_array()
            .ok_or("this page has no location map")?
            .iter()
            .map(|r| r.as_str().unwrap_or("").chars().collect())
            .collect();
        let width = rows.iter().map(Vec::len).max().unwrap_or(0);
        let mut grid = Grid::new(width as i64, rows.len() as i64)?;
        for (y, row) in rows.into_iter().enumerate() {
            for (x, c) in row.into_iter().enumerate() {
                grid.rows[y][x] = c;
            }
        }
        for o in v["objects"].as_array().into_iter().flatten() {
            let number = o["number"]
                .as_u64()
                .map_or_else(|| grid.free_number(), |n| n.max(1) as usize);
            grid.objects.push(Object {
                number,
                page: o["page"].as_str().unwrap_or("").into(),
                at: square(o["at"].as_str().unwrap_or(""))?,
                size: o["size"].as_i64().unwrap_or(1).clamp(1, 6) as i32,
            });
        }
        for l in v["labels"].as_array().into_iter().flatten() {
            grid.labels.push((
                square(l["at"].as_str().unwrap_or(""))?,
                l["text"].as_str().unwrap_or("").into(),
            ));
        }
        Ok(grid)
    }

    pub fn to_json(&self) -> Value {
        json!({
            "kind": "location",
            "rows": self.rows.iter().map(|r| r.iter().collect::<String>()).collect::<Vec<_>>(),
            "objects": self.objects.iter().map(|o| {
                let mut v = json!({"page": o.page, "at": name(o.at), "number": o.number});
                if o.size > 1 { v["size"] = o.size.into(); }
                v
            }).collect::<Vec<_>>(),
            "labels": self.labels.iter().map(|(p, t)| json!({"at": name(*p), "text": t})).collect::<Vec<_>>(),
        })
    }

    pub fn inside(&self, (x, y): Point) -> bool {
        (0..self.width).contains(&x) && (0..self.height).contains(&y)
    }

    pub fn get(&self, p: Point) -> char {
        if self.inside(p) {
            self.rows[p.1 as usize][p.0 as usize]
        } else {
            ' '
        }
    }

    fn set(&mut self, p: Point, c: char) {
        if self.inside(p) {
            self.rows[p.1 as usize][p.0 as usize] = c;
        }
    }

    pub fn check(&self, text: &str) -> Result<Point> {
        let p = square(text)?;
        if self.inside(p) {
            return Ok(p);
        }
        Err(format!(
            "{text} is outside the map, which spans A1 to {}",
            name((self.width - 1, self.height - 1))
        )
        .into())
    }

    fn area(&self, change: &Value) -> Result<(Point, Point)> {
        let get = |key: &str| {
            change[key]
                .as_str()
                .ok_or_else(|| Error(format!("this change needs \"{key}\", such as C4")))
        };
        let (a, b) = (self.check(get("from")?)?, self.check(get("to")?)?);
        Ok(((a.0.min(b.0), a.1.min(b.1)), (a.0.max(b.0), a.1.max(b.1))))
    }

    /// Apply one change that only concerns the grid itself.
    pub fn apply(&mut self, op: &str, change: &Value) -> Result<()> {
        match op {
            "fill" => {
                let (a, b) = self.area(change)?;
                let c = terrain(change["terrain"].as_str().unwrap_or(""))?;
                self.each(a, b, |g, p| g.set(p, c));
            }
            "room" => {
                let (a, b) = self.area(change)?;
                self.each(a, b, |g, p| {
                    let edge = p.0 == a.0 || p.0 == b.0 || p.1 == a.1 || p.1 == b.1;
                    // Shared walls keep the doors that are already in them.
                    if !edge || !matches!(g.get(p), '+' | '/') {
                        g.set(p, if edge { '#' } else { '.' });
                    }
                });
            }
            "rows" => {
                let start = self.check(change["at"].as_str().unwrap_or("A1"))?;
                let rows = change["rows"].as_array().ok_or("\"rows\" must be a list of strings")?;
                for (dy, row) in rows.iter().enumerate() {
                    for (dx, c) in row.as_str().unwrap_or("").chars().enumerate() {
                        let p = (start.0 + dx as i32, start.1 + dy as i32);
                        if !self.inside(p) {
                            return Err(format!("the rows reach {}, outside the map", name(p)).into());
                        }
                        self.set(p, terrain(&c.to_string())?);
                    }
                }
            }
            "label" => {
                let p = self.check(change["at"].as_str().unwrap_or(""))?;
                self.labels.retain(|(q, _)| *q != p);
                let text = change["text"].as_str().unwrap_or("");
                if !text.is_empty() {
                    self.labels.push((p, text.into()));
                }
            }
            _ => return Err(format!("unknown change \"{op}\"").into()),
        }
        Ok(())
    }

    fn each(&mut self, a: Point, b: Point, mut f: impl FnMut(&mut Grid, Point)) {
        for y in a.1..=b.1 {
            for x in a.0..=b.0 {
                f(self, (x, y));
            }
        }
    }

    /// Copy an area of a prepared map, at the same coordinates.
    pub fn reveal(&mut self, prepared: &Grid, change: &Value) -> Result<()> {
        let (a, b) = if change["from"].is_null() && change["to"].is_null() {
            ((0, 0), (prepared.width - 1, prepared.height - 1))
        } else {
            prepared.area(change)?
        };
        if !self.inside(b) {
            return Err(format!(
                "the prepared area reaches {}, but this map ends at {}",
                name(b),
                name((self.width - 1, self.height - 1))
            )
            .into());
        }
        self.each(a, b, |g, p| g.set(p, prepared.get(p)));
        Ok(())
    }

    pub fn place(&mut self, page: &str, at: Point, size: i32) {
        if let Some(o) = self.objects.iter_mut().find(|o| o.page == page) {
            (o.at, o.size) = (at, size);
            return;
        }
        let number = self.free_number();
        self.objects.push(Object {
            page: page.into(),
            at,
            size,
            number,
        });
    }

    fn free_number(&self) -> usize {
        (1..).find(|n| self.objects.iter().all(|o| o.number != *n)).unwrap_or(1)
    }

    pub fn find(&self, page: &str) -> Option<&Object> {
        self.objects.iter().find(|o| o.page == page)
    }

    pub fn occupied(&self, object: &Object) -> Vec<Point> {
        (0..object.size)
            .flat_map(|dy| (0..object.size).map(move |dx| (object.at.0 + dx, object.at.1 + dy)))
            .collect()
    }

    /// The map as text, with a letter for each object drawn over the terrain.
    pub fn draw(&self) -> String {
        let mut rows = self.rows.clone();
        let mut key = String::new();
        for o in &self.objects {
            let mark = o.mark();
            for (x, y) in self.occupied(o) {
                if self.inside((x, y)) {
                    rows[y as usize][x as usize] = mark;
                }
            }
            key += &format!("{mark} = {} at {}\n", o.page, name(o.at));
        }
        let mut out = String::from("    ");
        for x in 0..self.width {
            out.push(column(x).chars().last().unwrap_or(' '));
        }
        out.push('\n');
        for (y, row) in rows.iter().enumerate() {
            out += &format!("{:>3} {}\n", y + 1, row.iter().collect::<String>().trim_end());
        }
        if !key.is_empty() {
            out += &format!("\nObjects:\n{key}");
        }
        if !self.labels.is_empty() {
            out += "\nLabels:\n";
            for (p, t) in &self.labels {
                out += &format!("{}: {t}\n", name(*p));
            }
        }
        let used: Vec<String> = TERRAIN
            .iter()
            .filter(|(c, _)| self.rows.iter().flatten().any(|r| r == c))
            .map(|(c, what)| {
                if *c == ' ' {
                    format!("blank {what}")
                } else {
                    format!("{c} {what}")
                }
            })
            .collect();
        out + &format!("\nTerrain: {}. One square is 5 feet.\n", used.join("; "))
    }

    fn cost(&self, p: Point) -> Option<i32> {
        match self.get(p) {
            '#' | 'T' | '+' | ' ' => None,
            '~' | ',' | 'o' => Some(2),
            _ if self.inside(p) => Some(1),
            _ => None,
        }
    }

    /// Feet of movement along the cheapest walkable path, doors opened.
    pub fn walk(&self, from: Point, to: Point) -> Option<i32> {
        let mut best = HashMap::from([(from, 0)]);
        let mut queue = BinaryHeap::from([(0, from)]);
        while let Some((neg, p)) = queue.pop() {
            if p == to {
                return Some(-neg * FEET);
            }
            if -neg > best[&p] {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let q = (p.0 + dx, p.1 + dy);
                let door = self.get(q) == '+';
                let Some(step) = (if door { Some(1) } else { self.cost(q) }) else {
                    continue;
                };
                // No squeezing diagonally past the corner of a wall.
                let corner = |c: Point| matches!(self.get(c), '#' | 'T' | '+' | ' ');
                if dx != 0 && dy != 0 && (corner((p.0 + dx, p.1)) || corner((p.0, p.1 + dy))) {
                    continue;
                }
                let total = -neg + step;
                if best.get(&q).is_none_or(|b| total < *b) {
                    best.insert(q, total);
                    queue.push((-total, q));
                }
            }
        }
        None
    }

    /// The first square that blocks a straight line between two squares.
    pub fn blocker(&self, from: Point, to: Point) -> Option<Point> {
        // Someone in a doorway can lean, so a line from near any corner of the square is enough.
        let lean = [(0.0, 0.0), (-0.4, -0.4), (0.4, -0.4), (-0.4, 0.4), (0.4, 0.4)];
        let blocked = lean.map(|by| self.blocked_line(from, by, to));
        if blocked.iter().any(Option::is_none) {
            return None;
        }
        blocked[0]
    }

    fn blocked_line(&self, from: Point, by: (f64, f64), to: Point) -> Option<Point> {
        let start = (f64::from(from.0) + by.0, f64::from(from.1) + by.1);
        let (dx, dy) = (f64::from(to.0) - start.0, f64::from(to.1) - start.1);
        let steps = (to.0 - from.0).abs().max((to.1 - from.1).abs()) * 4;
        (1..steps)
            .map(|i| {
                let t = f64::from(i) / f64::from(steps);
                ((start.0 + dx * t).round() as i32, (start.1 + dy * t).round() as i32)
            })
            .find(|p| *p != from && *p != to && matches!(self.get(*p), '#' | 'T' | '+'))
    }

    /// Low obstacles or creatures in the way, which may give cover.
    pub fn between(&self, from: Point, to: Point) -> Vec<String> {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let steps = dx.abs().max(dy.abs());
        let mut out = vec![];
        for i in 1..steps {
            let t = f64::from(i) / f64::from(steps);
            let p = (
                (f64::from(from.0) + f64::from(dx) * t).round() as i32,
                (f64::from(from.1) + f64::from(dy) * t).round() as i32,
            );
            if self.get(p) == 'o' {
                out.push(format!("obstacle at {}", name(p)));
            }
            for o in self.objects.iter().filter(|o| self.occupied(o).contains(&p)) {
                out.push(format!("{} at {}", o.page, name(p)));
            }
        }
        out
    }
}

/// Distance on the grid, where a diagonal step counts as one square.
pub fn feet(from: Point, to: Point) -> i32 {
    (from.0 - to.0).abs().max((from.1 - to.1).abs()) * FEET
}

pub fn terrain(text: &str) -> Result<char> {
    let mut chars = text.chars();
    if let (Some(c), None) = (chars.next(), chars.next())
        && TERRAIN.iter().any(|t| t.0 == c)
    {
        return Ok(c);
    }
    let known: Vec<String> = TERRAIN.iter().map(|(c, what)| format!("'{c}' {what}")).collect();
    Err(format!("unknown terrain \"{text}\"; use one of {}", known.join(", ")).into())
}

/// Add or update a place or route on a world map.
pub fn apply_world(world: &mut Map<String, Value>, op: &str, change: &Value) -> Result<()> {
    let text = |key: &str| {
        change[key]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .ok_or_else(|| Error(format!("\"{op}\" needs \"{key}\"")))
    };
    let keys: &[&str] = match op {
        "add_place" | "remove_place" => &["name"],
        "add_route" | "remove_route" => &["from", "to"],
        _ => {
            return Err(
                format!("a world map takes add_place, remove_place, add_route and remove_route, not \"{op}\"").into(),
            );
        }
    };
    for key in keys {
        text(key)?;
    }
    let list = if op.ends_with("place") { "places" } else { "routes" };
    if op == "add_route" {
        for key in ["from", "to"] {
            let place = text(key)?;
            let known = world.get("places").and_then(Value::as_array);
            if !known.is_some_and(|ps| ps.iter().any(|p| p["name"] == *place)) {
                return Err(format!("add the place \"{place}\" before a route to it").into());
            }
        }
    }
    let items = world.entry(list).or_insert_with(|| json!([]));
    let items = items.as_array_mut().ok_or("the world map is damaged")?;
    items.retain(|i| !keys.iter().all(|k| i[*k] == change[*k]));
    if op.starts_with("add") {
        let mut item = change.as_object().cloned().unwrap_or_default();
        item.remove("op");
        items.push(item.into());
    }
    Ok(())
}

pub fn draw_world(world: &Value) -> String {
    let mut out = String::from("Places:\n");
    for p in world["places"].as_array().into_iter().flatten() {
        out += &format!("- {}", p["name"].as_str().unwrap_or("?"));
        if let Some(page) = p["page"].as_str() {
            out += &format!(" [[{page}]]");
        }
        if let Some(text) = p["text"].as_str() {
            out += &format!(": {text}");
        }
        out.push('\n');
    }
    out += "Routes:\n";
    for r in world["routes"].as_array().into_iter().flatten() {
        out += &format!(
            "- {} to {}: {}\n",
            r["from"].as_str().unwrap_or("?"),
            r["to"].as_str().unwrap_or("?"),
            r["travel"].as_str().unwrap_or("travel time not set")
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cellar() -> Grid {
        Grid::from_json(&json!({"rows": [
            "########",
            "#..#...#",
            "#..+.o.#",
            "#..#...#",
            "########"
        ]}))
        .unwrap()
    }

    #[test]
    fn squares() {
        assert_eq!(square("C4").unwrap(), (2, 3));
        assert_eq!(square(" aa10 ").unwrap(), (26, 9));
        assert_eq!(name((27, 0)), "AB1");
        for bad in ["", "4C", "C0", "C", "ABC1", "Č4"] {
            assert!(square(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn walls_block_sight_and_movement() {
        let g = cellar();
        let (left, right) = (square("B2").unwrap(), square("G2").unwrap());
        assert_eq!(feet(left, right), 25);
        assert_eq!(name(g.blocker(left, right).unwrap()), "D2");
        assert!(g.blocker(square("E2").unwrap(), right).is_none());
        // From a doorway in the middle of a wall, diagonally into the room.
        let mut room = Grid::new(8, 5).unwrap();
        room.apply("fill", &json!({"from": "A1", "to": "H5", "terrain": "."}))
            .unwrap();
        room.apply("fill", &json!({"from": "A5", "to": "H5", "terrain": "#"}))
            .unwrap();
        room.apply("fill", &json!({"from": "C5", "to": "C5", "terrain": "/"}))
            .unwrap();
        assert_eq!(room.blocker(square("C5").unwrap(), square("G3").unwrap()), None);
        assert!(room.blocker(square("A5").unwrap(), square("H5").unwrap()).is_some());
        // Through the door in D3, around its frame.
        assert_eq!(g.walk(left, right), Some(25));
        assert_eq!(g.walk(left, square("H1").unwrap()), None);
    }

    #[test]
    fn edits() {
        let mut g = Grid::new(8, 5).unwrap();
        g.reveal(&cellar(), &json!({"from": "A1", "to": "D5"})).unwrap();
        assert_eq!(g.get((3, 2)), '+');
        assert_eq!(g.get((5, 2)), ' ');
        g.apply("room", &json!({"from": "D1", "to": "H5"})).unwrap();
        assert_eq!(g.get((3, 2)), '+', "a shared door survives");
        g.apply("fill", &json!({"from": "D3", "to": "D3", "terrain": "/"}))
            .unwrap();
        g.place("goblin-1", (4, 1), 1);
        g.place("goblin-1", (5, 1), 1);
        assert_eq!(g.objects.len(), 1);
        assert_eq!(Grid::from_json(&g.to_json()).unwrap(), g);
        assert!(g.draw().contains("1 = goblin-1 at F2"));
        assert!(
            g.apply("fill", &json!({"from": "A1", "to": "Z9", "terrain": "."}))
                .is_err()
        );
        assert!(
            g.apply("fill", &json!({"from": "A1", "to": "B2", "terrain": "x"}))
                .is_err()
        );
    }

    #[test]
    fn world_maps() {
        let mut w = Map::new();
        apply_world(&mut w, "add_place", &json!({"op": "add_place", "name": "Lhota"})).unwrap();
        assert!(apply_world(&mut w, "add_route", &json!({"from": "Lhota", "to": "Mlýn"})).is_err());
        apply_world(&mut w, "add_place", &json!({"name": "Mlýn", "text": "starý mlýn"})).unwrap();
        apply_world(
            &mut w,
            "add_route",
            &json!({"from": "Lhota", "to": "Mlýn", "travel": "1 hodina"}),
        )
        .unwrap();
        assert!(draw_world(&w.into()).contains("Lhota to Mlýn: 1 hodina"));
    }
}
