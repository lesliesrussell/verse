//! Offline US English pronunciation tools. Data and attribution: assets/CMUDICT-LICENSE.
use std::{
    collections::{BTreeSet, HashMap},
    sync::OnceLock,
};
use unicode_segmentation::UnicodeSegmentation;

/// Explicit searches take priority; an empty field follows the manuscript caret.
pub fn desk_query(body: &str, cursor: usize, typed: &str) -> String {
    if !typed.trim().is_empty() {
        return typed.trim().to_owned();
    }
    if cursor > body.len() || !body.is_char_boundary(cursor) {
        return String::new();
    }
    body.unicode_word_indices()
        .find(|(start, word)| {
            *start <= cursor
                && cursor <= *start + word.len()
                && word.chars().any(char::is_alphabetic)
        })
        .map(|(_, word)| word.to_owned())
        .unwrap_or_default()
}

static DICTIONARY: OnceLock<Dictionary> = OnceLock::new();
pub fn dictionary() -> &'static Dictionary {
    DICTIONARY.get_or_init(|| Dictionary::parse(include_str!("../assets/cmudict.dict")))
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RhymeMode {
    Perfect,
    Assonance,
    Slant,
    Consonance,
    Multisyllabic,
    Pararhyme,
}
impl RhymeMode {
    pub const ALL: [Self; 6] = [
        Self::Perfect,
        Self::Slant,
        Self::Assonance,
        Self::Consonance,
        Self::Multisyllabic,
        Self::Pararhyme,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Perfect => "Perfect",
            Self::Slant => "Slant / near",
            Self::Assonance => "Vowel echoes",
            Self::Consonance => "Consonance",
            Self::Multisyllabic => "Multisyllabic",
            Self::Pararhyme => "Pararhyme",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::Perfect => "Matching sounds from the last stressed vowel.",
            Self::Slant => "A related ending sound or added consonant; try aloud.",
            Self::Assonance => "Matching vowel sounds; consonants may differ.",
            Self::Consonance => "Matching ending consonants with different vowels.",
            Self::Multisyllabic => "Perfect rhymes extending across two or more syllables.",
            Self::Pararhyme => "Matching consonant frames with different vowels.",
        }
    }
}
fn vowel_phone(p: &str) -> bool {
    matches!(
        p,
        "AA" | "AE"
            | "AH"
            | "AO"
            | "AW"
            | "AY"
            | "EH"
            | "ER"
            | "EY"
            | "IH"
            | "IY"
            | "OW"
            | "OY"
            | "UH"
            | "UW"
    )
}
fn consonants_from_phones(p: &str) -> String {
    p.split_whitespace()
        .map(|p| p.trim_end_matches(|c: char| c.is_ascii_digit()))
        .filter(|p| !vowel_phone(p))
        .collect::<Vec<_>>()
        .join(" ")
}
fn deletions(tail: &str) -> Vec<String> {
    let phones: Vec<_> = tail.split_whitespace().collect();
    (0..phones.len())
        .map(|skip| {
            phones
                .iter()
                .enumerate()
                .filter_map(|(i, p)| (i != skip).then_some(*p))
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}
fn related_sound(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    const PAIRS: &[(&str, &str)] = &[
        ("AA", "AO"),
        ("AA", "AW"),
        ("AO", "AW"),
        ("AE", "EH"),
        ("AE", "AH"),
        ("EH", "EY"),
        ("EH", "IH"),
        ("IH", "IY"),
        ("OW", "AO"),
        ("OW", "UW"),
        ("UH", "UW"),
        ("AY", "EY"),
        ("ER", "AH"),
        ("P", "B"),
        ("T", "D"),
        ("K", "G"),
        ("F", "V"),
        ("TH", "DH"),
        ("S", "Z"),
        ("SH", "ZH"),
        ("S", "SH"),
        ("Z", "ZH"),
        ("M", "N"),
        ("N", "NG"),
        ("M", "NG"),
        ("L", "R"),
        ("CH", "JH"),
    ];
    PAIRS
        .iter()
        .any(|&(x, y)| (a == x && b == y) || (a == y && b == x))
}
fn spelled_out(word: &str, phones: &str) -> bool {
    if word.len() < 2 || !word.bytes().all(|b| b.is_ascii_lowercase()) {
        return false;
    }
    const LETTERS: [&str; 26] = [
        "EY",
        "B IY",
        "S IY",
        "D IY",
        "IY",
        "EH F",
        "JH IY",
        "EY CH",
        "AY",
        "JH EY",
        "K EY",
        "EH L",
        "EH M",
        "EH N",
        "OW",
        "P IY",
        "K Y UW",
        "AA R",
        "EH S",
        "T IY",
        "Y UW",
        "V IY",
        "D AH B AH L Y UW",
        "EH K S",
        "W AY",
        "Z IY",
    ];
    let spoken = phones
        .split_whitespace()
        .map(|p| p.trim_end_matches(|c: char| c.is_ascii_digit()))
        .collect::<Vec<_>>()
        .join(" ");
    word.bytes()
        .map(|b| LETTERS[(b - b'a') as usize])
        .collect::<Vec<_>>()
        .join(" ")
        == spoken
}
fn frequency_ranks() -> &'static HashMap<&'static str, usize> {
    static RANKS: OnceLock<HashMap<&'static str, usize>> = OnceLock::new();
    RANKS.get_or_init(|| {
        include_str!("../assets/english-frequency.txt")
            .lines()
            .enumerate()
            .filter_map(|(i, line)| Some((line.split_whitespace().next()?, i)))
            .collect()
    })
}
fn near(a: &str, b: &str) -> bool {
    if a == b {
        return false;
    }
    let a: Vec<_> = a.split_whitespace().collect();
    let b: Vec<_> = b.split_whitespace().collect();
    if a.len().abs_diff(b.len()) > 1 {
        return false;
    }
    if a.len() == b.len() {
        let changes: Vec<_> = a.iter().zip(&b).filter(|(a, b)| a != b).collect();
        return changes.len() == 1 && related_sound(changes[0].0, changes[0].1);
    }
    let (short, long) = if a.len() < b.len() {
        (&a, &b)
    } else {
        (&b, &a)
    };
    (0..long.len()).any(|skip| {
        !vowel_phone(long[skip])
            && long
                .iter()
                .enumerate()
                .filter_map(|(i, p)| (i != skip).then_some(p))
                .eq(short.iter())
    })
}
fn mode_matches(mode: RhymeMode, a: &Pronunciation, b: &Pronunciation) -> bool {
    match mode {
        RhymeMode::Perfect => a.rhyme == b.rhyme,
        RhymeMode::Assonance => a.vowels == b.vowels,
        RhymeMode::Slant => near(&a.rhyme, &b.rhyme),
        RhymeMode::Consonance => {
            !a.consonants.is_empty() && a.consonants == b.consonants && a.vowels != b.vowels
        }
        RhymeMode::Multisyllabic => a.rhyme == b.rhyme && a.vowels.split_whitespace().count() >= 2,
        RhymeMode::Pararhyme => !a.frame.is_empty() && a.frame == b.frame && a.vowels != b.vowels,
    }
}

#[derive(Clone, Debug)]
struct Pronunciation {
    syllables: usize,
    stress: String,
    rhyme: String,
    vowels: String,
    phonemes: String,
    consonants: String,
    frame: String,
    spelled_out: bool,
}
#[derive(Clone, Debug)]
pub struct ReadingOption {
    pub pattern: String,
    pub phonemes: String,
}
pub struct Dictionary {
    words: HashMap<&'static str, Vec<Pronunciation>>,
    rhymes: HashMap<String, Vec<&'static str>>,
    vowels: HashMap<String, Vec<&'static str>>,
    consonances: HashMap<String, Vec<&'static str>>,
    frames: HashMap<String, Vec<&'static str>>,
    near: HashMap<String, Vec<&'static str>>,
}
#[derive(Clone, Debug)]
pub struct Rhyme {
    pub word: &'static str,
    pub syllables: usize,
}
#[derive(Debug)]
pub struct RhymeResults {
    pub words: Vec<Rhyme>,
    pub known: bool,
}
#[derive(Debug, Default)]
pub struct Line {
    pub number: usize,
    pub min: usize,
    pub max: usize,
    pub estimated: usize,
    pub stress: String,
}
impl Line {
    pub fn count(&self) -> String {
        let count = if self.min == self.max {
            self.min.to_string()
        } else {
            format!("{}–{}", self.min, self.max)
        };
        if self.estimated > 0 {
            format!("~{count}")
        } else {
            count
        }
    }
}
/// Independent fields let the native gutter give each value a fixed column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GutterAnnotation {
    pub syllables: String,
    pub rhyme: &'static str,
    pub scheme: String,
}
fn scheme_letter(mut index: usize) -> String {
    let mut letters = vec![];
    loop {
        letters.push((b'A' + (index % 26) as u8) as char);
        if index < 26 {
            break;
        }
        index = index / 26 - 1;
    }
    letters.into_iter().rev().collect()
}
#[derive(Default)]
pub struct Document {
    pub words: usize,
    pub lines: Vec<Line>,
}
impl Dictionary {
    pub fn readings(&self, word: &str) -> Vec<ReadingOption> {
        self.words
            .get(normalize(word).as_str())
            .map(|p| {
                p.iter()
                    .map(|p| ReadingOption {
                        pattern: p.stress.clone(),
                        phonemes: p.phonemes.clone(),
                    })
                    .collect()
            })
            .unwrap_or_default()
    }
    pub fn analyze_with_readings(
        &self,
        body: &str,
        readings: &[crate::poetics::Reading],
    ) -> Document {
        if readings.is_empty() {
            return self.analyze(body);
        }
        let mut result = Document::default();
        let all = crate::poetics::tokens(self, body, 0..body.len(), readings);
        let mut tokens = all.iter().peekable();
        for line in crate::manuscript::lines(body) {
            if line.kind != crate::manuscript::LineType::Lyric {
                continue;
            }
            let mut row = Line {
                number: line.row + 1,
                ..Default::default()
            };
            while tokens
                .peek()
                .is_some_and(|t| t.range.start < line.range.end)
            {
                let token = tokens.next().unwrap();
                result.words += 1;
                row.min += token.min;
                row.max += token.max;
                row.estimated += usize::from(token.estimated);
                if !row.stress.is_empty() {
                    row.stress.push(' ');
                }
                row.stress
                    .push_str(&crate::poetics::symbols(&token.pattern));
            }
            if !row.stress.is_empty() {
                result.lines.push(row);
            }
        }
        result
    }
    fn parse(data: &'static str) -> Self {
        let mut words: HashMap<&'static str, Vec<Pronunciation>> = HashMap::new();
        let mut rhymes: HashMap<String, Vec<&'static str>> = HashMap::new();
        let mut vowels: HashMap<String, Vec<&'static str>> = HashMap::new();
        let mut consonances: HashMap<String, Vec<&'static str>> = HashMap::new();
        let mut frames: HashMap<String, Vec<&'static str>> = HashMap::new();
        let mut near: HashMap<String, Vec<&'static str>> = HashMap::new();
        for line in data.lines() {
            let mut tokens = line.split('#').next().unwrap_or("").split_whitespace();
            let Some(variant) = tokens.next() else {
                continue;
            };
            let word = variant.split('(').next().unwrap();
            let phones: Vec<_> = tokens.collect();
            if phones.is_empty() {
                continue;
            }
            let stress: String = phones
                .iter()
                .filter_map(|p| p.chars().last().filter(char::is_ascii_digit))
                .collect();
            if stress.is_empty() {
                continue;
            }
            let vowel = |p: &&str| p.ends_with(|c: char| c.is_ascii_digit());
            let tail = phones
                .iter()
                .rposition(|p| p.ends_with('1') || p.ends_with('2'))
                .or_else(|| phones.iter().rposition(vowel))
                .unwrap();
            let stripped = |p: &&'static str| p.trim_end_matches(|c: char| c.is_ascii_digit());
            let rhyme = phones[tail..]
                .iter()
                .map(stripped)
                .collect::<Vec<_>>()
                .join(" ");
            let vowel_key = phones[tail..]
                .iter()
                .filter(|p| vowel(p))
                .map(stripped)
                .collect::<Vec<_>>()
                .join(" ");
            let consonants = consonants_from_phones(&rhyme);
            let frame = consonants_from_phones(&phones.join(" "));
            if !consonants.is_empty() {
                consonances
                    .entry(consonants.clone())
                    .or_default()
                    .push(word);
            }
            if !frame.is_empty() {
                frames.entry(frame.clone()).or_default().push(word);
            }
            for signature in deletions(&rhyme) {
                near.entry(signature).or_default().push(word);
            }
            rhymes.entry(rhyme.clone()).or_default().push(word);
            vowels.entry(vowel_key.clone()).or_default().push(word);
            words.entry(word).or_default().push(Pronunciation {
                syllables: stress.len(),
                stress,
                rhyme,
                vowels: vowel_key,
                spelled_out: spelled_out(word, &phones.join(" ")),
                phonemes: phones.join(" "),
                consonants,
                frame,
            });
        }
        for index in [
            &mut rhymes,
            &mut vowels,
            &mut consonances,
            &mut frames,
            &mut near,
        ] {
            for group in index.values_mut() {
                group.sort_unstable();
                group.dedup();
            }
        }
        Self {
            words,
            rhymes,
            vowels,
            consonances,
            frames,
            near,
        }
    }
    pub fn word_count(&self) -> usize {
        self.words.len()
    }
    pub fn rhymes(&self, query: &str, mode: RhymeMode, syllables: u8) -> RhymeResults {
        let query = normalize(query);
        let Some(pronunciations) = self.words.get(query.as_str()) else {
            return RhymeResults {
                words: vec![],
                known: false,
            };
        };
        let mut matching = BTreeSet::new();
        for p in pronunciations {
            let group = match mode {
                RhymeMode::Perfect | RhymeMode::Multisyllabic => self.rhymes.get(&p.rhyme),
                RhymeMode::Assonance => self.vowels.get(&p.vowels),
                RhymeMode::Consonance => self.consonances.get(&p.consonants),
                RhymeMode::Pararhyme => self.frames.get(&p.frame),
                RhymeMode::Slant => self.near.get(&p.rhyme),
            };
            if let Some(group) = group {
                matching.extend(group.iter().copied());
            }
            if mode == RhymeMode::Slant {
                for signature in deletions(&p.rhyme) {
                    for group in [self.near.get(&signature), self.rhymes.get(&signature)]
                        .into_iter()
                        .flatten()
                    {
                        matching.extend(group.iter().copied());
                    }
                }
            }
        }
        matching.remove(query.as_str());
        let ranks = frequency_ranks();
        let mut ranked: Vec<_> = matching
            .into_iter()
            .filter_map(|word| {
                let best = self.words[word]
                    .iter()
                    .filter(|p| {
                        syllables == 0
                            || if syllables == 3 {
                                p.syllables >= 3
                            } else {
                                p.syllables == syllables as usize
                            }
                    })
                    .filter_map(|p| {
                        pronunciations
                            .iter()
                            .filter(|q| mode_matches(mode, q, p))
                            .map(|q| {
                                (
                                    p.spelled_out,
                                    if mode == RhymeMode::Slant && p.vowels != q.vowels {
                                        1u8
                                    } else {
                                        0
                                    },
                                    p.syllables,
                                )
                            })
                            .min()
                    })
                    .min()?;
                let rank = ranks.get(word).copied().unwrap_or(usize::MAX);
                let band = if rank < 10_000 {
                    0
                } else if rank < 30_000 {
                    1
                } else if rank < usize::MAX {
                    2
                } else {
                    3
                };
                Some((
                    Rhyme {
                        word,
                        syllables: best.2,
                    },
                    (best.0, band, best.1, rank, best.2, word),
                ))
            })
            .collect();
        ranked.sort_unstable_by_key(|(_, key)| *key);
        let words = ranked.into_iter().map(|(r, _)| r).collect();
        RhymeResults { words, known: true }
    }
    /// End-rhyme types compare actual pronunciation variants across manuscript lines.
    /// A repeated spelling alone is marked separately from a rhyme with a different word.
    #[cfg(test)]
    pub fn gutter(&self, body: &str, analysis: &Document) -> Vec<Option<GutterAnnotation>> {
        self.gutter_with_readings(body, analysis, &[])
    }
    pub fn gutter_with_readings(
        &self,
        body: &str,
        analysis: &Document,
        readings: &[crate::poetics::Reading],
    ) -> Vec<Option<GutterAnnotation>> {
        let raw = crate::manuscript::lines(body);
        let endings: Vec<_> = raw
            .iter()
            .map(|line| {
                if !line.kind.has_gutter() {
                    return None;
                }
                lyrics_only(line.text)
                    .unicode_words()
                    .filter(|w| w.chars().any(char::is_alphabetic))
                    .last()
                    .map(normalize)
            })
            .collect();
        let variants: Vec<Vec<&Pronunciation>> = endings
            .iter()
            .enumerate()
            .map(|(i, word)| {
                let Some(word) = word else {
                    return vec![];
                };
                let offset = raw[i]
                    .text
                    .unicode_word_indices()
                    .filter(|(_, w)| normalize(w) == *word)
                    .last()
                    .map(|(o, _)| o + raw[i].range.start);
                let chosen = readings
                    .iter()
                    .find(|r| Some(r.offset) == offset)
                    .and_then(|r| r.phonemes.as_deref());
                self.words
                    .get(word.as_str())
                    .map(|all| {
                        all.iter()
                            .filter(|p| chosen.is_none_or(|v| p.phonemes == v))
                            .collect()
                    })
                    .unwrap_or_default()
            })
            .collect();
        // Choose an actual pronunciation for each ending. Prefer the variant
        // supported by the most other lyric endings, breaking ties by dictionary order.
        let tails: Vec<_> = endings
            .iter()
            .enumerate()
            .map(|(i, ending)| {
                let _ = ending.as_deref()?;
                variants[i]
                    .iter()
                    .enumerate()
                    .max_by_key(|(variant, p)| {
                        let matches = endings
                            .iter()
                            .enumerate()
                            .filter(|(j, word)| {
                                *j != i
                                    && word.is_some()
                                    && variants[*j].iter().any(|v| v.rhyme == p.rhyme)
                            })
                            .count();
                        (matches, std::cmp::Reverse(*variant))
                    })
                    .map(|(_, p)| p.rhyme.as_str())
            })
            .collect();
        let mut groups: Vec<&str> = vec![];
        let schemes: Vec<_> = tails
            .iter()
            .map(|tail| {
                let Some(tail) = tail else {
                    return "—".to_string();
                };
                let group = groups.iter().position(|p| p == tail).unwrap_or_else(|| {
                    groups.push(tail);
                    groups.len() - 1
                });
                scheme_letter(group)
            })
            .collect();
        raw.iter()
            .enumerate()
            .map(|(i, line)| {
                if !line.kind.has_gutter() {
                    return None;
                }
                let count = analysis
                    .lines
                    .iter()
                    .find(|line| line.number == i + 1)
                    .map(Line::count)
                    .unwrap_or_else(|| "0".into());
                let kind = match endings[i].as_deref() {
                    None => "—",
                    Some(word) => match variants[i].as_slice() {
                        [] => "unknown",
                        pronunciations => {
                            let mut perfect = false;
                            let mut vowel = false;
                            let mut repeat = false;
                            for (j, other) in endings.iter().enumerate() {
                                if i == j {
                                    continue;
                                }
                                let Some(other) = other.as_deref() else {
                                    continue;
                                };
                                if word == other {
                                    repeat = true;
                                    continue;
                                }
                                if !variants[j].is_empty() {
                                    for a in pronunciations {
                                        for b in &variants[j] {
                                            perfect |= a.rhyme == b.rhyme;
                                            vowel |= a.vowels == b.vowels;
                                        }
                                    }
                                }
                            }
                            if perfect {
                                "perfect"
                            } else if vowel {
                                "vowel"
                            } else if repeat {
                                "repeat"
                            } else {
                                "none"
                            }
                        }
                    },
                };
                Some(GutterAnnotation {
                    syllables: count,
                    rhyme: kind,
                    scheme: schemes[i].clone(),
                })
            })
            .collect()
    }

    pub fn analyze(&self, body: &str) -> Document {
        let mut doc = Document::default();
        for typed in crate::manuscript::lines(body) {
            if typed.kind != crate::manuscript::LineType::Lyric {
                continue;
            }
            let number = typed.row;
            let text = lyrics_only(typed.text);
            let words: Vec<_> = text
                .unicode_words()
                .filter(|w| w.chars().any(char::is_alphabetic))
                .collect();
            if words.is_empty() {
                continue;
            }
            let mut line = Line {
                number: number + 1,
                ..Default::default()
            };
            doc.words += words.len();
            for word in words {
                if let Some(pronunciations) = self.words.get(normalize(word).as_str()) {
                    line.min += pronunciations.iter().map(|p| p.syllables).min().unwrap();
                    line.max += pronunciations.iter().map(|p| p.syllables).max().unwrap();
                    if !line.stress.is_empty() {
                        line.stress.push(' ');
                    }
                    line.stress
                        .extend(pronunciations[0].stress.chars().map(|c| match c {
                            '1' => '●',
                            '2' => '◐',
                            _ => '·',
                        }));
                } else {
                    let count = estimate(word);
                    line.min += count;
                    line.max += count;
                    line.estimated += 1;
                    if !line.stress.is_empty() {
                        line.stress.push(' ');
                    }
                    line.stress.push('?');
                }
            }
            doc.lines.push(line);
        }
        doc
    }
}
pub(crate) fn normalize(word: &str) -> String {
    word.trim()
        .trim_matches(|c: char| !c.is_alphabetic() && c != '\'' && c != '’')
        .replace('’', "'")
        .to_lowercase()
}
fn lyrics_only(line: &str) -> String {
    crate::music::lyrics_only(line)
}
pub(crate) fn estimate(word: &str) -> usize {
    let word: String = word
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphabetic())
        .collect();
    if word.is_empty() {
        return 0;
    }
    let mut previous = false;
    let mut n: usize = 0;
    for c in word.chars() {
        let vowel = "aeiouy".contains(c);
        if vowel && !previous {
            n += 1;
        }
        previous = vowel;
    }
    if word.ends_with('e') && !word.ends_with("le") && n > 1 {
        n -= 1;
    }
    n.max(1)
}
#[cfg(test)]
mod tests {
    use super::{Dictionary, RhymeMode, dictionary, near, spelled_out};
    impl Dictionary {
        fn gutter_labels(&self, body: &str, analysis: &super::Document) -> Vec<Option<String>> {
            self.gutter(body, analysis)
                .into_iter()
                .map(|row| row.map(|r| format!("{}  ·  {}", r.syllables, r.rhyme)))
                .collect()
        }
    }
    #[test]
    fn full_dictionary_assigns_abab_and_ignores_section_labels() {
        let d = dictionary();
        let body = "[Chorus]\nI see the light\nI hear the rain\nWe hold the night\nWe meet again";
        let rows = d.gutter(body, &d.analyze(body));
        assert!(rows[0].is_none());
        assert_eq!(
            rows.into_iter()
                .flatten()
                .map(|r| r.scheme)
                .collect::<Vec<_>>(),
            ["A", "B", "A", "B"]
        );
    }
    #[test]
    fn scheme_tracks_end_rhymes_in_first_occurrence_order() {
        let d = Dictionary::parse(
            "light L AY1 T\nnight N AY1 T\nmoon M UW1 N\njune JH UW1 N\nmind M AY1 N D\n",
        );
        let body = "[Verse]\nlight\nmoon\nnight\njune\n\n[Chorus]\nmind\nlight\nxyzzyplugh\n...\n";
        let rows = d.gutter(body, &d.analyze(body));
        let letters: Vec<_> = rows
            .iter()
            .filter_map(|r| r.as_ref().map(|r| r.scheme.as_str()))
            .collect();
        assert_eq!(letters, ["A", "B", "A", "B", "C", "A", "—", "—"]);
        assert_eq!(rows[7].as_ref().unwrap().rhyme, "vowel");
        assert!(rows[0].is_none() && rows[5].is_none() && rows[6].is_none());
    }
    #[test]
    fn scheme_recalculates_and_supports_repeated_words_and_alternate_pronunciations() {
        let d = Dictionary::parse("read R IY1 D\nread(2) R EH1 D\nred R EH1 D\nmoon M UW1 N\n");
        let letters = |body| {
            d.gutter(body, &d.analyze(body))
                .into_iter()
                .flatten()
                .map(|r| r.scheme)
                .collect::<Vec<_>>()
        };
        assert_eq!(letters("read\nred\nmoon\nmoon"), ["A", "A", "B", "B"]);
        assert_eq!(letters("read\nmoon\nred\nmoon"), ["A", "B", "A", "B"]);
        assert_eq!(letters("{key: C}\n[red]\nread\nmoon"), ["A", "B"]);
        assert_eq!(super::scheme_letter(25), "Z");
        assert_eq!(super::scheme_letter(26), "AA");
        assert_eq!(super::scheme_letter(51), "AZ");
        assert_eq!(super::scheme_letter(52), "BA");
    }

