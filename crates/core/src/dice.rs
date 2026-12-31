//! Dice notation, honest rolls and exact odds.

use crate::Result;

#[derive(Debug, Clone, PartialEq)]
pub struct Dice {
    /// (count, sides), negative count for subtracted dice.
    pub groups: Vec<(i32, u32)>,
    pub bonus: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Edge {
    #[default]
    None,
    Advantage,
    Disadvantage,
}

impl Edge {
    pub fn parse(text: &str) -> Result<Edge> {
        match text {
            "" | "none" | "normal" => Ok(Edge::None),
            "advantage" => Ok(Edge::Advantage),
            "disadvantage" => Ok(Edge::Disadvantage),
            _ => Err("advantage must be \"advantage\", \"disadvantage\" or \"none\"".into()),
        }
    }

    /// Any number of each cancel out to a plain roll when both are present.
    pub fn combine(advantage: bool, disadvantage: bool) -> Edge {
        match (advantage, disadvantage) {
            (true, false) => Edge::Advantage,
            (false, true) => Edge::Disadvantage,
            _ => Edge::None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Edge::None => "none",
            Edge::Advantage => "advantage",
            Edge::Disadvantage => "disadvantage",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Rolled {
    pub total: i32,
    /// Every die that landed, in order, including the one dropped by an edge.
    pub dice: Vec<(u32, u32)>,
    pub dropped: Option<u32>,
}

impl Dice {
    /// Parse `2d6+3`, `d20 - 1`, `1d8+1d6+2` or a plain number.
    pub fn parse(text: &str) -> Result<Dice> {
        let clean: String = text
            .chars()
            .filter(|c| !c.is_whitespace())
            .map(|c| {
                if c == '−' || c == '–' {
                    '-'
                } else {
                    c.to_ascii_lowercase()
                }
            })
            // Czech and German players write k6 and w6.
            .map(|c| if c == 'k' || c == 'w' { 'd' } else { c })
            .collect();
        let bad = || format!("cannot read dice \"{text}\"; write them like 1d20+5 or 2d6");
        let mut dice = Dice {
            groups: vec![],
            bonus: 0,
        };
        let mut rest = clean.as_str();
        if rest.is_empty() {
            return Err(bad().into());
        }
        while !rest.is_empty() {
            let (sign, body) = match rest.as_bytes()[0] {
                b'+' => (1, &rest[1..]),
                b'-' => (-1, &rest[1..]),
                _ => (1, rest),
            };
            let end = body.find(['+', '-']).unwrap_or(body.len());
            let term = &body[..end];
            rest = &body[end..];
            if let Some((count, sides)) = term.split_once('d') {
                let count: i32 = if count.is_empty() {
                    1
                } else {
                    count.parse().map_err(|_| bad())?
                };
                let sides: u32 = sides.parse().map_err(|_| bad())?;
                if !(1..=100).contains(&count) || !(2..=1000).contains(&sides) || dice.groups.len() > 9 {
                    return Err(bad().into());
                }
                dice.groups.push((sign * count, sides));
            } else {
                let n: i32 = term.parse().map_err(|_| bad())?;
                if n.abs() > 100_000 {
                    return Err(bad().into());
                }
                dice.bonus += sign * n;
            }
        }
        Ok(dice)
    }

    pub fn average(&self) -> f64 {
        self.groups
            .iter()
            .map(|(n, s)| f64::from(*n) * (f64::from(*s) + 1.0) / 2.0)
            .sum::<f64>()
            + f64::from(self.bonus)
    }

    /// Critical hits roll the dice twice but add the bonus once.
    pub fn doubled(&self) -> Dice {
        Dice {
            groups: self.groups.iter().map(|(n, s)| (n * 2, *s)).collect(),
            bonus: self.bonus,
        }
    }

    pub fn roll(&self, edge: Edge) -> Result<Rolled> {
        let mut out = Rolled {
            total: self.bonus,
            dice: vec![],
            dropped: None,
        };
        let mut edge_left = edge != Edge::None;
        for (count, sides) in &self.groups {
            for _ in 0..count.abs() {
                let mut value = die(*sides)?;
                out.dice.push((*sides, value));
                if edge_left && *sides == 20 {
                    edge_left = false;
                    let second = die(20)?;
                    out.dice.push((20, second));
                    let (keep, drop) = match (edge, value > second) {
                        (Edge::Advantage, true) | (Edge::Disadvantage, false) => (value, second),
                        _ => (second, value),
                    };
                    value = keep;
                    out.dropped = Some(drop);
                }
                out.total += count.signum() * value as i32;
            }
        }
        if edge_left {
            return Err("advantage and disadvantage only apply to a d20 roll".into());
        }
        Ok(out)
    }
}

impl std::fmt::Display for Dice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, (n, s)) in self.groups.iter().enumerate() {
            let sign = if *n < 0 {
                "-"
            } else if i > 0 {
                "+"
            } else {
                ""
            };
            write!(f, "{sign}{}d{s}", n.abs())?;
        }
        match (self.groups.is_empty(), self.bonus) {
            (true, b) => write!(f, "{b}"),
            (false, 0) => Ok(()),
            (false, b) => write!(f, "{b:+}"),
        }
    }
}

/// A uniform die from the operating system's random source.
pub fn die(sides: u32) -> Result<u32> {
    let limit = u32::MAX - u32::MAX % sides;
    loop {
        let n = getrandom::u32().map_err(|e| format!("no random numbers: {e}"))?;
        if n < limit {
            return Ok(n % sides + 1);
        }
    }
}

/// Chance that a d20 shows at least `needed`.
pub fn chance(needed: i32, edge: Edge) -> f64 {
    let p = f64::from((21 - needed).clamp(0, 20)) / 20.0;
    match edge {
        Edge::None => p,
        Edge::Advantage => 1.0 - (1.0 - p) * (1.0 - p),
        Edge::Disadvantage => p * p,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_prints() {
        for (text, shown) in [
            ("1d20+4", "1d20+4"),
            ("d20 − 1", "1d20-1"),
            ("2k6+1d4+3", "2d6+1d4+3"),
            ("5", "5"),
            ("1d8-1d4", "1d8-1d4"),
        ] {
            assert_eq!(Dice::parse(text).unwrap().to_string(), shown);
        }
        for bad in ["", "d", "1d1", "abc", "1d20+", "999d6", "2d6*3"] {
            assert!(Dice::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn rolls_stay_in_range_and_are_fair() {
        let mut seen = [0u32; 6];
        for _ in 0..60_000 {
            seen[Dice::parse("1d6").unwrap().roll(Edge::None).unwrap().total as usize - 1] += 1;
        }
        // Six standard deviations around the expected 10 000.
        assert!(seen.iter().all(|n| (9_450..=10_550).contains(n)), "{seen:?}");
        for _ in 0..200 {
            let r = Dice::parse("1d20+5").unwrap().roll(Edge::Advantage).unwrap();
            let best = r.dice.iter().map(|d| d.1).max().unwrap();
            assert_eq!(r.total, best as i32 + 5);
            assert_eq!(r.dice.len(), 2);
        }
        assert!(Dice::parse("2d6").unwrap().roll(Edge::Advantage).is_err());
    }

    #[test]
    fn odds() {
        assert!((chance(11, Edge::None) - 0.5).abs() < 1e-9);
        assert!((chance(11, Edge::Advantage) - 0.75).abs() < 1e-9);
        assert!((chance(11, Edge::Disadvantage) - 0.25).abs() < 1e-9);
        assert_eq!(chance(1, Edge::None), 1.0);
        assert_eq!(chance(21, Edge::Advantage), 0.0);
    }
}
