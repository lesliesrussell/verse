//! Key-aware chord vocabulary and deterministic fuzzy matching for the picker.
#[cfg(test)]
use crate::manuscript;
use crate::music;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Key {
    pub root: String,
    pub minor: bool,
    pitch: u8,
}
fn pitch(text: &str) -> Option<u8> {
    let mut chars = text.chars();
    let base: i16 = match chars.next()?.to_ascii_uppercase() {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let accidental: i16 = match chars.next() {
        None => 0,
        Some('#' | '♯') => 1,
        Some('b' | '♭') => -1,
        _ => return None,
    };
    if chars.next().is_some() {
        return None;
    }
    Some((base + accidental).rem_euclid(12) as u8)
}
impl Key {
    pub fn parse(value: &str) -> Option<Self> {
        let value = value.trim();
        let first = value.chars().next()?;
        if !matches!(first.to_ascii_uppercase(), 'A'..='G') {
            return None;
        }
        let mut end = first.len_utf8();
        if value[end..].starts_with(['#', 'b', '♯', '♭']) {
            end += value[end..].chars().next()?.len_utf8();
        }
        let root = value[..end].replace('♯', "#").replace('♭', "b");
        let root = format!("{}{}", root[..1].to_ascii_uppercase(), &root[1..]);
        let pitch = pitch(&root)?;
        let minor = match value[end..].trim() {
            "" | "M" => false,
            "m" => true,
            other => match other.to_ascii_lowercase().as_str() {
                "major" | "maj" => false,
                "minor" | "min" => true,
                _ => return None,
            },
        };
        Some(Self { root, minor, pitch })
    }
    pub fn label(&self) -> String {
        format!(
            "{} {}",
            self.root.replace('#', "♯").replace('b', "♭"),
            if self.minor { "minor" } else { "major" }
        )
    }
    pub fn symbol(&self) -> String {
        format!("{}{}", self.root, if self.minor { "m" } else { "" })
    }
    fn scale(&self, harmonic: bool) -> Vec<u8> {
        let offsets: &[u8] = if !self.minor {
            &[0, 2, 4, 5, 7, 9, 11]
        } else if harmonic {
            &[0, 2, 3, 5, 7, 8, 11]
        } else {
            &[0, 2, 3, 5, 7, 8, 10]
        };
        offsets.iter().map(|v| (self.pitch + v) % 12).collect()
    }
    fn allows(&self, root: u8, intervals: &[u8]) -> bool {
        [false, true].into_iter().any(|harmonic| {
            let scale = self.scale(harmonic);
            intervals.iter().all(|n| scale.contains(&((root + n) % 12)))
        })
    }
    fn spelling(&self, note: u8) -> String {
        let letters = ['C', 'D', 'E', 'F', 'G', 'A', 'B'];
        let start = letters
            .iter()
            .position(|c| self.root.starts_with(*c))
            .unwrap();
        for harmonic in [false, true] {
            for (i, p) in self.scale(harmonic).iter().enumerate() {
                if *p != note {
                    continue;
                }
                let letter = letters[(start + i) % 7];
                let base = pitch(&letter.to_string()).unwrap();
                let difference = (note as i16 - base as i16 + 6).rem_euclid(12) - 6;
                let accidental = match difference {
                    -2 => "bb",
                    -1 => "b",
                    0 => "",
                    1 => "#",
                    2 => "##",
                    _ => continue,
                };
                return format!("{letter}{accidental}");
            }
        }
        let flat = self.root.contains('b')
            || (!self.minor && self.root == "F")
            || (self.minor && ["D", "G", "C", "F"].contains(&self.root.as_str()));
        (if flat { FLATS } else { SHARPS })[note as usize].into()
    }
}
const SHARPS: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];
const FLATS: [&str; 12] = [
    "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B",
];
fn key_value(line: &str) -> Option<&str> {
    let inner = line.trim().strip_prefix('{')?.strip_suffix('}')?;
    let (name, value) = inner.split_once(':')?;
    match name.trim().to_ascii_lowercase().as_str() {
        "key" | "k" => Some(value.trim()),
        "meta" => {
            let value = value.trim();
            let (name, rest) = value.split_once(char::is_whitespace)?;
            name.eq_ignore_ascii_case("key").then_some(rest.trim())
        }
        _ => None,
    }
}
pub fn directive_key(line: &str) -> Option<Key> {
    key_value(line).and_then(Key::parse)
}
#[cfg(test)]
pub fn song_key(body: &str, point: usize) -> Option<Key> {
    let entries: Vec<_> = manuscript::lines(body)
        .into_iter()
        .filter_map(|line| {
            key_value(line.text)
                .and_then(Key::parse)
                .map(|key| (line.range.start, key))
        })
        .collect();
    entries
        .iter()
        .rev()
        .find(|(start, _)| *start <= point)
        .or_else(|| entries.first())
        .map(|(_, key)| key.clone())
}
#[cfg(test)]
pub fn set_song_key(body: &str, point: usize, key: &Key) -> String {
    let lines: Vec<_> = manuscript::lines(body)
        .into_iter()
        .filter(|line| key_value(line.text).is_some())
        .collect();
    let line = lines
        .iter()
        .rev()
        .find(|line| line.range.start <= point)
        .or_else(|| lines.first());
    let directive = format!("{{key: {}}}", key.symbol());
    if let Some(line) = line {
        let mut result = body.to_owned();
        result.replace_range(line.range.clone(), &directive);
        result
    } else {
        format!("{directive}\n{body}")
    }
}

