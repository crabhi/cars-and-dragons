//! Maps as pictures for the debug pages.

use crate::admin::{Names, esc};
use crate::map::{Grid, TERRAIN, name};
use serde_json::Value;
use std::collections::HashMap;
use std::f64::consts::TAU;
use std::fmt::Write;

const SIZE: i32 = 32;

fn color(terrain: char) -> &'static str {
    match terrain {
        '#' => "#4a4540",
        '.' => "#e9e1cf",
        '+' | '/' => "#a86b32",
        '~' => "#8fb8d0",
        ',' => "#cbbd94",
        'T' => "#6f8f5a",
        'o' => "#c9b391",
        '=' => "#d3c3a0",
        _ => "#24211e",
    }
}

/// Labels get letters, as creatures have numbers.
fn letter(i: usize) -> String {
    let c = char::from(b'a' + (i % 26) as u8);
    if i < 26 { c.into() } else { format!("{c}{}", i / 26 + 1) }
}

pub fn location(grid: &Grid, names: &Names) -> String {
    let (w, h) = ((grid.width + 1) * SIZE, (grid.height + 1) * SIZE);
    let mut out = format!(
        "<div class=map><svg viewBox=\"0 0 {w} {h}\" style=\"max-width:{w}px;width:100%\" font-family=system-ui font-size=12 text-anchor=middle role=img aria-label=Map>"
    );
    let mut square = |x: i32, y: i32, inside: &str| {
        let _ = write!(
            out,
            "<g transform=\"translate({} {})\">{inside}</g>",
            (x + 1) * SIZE,
            (y + 1) * SIZE
        );
    };
    for x in 0..grid.width {
        let label = name((x, 0));
        square(
            x,
            -1,
            &format!(
                "<text x=16 y=22 fill=currentColor>{}</text>",
                label.trim_end_matches('1')
            ),
        );
    }
    for y in 0..grid.height {
        square(-1, y, &format!("<text x=16 y=20 fill=currentColor>{}</text>", y + 1));
        for x in 0..grid.width {
            let t = grid.get((x, y));
            let mut cell = format!("<rect width=32 height=32 fill={} stroke=#0003 />", color(t));
            cell += match t {
                '+' => "<path d=\"M4 4h24v24H4z\" fill=none stroke=#5a3310 stroke-width=2 />",
                '/' => "<path d=\"M4 28L28 4\" stroke=#5a3310 stroke-width=4 />",
                'T' => "<circle cx=16 cy=16 r=12 fill=#48603a />",
                'o' => "<rect x=7 y=9 width=18 height=14 rx=3 fill=#8d6f47 />",
                '=' => "<path d=\"M4 8h24M4 16h24M4 24h24\" stroke=#7a6440 stroke-width=2 />",
                '~' => "<path d=\"M5 12q5 -5 11 0t11 0M5 22q5 -5 11 0t11 0\" fill=none stroke=#4d7f9c />",
                _ => "",
            };
            square(x, y, &cell);
        }
    }
    for (i, ((x, y), text)) in grid.labels.iter().enumerate() {
        square(
            *x,
            *y,
            &format!(
                "<title>{}</title><circle cx=23 cy=9 r=8 fill=#a3261b stroke=#fff /><text x=23 y=13 fill=#fff font-size=11>{}</text>",
                esc(text),
                letter(i)
            ),
        );
    }
    // Spread hues so that neighbors in the list differ.
    let color_of = |number: usize| format!("hsl({} 60% 36%)", number * 137 % 360);
    for o in &grid.objects {
        let r = o.size * SIZE / 2;
        let token = format!(
            "<title>{0}</title><circle cx={r} cy={r} r={1} fill=\"{4}\" stroke=#fff stroke-width=2 /><text x={r} y={2} fill=#fff font-weight=bold>{3}</text>",
            esc(&names.title(&o.page)),
            r - 3,
            r + 4,
            o.mark(),
            color_of(o.number)
        );
        let token = match names.href(&o.page) {
            Some(at) => format!("<a href=\"{at}\">{token}</a>"),
            None => token,
        };
        square(o.at.0, o.at.1, &token);
    }
    out += "</svg><ul class=legend>";
    for o in &grid.objects {
        let hp = names
            .hp(&o.page)
            .map_or(String::new(), |(hp, max)| format!(", HP {hp} / {max}"));
        let _ = write!(
            out,
            "<li><span class=mark style=\"background:{}\">{}</span>{} <small>{}{hp}</small></li>",
            color_of(o.number),
            o.mark(),
            names.link(&o.page, None),
            name(o.at)
        );
    }
    for (i, (at, text)) in grid.labels.iter().enumerate() {
        let _ = write!(
            out,
            "<li><span class=mark style=\"background:#a3261b\">{}</span>{} <small>{}</small></li>",
            letter(i),
            esc(text),
            name(*at)
        );
    }
    out += "</ul><details><summary>What the colors mean</summary><ul class=legend>";
    for (c, what) in TERRAIN
        .iter()
        .filter(|(c, _)| grid.rows.iter().flatten().any(|r| r == c))
    {
        let _ = write!(
            out,
            "<li><span class=tile style=\"background:{}\"></span>{}</li>",
            color(*c),
            esc(what)
        );
    }
    out + "</ul></details></div>"
}

/// Places on a circle, joined by routes. World maps have no coordinates.
pub fn world(map: &Value) -> String {
    let empty = vec![];
    let places = map["places"].as_array().unwrap_or(&empty);
    let mut at = HashMap::new();
    for (i, p) in places.iter().enumerate() {
        let angle = TAU * i as f64 / places.len() as f64;
        at.insert(
            p["name"].as_str().unwrap_or(""),
            (400.0 + 270.0 * angle.sin(), 220.0 - 170.0 * angle.cos()),
        );
    }
    let mut out = String::from(
        "<svg viewBox=\"0 0 800 450\" style=\"max-width:800px;width:100%\" font-family=system-ui font-size=14 text-anchor=middle role=img aria-label=Map>",
    );
    for r in map["routes"].as_array().unwrap_or(&empty) {
        let end = |key: &str| at.get(r[key].as_str().unwrap_or(""));
        if let (Some(a), Some(b)) = (end("from"), end("to")) {
            let _ = write!(
                out,
                "<path d=\"M{} {}L{} {}\" stroke=currentColor stroke-dasharray=6 /><text x={} y={} fill=currentColor font-size=12>{}</text>",
                a.0,
                a.1,
                b.0,
                b.1,
                (a.0 + b.0) / 2.0,
                (a.1 + b.1) / 2.0 - 5.0,
                esc(r["travel"].as_str().unwrap_or(""))
            );
        }
    }
    for (name, (x, y)) in &at {
        let _ = write!(
            out,
            "<circle cx={x} cy={y} r=8 fill=#c33 /><text x={x} y={} fill=currentColor>{}</text>",
            y + 25.0,
            esc(name)
        );
    }
    out + "</svg>"
}
