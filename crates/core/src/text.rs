//! Czech-aware text helpers: folding, slugs, stems and close matches.

/// Lowercase and strip the diacritics used in Czech and its neighbours.
pub fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars().flat_map(char::to_lowercase) {
        match c {
            'á' | 'ä' | 'à' | 'â' | 'ã' | 'å' | 'ą' => out.push('a'),
            'č' | 'ć' | 'ç' => out.push('c'),
            'ď' => out.push('d'),
            'é' | 'ě' | 'ë' | 'è' | 'ê' | 'ę' => out.push('e'),
            'í' | 'ï' | 'ì' | 'î' => out.push('i'),
            'ľ' | 'ĺ' | 'ł' => out.push('l'),
            'ň' | 'ń' | 'ñ' => out.push('n'),
            'ó' | 'ö' | 'ô' | 'ò' | 'õ' | 'ő' | 'ø' => out.push('o'),
            'ř' | 'ŕ' => out.push('r'),
            'š' | 'ś' => out.push('s'),
            'ß' => out.push_str("ss"),
            'ť' => out.push('t'),
            'ú' | 'ů' | 'ü' | 'ù' | 'û' | 'ű' => out.push('u'),
            'ý' | 'ÿ' => out.push('y'),
            'ž' | 'ź' | 'ż' => out.push('z'),
            // Combining marks from decomposed (NFD) input.
            '\u{300}'..='\u{36f}' => {}
            _ => out.push(c),
        }
    }
    out
}

/// An ASCII page ID. `/` separates a story from its parts.
pub fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in fold(text).chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if c == '/' {
            while out.ends_with('-') {
                out.pop();
            }
            if !out.is_empty() && !out.ends_with('/') {
                out.push('/');
            }
        } else if c != '\'' && c != '’' && !out.is_empty() && !out.ends_with(['-', '/']) {
            out.push('-');
        }
    }
    out.trim_end_matches(['-', '/']).to_string()
}

pub fn words(text: &str) -> Vec<String> {
    fold(text)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// Case and possessive endings of Czech nouns and adjectives after folding,
/// longest first, following the "light" stemmer of Dolamic and Savoy.
const ENDINGS: &[&str] = &[
    "atech", "etem", "atum", "ach", "ech", "ich", "eho", "emi", "emu", "ete", "eti", "iho", "imi", "imu", "ata", "aty",
    "ych", "ama", "ami", "ove", "ovi", "ymi", "ymu", "em", "es", "im", "um", "at", "am", "os", "us", "ym", "mi", "ou",
    "ej", "a", "e", "i", "o", "u", "y", "s",
];

/// Reduce a word to a stem shared by its inflected forms. It is applied to both
/// the indexed text and the query, so it only has to be consistent. English
/// text goes through it too, which is harmless and folds plurals.
pub fn stem(word: &str) -> String {
    let mut w = fold(word);
    if w.chars().count() < 4 || w.chars().any(|c| c.is_ascii_digit()) {
        return w;
    }
    for ending in ENDINGS {
        if let Some(rest) = w.strip_suffix(ending)
            && rest.chars().count() >= 3
        {
            w = rest.to_string();
            break;
        }
    }
    for possessive in ["ov", "in"] {
        if let Some(rest) = w.strip_suffix(possessive)
            && rest.chars().count() >= 5
        {
            w = rest.to_string();
            break;
        }
    }
    // Palatalisation: vlk/vlci, kniha/knize, draci/draka, zeleznicni/...
    for (from, to) in [("sk", "sk"), ("ck", "ck"), ("st", "sk"), ("ct", "ck")] {
        if let Some(rest) = w.strip_suffix(from)
            && rest.chars().count() >= 3
        {
            return format!("{rest}{to}");
        }
    }
    let last = w.pop().unwrap_or_default();
    w.push(match last {
        'c' => 'k',
        'z' => 'h',
        other => other,
    });
    // The fleeting e: pes/psa is too short to handle, zamek/zamku is not.
    let chars: Vec<char> = w.chars().collect();
    if let [.., a, 'e', b] = chars[..]
        && chars.len() >= 5
        && !"aeiouy".contains(a)
        && "kcn".contains(b)
    {
        let head: String = chars[..chars.len() - 2].iter().collect();
        return format!("{head}{b}");
    }
    w
}

pub fn stems(text: &str) -> String {
    let mut out: Vec<String> = words(text).iter().map(|w| stem(w)).collect();
    out.dedup();
    out.join(" ")
}

/// An FTS5 query matching any of the words, in any inflection. Ranking puts
/// pages that match more of them first.
pub fn fts_query(query: &str) -> Option<String> {
    let mut terms = Vec::new();
    for word in words(query) {
        terms.push(format!("{{title_stems stems}}:\"{}\"", stem(&word)));
        if word.chars().count() >= 3 {
            terms.push(format!("{{title summary body}}:\"{word}\"*"));
        }
    }
    (!terms.is_empty()).then(|| terms.join(" OR "))
}

/// Links such as `[[guide:goblin-warrior]]` or `[[guide:goblin-warrior|goblins]]`.
pub fn links(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for part in text.split("[[").skip(1) {
        if let Some((inside, _)) = part.split_once("]]") {
            let target = inside.split('|').next().unwrap_or("").trim().to_string();
            if !target.is_empty() && !target.contains('\n') && !out.contains(&target) {
                out.push(target);
            }
        }
    }
    out
}

pub fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cost = diagonal + usize::from(ca != *cb);
            diagonal = row[j + 1];
            row[j + 1] = cost.min(diagonal + 1).min(row[j] + 1);
        }
    }
    row[b.len()]
}