struct Quality {
    suffix: &'static str,
    name: &'static str,
    tones: &'static [u8],
    order: usize,
}
const QUALITIES: &[Quality] = &[
    Quality {
        suffix: "",
        name: "major",
        tones: &[0, 4, 7],
        order: 0,
    },
    Quality {
        suffix: "m",
        name: "minor",
        tones: &[0, 3, 7],
        order: 0,
    },
    Quality {
        suffix: "dim",
        name: "diminished",
        tones: &[0, 3, 6],
        order: 0,
    },
    Quality {
        suffix: "maj7",
        name: "major seventh",
        tones: &[0, 4, 7, 11],
        order: 1,
    },
    Quality {
        suffix: "m7",
        name: "minor seventh",
        tones: &[0, 3, 7, 10],
        order: 1,
    },
    Quality {
        suffix: "7",
        name: "dominant seventh",
        tones: &[0, 4, 7, 10],
        order: 1,
    },
    Quality {
        suffix: "m7b5",
        name: "half diminished seventh",
        tones: &[0, 3, 6, 10],
        order: 1,
    },
    Quality {
        suffix: "dim7",
        name: "diminished seventh",
        tones: &[0, 3, 6, 9],
        order: 1,
    },
    Quality {
        suffix: "sus2",
        name: "suspended second",
        tones: &[0, 2, 7],
        order: 2,
    },
    Quality {
        suffix: "sus4",
        name: "suspended fourth",
        tones: &[0, 5, 7],
        order: 2,
    },
    Quality {
        suffix: "5",
        name: "power chord",
        tones: &[0, 7],
        order: 2,
    },
    Quality {
        suffix: "aug",
        name: "augmented",
        tones: &[0, 4, 8],
        order: 2,
    },
    Quality {
        suffix: "6",
        name: "major sixth",
        tones: &[0, 4, 7, 9],
        order: 3,
    },
    Quality {
        suffix: "m6",
        name: "minor sixth",
        tones: &[0, 3, 7, 9],
        order: 3,
    },
    Quality {
        suffix: "add9",
        name: "add ninth",
        tones: &[0, 2, 4, 7],
        order: 3,
    },
    Quality {
        suffix: "madd9",
        name: "minor add ninth",
        tones: &[0, 2, 3, 7],
        order: 3,
    },
    Quality {
        suffix: "maj9",
        name: "major ninth",
        tones: &[0, 2, 4, 7, 11],
        order: 4,
    },
    Quality {
        suffix: "m9",
        name: "minor ninth",
        tones: &[0, 2, 3, 7, 10],
        order: 4,
    },
    Quality {
        suffix: "9",
        name: "dominant ninth",
        tones: &[0, 2, 4, 7, 10],
        order: 4,
    },
    Quality {
        suffix: "m11",
        name: "minor eleventh",
        tones: &[0, 2, 3, 5, 7, 10],
        order: 4,
    },
    Quality {
        suffix: "13",
        name: "dominant thirteenth",
        tones: &[0, 2, 4, 7, 9, 10],
        order: 4,
    },
    Quality {
        suffix: "maj13",
        name: "major thirteenth",
        tones: &[0, 2, 4, 7, 9, 11],
        order: 4,
    },
];
#[derive(Clone, Debug)]
pub struct Suggestion {
    pub symbol: String,
    pub detail: String,
    order: usize,
    aliases: String,
}
fn normalize(text: &str) -> String {
    let mut text = text
        .replace('♯', "#")
        .replace('♭', "b")
        .replace('Δ', "maj")
        .replace('ø', "m7b5");
    if text
        .chars()
        .next()
        .is_some_and(|c| matches!(c.to_ascii_uppercase(), 'A'..='G'))
    {
        let mut end = 1;
        if text[end..].starts_with(['#', 'b']) {
            end += 1;
        }
        let suffix = &text[end..];
        if suffix.starts_with('M') && !suffix.to_ascii_lowercase().starts_with("maj") {
            text.replace_range(end..end + 1, "maj");
        }
    }
    text.to_ascii_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-' && *c != '_')
        .collect()
}

