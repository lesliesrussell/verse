//! Personal, passage-local readings. All offsets are UTF-8 bytes in canonical text.
use crate::{
    manuscript::{self, LineType},
    words::{self, Dictionary},
};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, ops::Range};
use unicode_segmentation::UnicodeSegmentation;
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reading {
    pub offset: usize,
    pub word: String,
    /// One 0/1/2/? per syllable: unstressed, primary, secondary, undecided.
    pub pattern: String,
    #[serde(default)]
    pub phonemes: Option<String>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Meter {
    #[default]
    Open,
    Iambic,
    Trochaic,
    Anapestic,
    Dactylic,
}
impl Meter {
    pub const ALL: [Self; 5] = [
        Self::Open,
        Self::Iambic,
        Self::Trochaic,
        Self::Anapestic,
        Self::Dactylic,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Open => "Open",
            Self::Iambic => "Iambic",
            Self::Trochaic => "Trochaic",
            Self::Anapestic => "Anapestic",
            Self::Dactylic => "Dactylic",
        }
    }
    pub fn foot(self) -> &'static str {
        match self {
            Self::Open => "",
            Self::Iambic => "01",
            Self::Trochaic => "10",
            Self::Anapestic => "001",
            Self::Dactylic => "100",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Form {
    #[default]
    Free,
    Haiku,
    Sonnet,
    // verse-yxr
    Petrarchan,
    Spenserian,
    Villanelle,
    Sestina,
    Custom,
}
impl Form {
    pub const ALL: [Self; 8] = [
        Self::Free,
        Self::Haiku,
        Self::Sonnet,
        // verse-yxr
        Self::Petrarchan,
        Self::Spenserian,
        Self::Villanelle,
        Self::Sestina,
        Self::Custom,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Free => "Free",
            Self::Haiku => "5/7/5",
            Self::Sonnet => "Sonnet",
            // verse-yxr
            Self::Petrarchan => "Petrarchan",
            Self::Spenserian => "Spenserian",
            Self::Villanelle => "Villanelle",
            Self::Sestina => "Sestina",
            Self::Custom => "Custom",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Poetics {
    pub readings: Vec<Reading>,
    pub meter: Meter,
    pub feet: u8,
    pub form: Form,
    pub custom_counts: String,
    pub custom_rhyme: String,
}
impl Default for Poetics {
    fn default() -> Self {
        Self {
            readings: vec![],
            meter: Meter::Open,
            feet: 5,
            form: Form::Free,
            custom_counts: "8 6 / 8 6".into(),
            custom_rhyme: "ABAB".into(),
        }
    }
}
pub fn pattern_valid(s: &str) -> bool {
    !s.is_empty() && s.len() <= 24 && s.bytes().all(|c| b"012?".contains(&c))
}
pub fn symbols(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '0' => '·',
            '1' => '●',
            '2' => '◐',
            _ => '?',
        })
        .collect()
}
pub fn word_ranges(body: &str) -> Vec<(Range<usize>, &str)> {
    manuscript::lines(body)
        .into_iter()
        .filter(|l| l.kind == LineType::Lyric)
        .flat_map(|l| {
            l.text
                .unicode_word_indices()
                .filter(|(_, w)| w.chars().any(char::is_alphabetic))
                .map(move |(i, w)| (l.range.start + i..l.range.start + i + w.len(), w))
        })
        .collect()
}
impl Poetics {
    pub fn valid(&self, body: &str) -> bool {
        let words = word_ranges(body);
        let mut seen = HashSet::new();
        (1..=8).contains(&self.feet)
            && crate::poetry_forms::custom(&self.custom_counts, &self.custom_rhyme).is_ok()
            && self.readings.iter().all(|r| {
                pattern_valid(&r.pattern)
                    && seen.insert(r.offset)
                    && words
                        .iter()
                        .any(|(range, w)| range.start == r.offset && *w == r.word)
                    && r.phonemes.as_ref().is_none_or(|p| {
                        !p.is_empty()
                            && p.len() <= 256
                            && p.bytes()
                                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b' ')
                            && p.bytes().filter(u8::is_ascii_digit).count() == r.pattern.len()
                            && crate::words::dictionary()
                                .readings(&r.word)
                                .iter()
                                .any(|v| v.phonemes == *p)
                    })
            })
    }
}
/// Only unchanged words survive edits. Exact unique moved lines may retain readings;
/// repeated identical lines are never guessed.
pub fn rebase(readings: &[Reading], old: &str, new: &str) -> Vec<Reading> {
    if old == new {
        return readings.to_vec();
    }
    let mut prefix = old
        .bytes()
        .zip(new.bytes())
        .take_while(|(a, b)| a == b)
        .count();
    while !old.is_char_boundary(prefix) || !new.is_char_boundary(prefix) {
        prefix -= 1;
    }
    let mut suffix = old[prefix..]
        .bytes()
        .rev()
        .zip(new[prefix..].bytes().rev())
        .take_while(|(a, b)| a == b)
        .count();
    while !old.is_char_boundary(old.len() - suffix) || !new.is_char_boundary(new.len() - suffix) {
        suffix -= 1;
    }
    let old_end = old.len() - suffix;
    let new_end = new.len() - suffix;
    let words = word_ranges(new);
    let old_lines = manuscript::lines(old);
    let new_lines = manuscript::lines(new);
    let mut used = HashSet::new();
    readings
        .iter()
        .filter_map(|r| {
            let end = r.offset + r.word.len();
            let offset = if end <= prefix {
                Some(r.offset)
            } else if r.offset >= old_end {
                Some(new_end + r.offset - old_end)
            } else {
                let line = old_lines
                    .iter()
                    .find(|l| l.range.start <= r.offset && end <= l.range.end)?;
                if old_lines.iter().filter(|l| l.text == line.text).count() != 1 {
                    return None;
                }
                let mut matching = new_lines
                    .iter()
                    .filter(|l| l.kind == LineType::Lyric && l.text == line.text);
                let at = matching.next()?;
                if matching.next().is_some() {
                    return None;
                }
                Some(at.range.start + r.offset - line.range.start)
            }?;
            if !used.insert(offset)
                || !words
                    .iter()
                    .any(|(range, w)| range.start == offset && *w == r.word)
            {
                return None;
            }
            let mut next = r.clone();
            next.offset = offset;
            Some(next)
        })
        .collect()
}
#[derive(Clone, Debug)]
pub struct Token {
    pub range: Range<usize>,
    pub word: String,
    pub options: Vec<words::ReadingOption>,
    pub pattern: String,
    pub min: usize,
    pub max: usize,
    pub estimated: bool,
    pub personal: bool,
    pub phonemes: Option<String>,
}
pub fn tokens(
    dict: &Dictionary,
    body: &str,
    scope: Range<usize>,
    readings: &[Reading],
) -> Vec<Token> {
    word_ranges(body)
        .into_iter()
        .filter(|(r, _)| scope.start <= r.start && r.end <= scope.end)
        .map(|(range, word)| {
            let options = dict.readings(word);
            let saved = readings
                .iter()
                .find(|r| r.offset == range.start && r.word == word);
            let pattern = saved.map(|r| r.pattern.clone()).unwrap_or_else(|| {
                options
                    .first()
                    .map(|p| p.pattern.clone())
                    .unwrap_or_else(|| "?".repeat(words::estimate(word)))
            });
            let min = if saved.is_some() {
                pattern.len()
            } else {
                options
                    .iter()
                    .map(|p| p.pattern.len())
                    .min()
                    .unwrap_or(pattern.len())
            };
            let max = if saved.is_some() {
                pattern.len()
            } else {
                options
                    .iter()
                    .map(|p| p.pattern.len())
                    .max()
                    .unwrap_or(pattern.len())
            };
            let phonemes = saved
                .and_then(|r| r.phonemes.clone())
                .or_else(|| options.first().map(|p| p.phonemes.clone()));
            Token {
                range,
                word: word.into(),
                options,
                pattern,
                min,
                max,
                estimated: saved.is_none() && dict.readings(word).is_empty(),
                personal: saved.is_some(),
                phonemes,
            }
        })
        .collect()
}
#[derive(Debug)]
pub struct MeterView {
    pub actual: String,
    pub expected: String,
    pub departures: Vec<usize>,
    pub uncertain: Vec<usize>,
}
pub fn meter_view(tokens: &[Token], meter: Meter, feet: u8) -> MeterView {
    let expected = meter.foot().repeat(feet as usize);
    let mut actual = String::new();
    let mut uncertain = vec![];
    for t in tokens {
        for c in t.pattern.chars() {
            let at = actual.len();
            if c == '?'
                || c == '2'
                || (!t.personal && (t.options.len() > 1 || t.pattern.len() == 1))
            {
                uncertain.push(at);
            }
            actual.push(c);
        }
    }
    let departures = actual
        .bytes()
        .zip(expected.bytes())
        .enumerate()
        .filter_map(|(i, (a, b))| (!uncertain.contains(&i) && a != b).then_some(i))
        .collect();
    MeterView {
        actual,
        expected,
        departures,
        uncertain,
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Rhyme,
    Alliteration,
    Assonance,
    Repeat,
}
impl Sound {
    pub fn label(self) -> &'static str {
        match self {
            Self::Rhyme => "Rhyme",
            Self::Alliteration => "Alliteration",
            Self::Assonance => "Vowel echo",
            Self::Repeat => "Repeated word",
        }
    }
}
#[derive(Debug)]
pub struct SoundGroup {
    pub kind: Sound,
    pub indices: Vec<usize>,
}
/// Phonetic observations use a chosen dictionary pronunciation, never spelling guesses.
pub fn sounds(tokens: &[Token]) -> Vec<SoundGroup> {
    use std::collections::BTreeMap;
    let mut result = vec![];
    for kind in [
        Sound::Rhyme,
        Sound::Alliteration,
        Sound::Assonance,
        Sound::Repeat,
    ] {
        let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (i, t) in tokens.iter().enumerate() {
            let key = if kind == Sound::Repeat {
                words::normalize(&t.word)
            } else {
                let Some(p) = &t.phonemes else { continue };
                let phones: Vec<_> = p.split_whitespace().collect();
                let vowel = |p: &&str| p.ends_with(|c: char| c.is_ascii_digit());
                let tail = phones
                    .iter()
                    .rposition(|p| p.ends_with('1') || p.ends_with('2'))
                    .or_else(|| phones.iter().rposition(vowel))
                    .unwrap_or(0);
                match kind {
                    Sound::Rhyme => phones[tail..]
                        .iter()
                        .map(|p| p.trim_end_matches(|c: char| c.is_ascii_digit()))
                        .collect::<Vec<_>>()
                        .join(" "),
                    Sound::Alliteration => {
                        let Some(first) = phones.first().filter(|p| !vowel(p)) else {
                            continue;
                        };
                        first.to_string()
                    }
                    Sound::Assonance => phones
                        .iter()
                        .find(|p| p.ends_with('1'))
                        .or_else(|| phones.iter().find(|p| p.ends_with('2')))
                        .or_else(|| phones.iter().find(|p| vowel(p)))
                        .map(|p| p.trim_end_matches(|c: char| c.is_ascii_digit()).to_string())
                        .unwrap_or_default(),
                    Sound::Repeat => unreachable!(),
                }
            };
            if !key.is_empty() {
                groups.entry(key).or_default().push(i);
            }
        }
        for indices in groups.into_values() {
            let distinct: HashSet<_> = indices
                .iter()
                .map(|i| words::normalize(&tokens[*i].word))
                .collect();
            if indices.len() > 1 && (kind == Sound::Repeat || distinct.len() > 1) {
                result.push(SoundGroup { kind, indices });
            }
        }
    }
    result
}
#[cfg(test)]
mod tests {
    use super::{Meter, Poetics, Reading, Sound, meter_view, rebase, sounds, tokens};
    use crate::words::dictionary;
    fn reading(offset: usize, word: &str, pattern: &str) -> Reading {
        Reading {
            offset,
            word: word.into(),
            pattern: pattern.into(),
            phonemes: None,
        }
    }
    #[test]
    fn personal_readings_are_local_unicode_safe_and_follow_unchanged_words() {
        let body = "Café fire\nfire";
        let mut p = Poetics::default();
        p.readings.push(reading(6, "fire", "1"));
        assert!(p.valid(body));
        let words = tokens(dictionary(), body, 0..body.len(), &p.readings);
        assert_eq!((words[1].min, words[1].max), (1, 1));
        assert!(words[1].personal);
        assert!(!words[2].personal);
        assert_eq!(
            rebase(&p.readings, body, &format!("New\n{body}"))[0].offset,
            10
        );
        assert!(rebase(&p.readings, body, "Café fires\nfire").is_empty());
        assert_eq!(rebase(&p.readings, body, "fire\nCafé fire")[0].offset, 11);
        p.readings[0].offset = 4;
        assert!(!p.valid(body));
    }
    #[test]
    fn unknown_stresses_and_ambiguous_readings_are_not_meter_errors() {
        let text = "fire zyzzyvva";
        let t = tokens(dictionary(), text, 0..text.len(), &[]);
        let view = meter_view(&t, Meter::Iambic, 5);
        assert_eq!(view.expected, "0101010101");
        assert!(!view.uncertain.is_empty());
        let t = tokens(dictionary(), "fire", 0..4, &[reading(0, "fire", "11")]);
        let view = meter_view(&t, Meter::Iambic, 1);
        assert_eq!(view.departures, vec![0]);
    }
    #[test]
    fn phonetic_groups_exclude_spelling_guesses_and_distinguish_repeats() {
        let text = "silver shivers light night light";
        let t = tokens(dictionary(), text, 0..text.len(), &[]);
        let groups = sounds(&t);
        assert!(
            groups.iter().any(|g| g.kind == Sound::Rhyme
                && g.indices.contains(&2)
                && g.indices.contains(&3))
        );
        assert!(
            groups
                .iter()
                .any(|g| g.kind == Sound::Repeat && g.indices == vec![2, 4])
        );
        let unknown = tokens(dictionary(), "zzxq zzxp", 0..9, &[]);
        assert!(sounds(&unknown).is_empty());
    }
    #[test]
    fn selected_pronunciation_changes_rhyme_without_changing_the_text() {
        let dict = dictionary();
        let body = "read\nred";
        let option = dict
            .readings("read")
            .into_iter()
            .find(|v| v.phonemes.contains("IY"))
            .unwrap();
        let r = Reading {
            offset: 0,
            word: "read".into(),
            pattern: option.pattern,
            phonemes: Some(option.phonemes),
        };
        let doc = dict.analyze_with_readings(body, std::slice::from_ref(&r));
        let gutter = dict.gutter_with_readings(body, &doc, &[r]);
        assert_ne!(
            gutter[0].as_ref().unwrap().scheme,
            gutter[1].as_ref().unwrap().scheme
        );
    }
    #[test]
    fn counts_and_gutter_honor_one_occurrence_without_touching_structure_rows() {
        let body = "[Poem]\n🎵 fire\nfire";
        let offset = body.find("fire").unwrap();
        let readings = [reading(offset, "fire", "1")];
        let doc = dictionary().analyze_with_readings(body, &readings);
        assert_eq!(doc.words, 2);
        assert_eq!((doc.lines[0].min, doc.lines[0].max), (1, 1));
        assert_eq!((doc.lines[1].min, doc.lines[1].max), (1, 2));
        let gutter = dictionary().gutter_with_readings(body, &doc, &readings);
        assert!(gutter[0].is_none());
        assert_eq!(gutter[1].as_ref().unwrap().syllables, "1");
        assert_eq!(gutter[2].as_ref().unwrap().syllables, "1–2");
    }
    #[test]
    fn personal_readings_and_guides_round_trip_and_restore_with_versions() {
        let mut d = crate::library::Draft::new("Poem", "POEM", "fire\nfire");
        d.poetics.readings.push(reading(0, "fire", "1"));
        d.poetics.meter = Meter::Iambic;
        d.poetics.form = super::Form::Sonnet;
        d.checkpoint("Personal voice");
        let version = d.history.last().unwrap().id.clone();
        d.update("Poem".into(), "flame\nfire".into());
        assert!(d.poetics.readings.is_empty());
        d.restore(&version).unwrap();
        assert_eq!(d.poetics.readings[0].pattern, "1");
        assert_eq!(d.poetics.meter, Meter::Iambic);
        let lib = crate::library::Library::new(vec![d]);
        let bytes = serde_json::to_vec(&lib).unwrap();
        assert_eq!(crate::library::Library::parse(&bytes).unwrap(), lib);
    }
    #[test]
    fn corrupt_or_duplicate_readings_are_rejected_and_old_libraries_get_defaults() {
        let mut d = crate::library::Draft::new("Poem", "POEM", "fire");
        d.poetics.readings.push(reading(0, "fire", "1"));
        let mut lib = crate::library::Library::new(vec![d]);
        let duplicate = lib.drafts[0].poetics.readings[0].clone();
        lib.drafts[0].poetics.readings.push(duplicate);
        assert!(crate::library::Library::parse(&serde_json::to_vec(&lib).unwrap()).is_err());
        lib.drafts[0].poetics.readings.pop();
        lib.drafts[0].poetics.readings[0].phonemes = Some("FAKE1".into());
        assert!(crate::library::Library::parse(&serde_json::to_vec(&lib).unwrap()).is_err());
        let old=br#"{"schema_version":4,"drafts":[{"id":"old","title":"Poem","kind":"POEM","body":"fire"}]}"#;
        let parsed = crate::library::Library::parse(old).unwrap();
        assert_eq!(parsed.drafts[0].poetics, Poetics::default());
    }
    #[test]
    fn alliteration_and_vowel_echoes_follow_sounds_across_different_spellings() {
        let text = "silver small moon music";
        let t = tokens(dictionary(), text, 0..text.len(), &[]);
        let groups = sounds(&t);
        assert!(groups.iter().any(|g| g.kind == Sound::Alliteration
            && g.indices.contains(&0)
            && g.indices.contains(&1)));
        assert!(groups.iter().any(|g| g.kind == Sound::Assonance
            && g.indices.contains(&2)
            && g.indices.contains(&3)));
    }
}
