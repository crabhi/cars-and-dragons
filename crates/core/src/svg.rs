//! Maps as pictures for the debug pages.

use crate::admin::esc;
use crate::map::{Grid, name};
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

pub fn location(grid: &Grid) -> String {
    let (w, h) = ((grid.width + 1) * SIZE, (grid.height + 1) * SIZE);
    let mut out = format!(
        "<svg viewBox=\"0 0 {w} {h}\" style=\"max-width:{w}px;width:100%\" font-family=system-ui font-size=12 text-anchor=middle role=img aria-label=Map>"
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
    for ((x, y), text) in &grid.labels {
        square(
            *x,
            *y,
            &format!("<title>{}</title><circle cx=26 cy=6 r=5 fill=#c33 />", esc(text)),
        );
    }
    for (i, o) in grid.objects.iter().enumerate() {
        let r = o.size * SIZE / 2;
        // Spread hues so that neighbors in the list differ.
        let hue = i * 137 % 360;
        square(
            o.at.0,
            o.at.1,
            &format!(
                "<title>{0}</title><circle cx={r} cy={r} r={1} fill=\"hsl({hue} 60% 40%)\" stroke=#fff stroke-width=2 /><text x={r} y={2} fill=#fff font-weight=bold>{3}</text>",
                esc(&o.page),
                r - 3,
                r + 4,
                i + 1
            ),
        );
    }
    out += "</svg><ul>";
    for (i, o) in grid.objects.iter().enumerate() {
        let _ = write!(out, "<li><b>{}</b> {} at {}</li>", i + 1, esc(&o.page), name(o.at));
    }
    for (at, text) in &grid.labels {
        let _ = write!(out, "<li>{}: {}</li>", name(*at), esc(text));
    }
    out + "</ul>"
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