fn score(query: &str, value: &str) -> Option<usize> {
    if query.is_empty() {
        return Some(0);
    }
    if query == value {
        return Some(0);
    }
    if value.starts_with(query) {
        return Some(10 + value.len() - query.len());
    }
    if let Some(index) = value.find(query) {
        return Some(30 + index + value.len() - query.len());
    }
    let mut found = 0;
    let mut previous = 0;
    let mut cost = 80;
    let query: Vec<_> = query.chars().collect();
    for (i, c) in value.chars().enumerate() {
        if query.get(found) == Some(&c) {
            cost += i.saturating_sub(previous);
            previous = i;
            found += 1;
            if found == query.len() {
                return Some(cost);
            }
        }
    }
    None
}
pub fn suggestions(
    key: Option<&Key>,
    all: bool,
    query: &str,
    current: Option<&str>,
) -> Vec<Suggestion> {
    let mut candidates = vec![];
    for root in 0..12u8 {
        let name = key
            .map(|k| k.spelling(root))
            .unwrap_or_else(|| SHARPS[root as usize].into());
        let degree = key
            .and_then(|k| k.scale(false).iter().position(|n| *n == root))
            .unwrap_or(root as usize + 7);
        for quality in QUALITIES {
            if !all && key.is_some_and(|k| !k.allows(root, quality.tones)) {
                continue;
            }
            let base = format!("{name}{}", quality.suffix);
            let aliases = format!(
                "{name}{} {name}{}",
                quality.name,
                quality
                    .name
                    .replace("seventh", "7")
                    .replace("ninth", "9")
                    .replace("eleventh", "11")
                    .replace("thirteenth", "13")
            );
            candidates.push(Suggestion {
                symbol: base.clone(),
                detail: quality.name.into(),
                order: quality.order * 100 + degree,
                aliases: aliases.clone(),
            });
            for interval in quality.tones.iter().skip(1) {
                let bass = (root + interval) % 12;
                let bass_name = key
                    .map(|k| k.spelling(bass))
                    .unwrap_or_else(|| SHARPS[bass as usize].into());
                candidates.push(Suggestion {
                    symbol: format!("{base}/{bass_name}"),
                    detail: format!("{} · {bass_name} bass", quality.name),
                    order: 1000 + quality.order * 100 + degree,
                    aliases: format!("{aliases} {bass_name} bass"),
                });
            }
        }
    }
    // Never strand an already-placed chord when it is outside the current key.
    if let Some(symbol) = current.filter(|symbol| !candidates.iter().any(|c| c.symbol == *symbol)) {
        candidates.push(Suggestion {
            symbol: symbol.into(),
            detail: "Current chord · outside key".into(),
            order: 0,
            aliases: symbol.into(),
        });
    }
    if (all || key.is_none()) && !query.trim().is_empty() {
        let raw = query.trim().replace('♯', "#").replace('♭', "b");
        let symbol = format!(
            "{}{}",
            raw[..raw.chars().next().unwrap().len_utf8()].to_ascii_uppercase(),
            &raw[raw.chars().next().unwrap().len_utf8()..]
        );
        if music::Chord::parse(&symbol).is_some()
            && !candidates
                .iter()
                .any(|c| normalize(&c.symbol) == normalize(&symbol))
        {
            candidates.push(Suggestion {
                symbol: symbol.clone(),
                detail: "Custom chord".into(),
                order: 0,
                aliases: symbol,
            });
        }
    }
    let query = normalize(query);
    let mut matches: Vec<_> = candidates
        .into_iter()
        .filter_map(|c| {
            let score = score(&query, &normalize(&c.symbol))
                .into_iter()
                .chain(score(&query, &normalize(&c.aliases)).map(|s| s + 20))
                .min()?;
            Some((score, c))
        })
        .collect();
    matches.sort_by(|(a, x), (b, y)| {
        a.cmp(b)
            .then(x.order.cmp(&y.order))
            .then(x.symbol.len().cmp(&y.symbol.len()))
            .then(x.symbol.cmp(&y.symbol))
    });
    matches.into_iter().map(|(_, c)| c).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_and_key_parsing_handle_case_and_non_ascii_input_safely() {
        for input in ["", "🎵", "é minor", "D dorian", "C??"] {
            assert!(Key::parse(input).is_none());
        }
        let key = Key::parse("c Major").unwrap();
        assert_eq!(
            suggestions(Some(&key), false, "C Major 7", None)[0].symbol,
            "Cmaj7"
        );
        assert_eq!(
            suggestions(Some(&key), false, "CM7", None)[0].symbol,
            "Cmaj7"
        );
        assert_eq!(Key::parse("E♭ minor").unwrap().label(), "E♭ minor");
    }
    #[test]
    fn major_key_limits_tones_and_orders_its_seven_triads_first() {
        let key = Key::parse("C major").unwrap();
        let results = suggestions(Some(&key), false, "", None);
        assert_eq!(
            results
                .iter()
                .take(7)
                .map(|c| c.symbol.as_str())
                .collect::<Vec<_>>(),
            vec!["C", "Dm", "Em", "F", "G", "Am", "Bdim"]
        );
        assert!(
            !results
                .iter()
                .any(|c| c.symbol == "D" || c.symbol == "C7" || c.symbol == "Fm")
        );
        assert!(results.iter().any(|c| c.symbol == "G7"));
        assert_eq!(suggestions(Some(&key), false, "am7", None)[0].symbol, "Am7");
        assert_eq!(
            suggestions(Some(&key), false, "c major 7", None)[0].symbol,
            "Cmaj7"
        );
    }
    #[test]
    fn minor_key_includes_natural_and_harmonic_choices_and_key_spelling() {
        let key = Key::parse("Am").unwrap();
        let choices = suggestions(Some(&key), false, "", None);
        for name in ["Am", "Dm", "E", "E7", "G#dim7"] {
            assert!(choices.iter().any(|c| c.symbol == name), "{name}");
        }
        assert!(!choices.iter().any(|c| c.symbol == "A"));
        let flat = Key::parse("Bb").unwrap();
        assert!(
            suggestions(Some(&flat), false, "", None)
                .iter()
                .any(|c| c.symbol == "Eb")
        );
        let sharp = Key::parse("F#").unwrap();
        assert!(
            suggestions(Some(&sharp), false, "", None)
                .iter()
                .any(|c| c.symbol == "E#dim")
        );
    }
    #[test]
    fn fuzzy_search_inversions_and_explicit_outside_key_choices() {
        let key = Key::parse("C").unwrap();
        assert_eq!(
            suggestions(Some(&key), false, "cmj7", None)[0].symbol,
            "Cmaj7"
        );
        assert_eq!(suggestions(Some(&key), false, "c/e", None)[0].symbol, "C/E");
        assert!(
            !suggestions(Some(&key), false, "F#", None)
                .iter()
                .any(|c| c.symbol == "F#")
        );
        assert_eq!(suggestions(Some(&key), true, "F#", None)[0].symbol, "F#");
        assert_eq!(
            suggestions(Some(&key), false, "F#", Some("F#"))[0].symbol,
            "F#"
        );
        assert!(suggestions(Some(&key), false, "xyzzy", None).is_empty());
    }
    #[test]
    fn key_directives_are_read_and_updated_without_touching_lyrics() {
        let body = "{meta: key Bb minor}\n[Verse]\nCafé river\n{key: D}\nmoon";
        assert_eq!(
            song_key(body, body.find("river").unwrap()).unwrap().label(),
            "B♭ minor"
        );
        assert_eq!(song_key(body, body.len()).unwrap().label(), "D major");
        let updated = set_song_key(
            body,
            body.find("river").unwrap(),
            &Key::parse("Am").unwrap(),
        );
        assert_eq!(updated, "{key: Am}\n[Verse]\nCafé river\n{key: D}\nmoon");
        assert_eq!(
            set_song_key("Café river", 0, &Key::parse("C").unwrap()),
            "{key: C}\nCafé river"
        );
        assert!(Key::parse("D dorian").is_none());
    }
}