    #[test]
    fn structure_rows_have_no_annotation_or_pronunciation_and_do_not_shift_lyric_rows() {
        let d = dictionary();
        let body = "[verse]\n[light]\n[Am]\n\n[anything at all]\n{key: Am}\n[Am]night\nmind";
        let analysis = d.analyze(body);
        assert_eq!(analysis.words, 2);
        assert_eq!(
            analysis.lines.iter().map(|l| l.number).collect::<Vec<_>>(),
            vec![7, 8]
        );
        let gutter = d.gutter_labels(body, &analysis);
        assert!(gutter[..6].iter().all(Option::is_none));
        assert_eq!(gutter[6].as_deref(), Some("1  ·  vowel"));
        assert_eq!(gutter[7].as_deref(), Some("1  ·  vowel"));
        let only_heading_rhyme = "[light]\nnight";
        assert_eq!(
            d.gutter_labels(only_heading_rhyme, &d.analyze(only_heading_rhyme))[1].as_deref(),
            Some("1  ·  none")
        );
    }
    #[test]
    fn empty_word_desk_follows_unicode_cursor_and_explicit_search_takes_priority() {
        let body = "🎵 Café, moonlight  river's edge";
        let moon = body.find("moonlight").unwrap();
        assert_eq!(super::desk_query(body, moon + 3, ""), "moonlight");
        assert_eq!(super::desk_query(body, moon, " "), "moonlight");
        assert_eq!(super::desk_query(body, moon + 9, ""), "moonlight");
        assert_eq!(
            super::desk_query(body, body.find("Café").unwrap() + 3, ""),
            "Café"
        );
        assert_eq!(
            super::desk_query(body, body.find("river").unwrap() + 6, ""),
            "river's"
        );
        assert_eq!(super::desk_query(body, moon + 10, ""), "");
        assert_eq!(super::desk_query(body, 0, ""), "");
        assert_eq!(super::desk_query(body, body.len() + 1, ""), "");
        assert_eq!(super::desk_query(body, moon, "  light  "), "light");
    }
    #[test]
    fn gutter_real_dictionary_updates_distinct_vowel_endings() {
        let d = dictionary();
        let body = "I see the light\nI hold the night\nYou stay by the moon";
        assert_eq!(
            d.gutter_labels(body, &d.analyze(body))[2].as_deref(),
            Some("5  ·  none")
        );
    }
    #[test]
    fn gutter_tracks_logical_lines_and_distinguishes_end_rhyme_types() {
        let d = Dictionary::parse(
            "light L AY1 T\nnight N AY1 T\nmind M AY1 N D\nstone S T OW1 N\nblue B L UW1\n",
        );
        let body = "[Verse 1]\n[Am]light!\nnight\nmind\n\nstone\nstone\nblue\nxyzzyplugh\n";
        let rows = d.gutter_labels(body, &d.analyze(body));
        assert_eq!(rows.len(), 10);
        assert_eq!(rows[0], None);
        assert_eq!(rows[1].as_deref(), Some("1  ·  perfect"));
        assert_eq!(rows[2].as_deref(), Some("1  ·  perfect"));
        assert_eq!(rows[3].as_deref(), Some("1  ·  vowel"));
        assert_eq!(rows[4], None);
        assert_eq!(rows[5].as_deref(), Some("1  ·  repeat"));
        assert_eq!(rows[7].as_deref(), Some("1  ·  none"));
        assert!(rows[8].as_ref().unwrap().starts_with('~'));
        assert!(rows[8].as_ref().unwrap().ends_with("unknown"));
        assert_eq!(rows[9], None);
    }
    #[test]
    fn gutter_recalculates_when_endings_change_and_accepts_alternate_pronunciations() {
        let d = Dictionary::parse("read R IY1 D\nread(2) R EH1 D\nred R EH1 D\nmoon M UW1 N\n");
        let original = "read\nred";
        assert!(
            d.gutter_labels(original, &d.analyze(original))
                .iter()
                .all(|s| s.as_ref().is_some_and(|s| s.ends_with("perfect")))
        );
        let edited = "read\nmoon";
        assert!(
            d.gutter_labels(edited, &d.analyze(edited))
                .iter()
                .all(|s| s.as_ref().is_some_and(|s| s.ends_with("none")))
        );
    }
    #[test]
    fn full_dictionary_finds_rhymes_beyond_old_demo_and_excludes_query() {
        let d = dictionary();
        assert!(d.word_count() > 120_000);
        let r = d.rhymes("Ocean", RhymeMode::Perfect, 0);
        assert!(r.known);
        assert!(r.words.iter().any(|r| r.word == "motion"));
        assert!(!r.words.iter().any(|r| r.word == "ocean"));
        assert!(!d.rhymes("xyzzyplugh", RhymeMode::Perfect, 0).known);
    }
    #[test]
    fn filters_syllables_and_preserves_alternate_pronunciations() {
        let d = dictionary();
        let r = d.rhymes("light", RhymeMode::Perfect, 1);
        assert!(r.words.iter().any(|r| r.word == "night"));
        assert!(r.words.iter().all(|r| r.syllables == 1));
        let doc = d.analyze("fire");
        assert_eq!((doc.lines[0].min, doc.lines[0].max), (1, 2));
    }
    #[test]
    fn measures_real_english_words_and_marks_unknown_words_as_estimates() {
        let d = dictionary();
        let doc = d.analyze("[Verse 1]\n[Am] Every beautiful hour\n\nxyzzyplugh");
        assert_eq!(doc.words, 4);
        assert_eq!(doc.lines[0].number, 2);
        assert_eq!(doc.lines[1].number, 4);
        assert!(doc.lines[0].min >= 6);
        assert_eq!(doc.lines[0].estimated, 0);
        assert_eq!(doc.lines[1].estimated, 1);
        assert!(doc.lines[1].count().starts_with('~'));
    }
    #[test]
    fn first_page_prefers_usable_words_to_spelled_acronyms() {
        let d = dictionary();
        for (query, mode, filter) in [
            ("sow", RhymeMode::Slant, 3),
            ("light", RhymeMode::Perfect, 0),
            ("sow", RhymeMode::Assonance, 2),
        ] {
            let results = d.rhymes(query, mode, filter);
            assert!(!results.words.is_empty());
            assert!(
                results.words.iter().take(12).all(|r| !d.words[r.word]
                    .iter()
                    .filter(|p| filter == 0
                        || if filter == 3 {
                            p.syllables >= 3
                        } else {
                            p.syllables == filter as usize
                        })
                    .any(|p| p.spelled_out && d.words[r.word].iter().all(|p| p.spelled_out))),
                "{query}: {:?}",
                results
                    .words
                    .iter()
                    .take(12)
                    .map(|r| r.word)
                    .collect::<Vec<_>>()
            );
        }
        let results = d.rhymes("light", RhymeMode::Perfect, 0);
        let night = results
            .words
            .iter()
            .position(|r| r.word == "night")
            .unwrap();
        assert!(night < 12);
        assert!(!near("OW", "IY"));
        assert!(!near("AW", "IY"));
        assert!(near("OW", "OW N"));
        assert!(spelled_out("abc", "EY1 B IY1 S IY1"));
        assert!(!spelled_out("below", "B IH0 L OW1"));
    }
    #[test]
    fn rhyme_families_use_distinct_phonetic_rules() {
        let d = Dictionary::parse(
            "cat K AE1 T\nbat B AE1 T\ncut K AH1 T\ncab K AE1 B\ncad K AE1 D\ndog D AO1 G\ncattle K AE1 T AH0 L\nbattle B AE1 T AH0 L\ntime T AY1 M\ntame T EY1 M\nchime CH AY1 M\n",
        );
        let has = |q, mode, word| d.rhymes(q, mode, 0).words.iter().any(|r| r.word == word);
        assert!(has("cat", RhymeMode::Perfect, "bat"));
        assert!(!has("cat", RhymeMode::Perfect, "cut"));
        assert!(has("cat", RhymeMode::Slant, "cut"));
        assert!(has("cat", RhymeMode::Slant, "cad"));
        assert!(!has("cat", RhymeMode::Slant, "cab"));
        assert!(!has("cat", RhymeMode::Slant, "bat"));
        assert!(!has("cat", RhymeMode::Slant, "dog"));
        assert!(has("cat", RhymeMode::Assonance, "cab"));
        assert!(!has("cat", RhymeMode::Assonance, "cut"));
        assert!(has("cat", RhymeMode::Consonance, "cut"));
        assert!(!has("cat", RhymeMode::Consonance, "cab"));
        assert!(has("cattle", RhymeMode::Multisyllabic, "battle"));
        assert!(!has("cat", RhymeMode::Multisyllabic, "bat"));
        assert!(has("time", RhymeMode::Pararhyme, "tame"));
        assert!(!has("time", RhymeMode::Pararhyme, "chime"));
        for mode in RhymeMode::ALL {
            assert!(
                !d.rhymes("cat", mode, 0)
                    .words
                    .iter()
                    .any(|r| r.word == "cat")
            );
            assert!(
                d.rhymes("cattle", mode, 2)
                    .words
                    .iter()
                    .all(|r| r.syllables == 2)
            );
        }
    }
    #[test]
    fn assonance_uses_vowels_but_perfect_rhymes_include_consonants() {
        let d = Dictionary::parse("light L AY1 T\nmind M AY1 N D\nnight N AY1 T\n");
        assert_eq!(d.rhymes("light", RhymeMode::Perfect, 0).words.len(), 1);
        assert_eq!(d.rhymes("light", RhymeMode::Assonance, 0).words.len(), 2);
    }
}