/// The closest few candidates, for "did you mean" messages.
pub fn closest<'a>(wanted: &str, candidates: &'a [String], limit: usize) -> Vec<&'a str> {
    let wanted = fold(wanted);
    let mut scored: Vec<(usize, &str)> = candidates
        .iter()
        .map(|c| {
            let folded = fold(c);
            let contains = folded.contains(&wanted) || wanted.contains(&folded);
            (if contains { 0 } else { distance(&wanted, &folded) }, c.as_str())
        })
        .filter(|(d, c)| *d <= wanted.len().max(c.len()) / 2)
        .collect();
    scored.sort();
    scored.into_iter().take(limit).map(|(_, c)| c).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_are_ascii() {
        assert_eq!(slug("Mlýn U Tří Skřítků"), "mlyn-u-tri-skritku");
        assert_eq!(slug("Zlý mlýn/Sklep č. 2"), "zly-mlyn/sklep-c-2");
        assert_eq!(slug("Žluťoučký kůň!"), "zlutoucky-kun");
    }

    #[test]
    fn czech_forms_share_a_stem() {
        for forms in [
            &[
                "goblin",
                "goblina",
                "goblinů",
                "goblinem",
                "goblini",
                "goblinovi",
                "goblinech",
            ][..],
            &["mlýn", "mlýna", "mlýnem", "mlyn", "mlýny", "mlýnů"],
            &["vlk", "vlka", "vlci", "vlků", "vlky", "vlkem"],
            &["kniha", "knihu", "knize", "knihy", "knihou"],
            &["zámek", "zámku", "zámkem", "zámky"],
            &["starosta", "starosty", "starostovi", "starostou"],
            &["kovář", "kováře", "kovářem", "kováři", "kovářů"],
            &["jeskyně", "jeskyni", "jeskyní", "jeskyních"],
            &["drak", "draka", "draci", "drakem", "draků"],
            &["goblin", "goblins"],
        ] {
            let all: Vec<String> = forms.iter().map(|w| stem(w)).collect();
            assert!(all.iter().all(|s| s == &all[0]), "{forms:?} -> {all:?}");
        }
    }

    #[test]
    fn different_words_keep_different_stems() {
        assert_ne!(stem("vlk"), stem("vlna"));
        assert_ne!(stem("mlýn"), stem("mlynář"));
        assert_ne!(stem("hrad"), stem("hrob"));
    }

    #[test]
    fn finds_links_and_close_matches() {
        assert_eq!(
            links("a [[guide:orc|orcs]] b [[sklep]] [[sklep]]"),
            ["guide:orc", "sklep"]
        );
        let ids = vec!["amber-fox-lantern".to_string(), "silver-owl-bridge".into()];
        assert_eq!(closest("amber-fox-latern", &ids, 3), ["amber-fox-lantern"]);
        assert!(closest("completely different thing", &ids, 3).is_empty());
    }
}
