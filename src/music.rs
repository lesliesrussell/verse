//! Manuscript-based sections and conservative chord-label transformations.
use anyhow::{Result, bail};
use std::{collections::HashMap, ops::Range};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Spelling {
    #[default]
    Sharps,
    Flats,
}
#[derive(Clone, Debug)]
struct Pitch {
    value: i8,
    len: usize,
}
impl Pitch {
    fn prefix(text: &str) -> Option<Self> {
        let first = text.chars().next()?;
        let mut value: i8 = match first {
            'C' => 0,
            'D' => 2,
            'E' => 4,
            'F' => 5,
            'G' => 7,
            'A' => 9,
            'B' => 11,
            _ => return None,
        };
        let mut len = 1;
        let rest = &text[1..];
        if let Some(c) = rest.chars().next() {
            let change: i8 = match c {
                '#' | '♯' => 1,
                'b' | '♭' => -1,
                '𝄪' => 2,
                '𝄫' => -2,
                _ => 0,
            };
            if change != 0 {
                value += change;
                len += c.len_utf8();
                if change.abs() == 1 && text[len..].starts_with(c) {
                    value += change;
                    len += c.len_utf8();
                }
            }
        }
        Some(Self {
            value: value.rem_euclid(12),
            len,
        })
    }
    fn exact(text: &str) -> Option<Self> {
        Self::prefix(text).filter(|p| p.len == text.len())
    }
    fn shifted(&self, steps: i8, spelling: Spelling) -> &'static str {
        let notes = match spelling {
            Spelling::Sharps => [
                "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
            ],
            Spelling::Flats => [
                "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B",
            ],
        };
        notes[(self.value + steps.rem_euclid(12)).rem_euclid(12) as usize]
    }
}
#[derive(Clone, Debug)]
pub struct Chord<'a> {
    symbol: &'a str,
    root: Pitch,
    suffix: &'a str,
    bass: Option<Pitch>,
}
impl<'a> Chord<'a> {
    pub fn parse(symbol: &'a str) -> Option<Self> {
        if symbol.is_empty() || symbol.chars().any(char::is_whitespace) {
            return None;
        }
        let (head, bass) = if let Some((head, bass)) = symbol.rsplit_once('/') {
            if let Some(pitch) = Pitch::exact(bass) {
                (head, Some(pitch))
            } else {
                (symbol, None)
            }
        } else {
            (symbol, None)
        };
        let root = Pitch::prefix(head)?;
        let suffix = &head[root.len..];
        if !valid_suffix(suffix) {
            return None;
        }
        Some(Self {
            symbol,
            root,
            suffix,
            bass,
        })
    }
    pub fn transpose(&self, steps: i8, spelling: Spelling) -> String {
        if steps.rem_euclid(12) == 0 {
            return self.symbol.into();
        }
        let mut result = format!("{}{}", self.root.shifted(steps, spelling), self.suffix);
        if let Some(bass) = &self.bass {
            result.push('/');
            result.push_str(bass.shifted(steps, spelling));
        }
        result
    }
}
// Recognized chord vocabulary, rather than an arbitrary alphabetic suffix: [Coda]
// and [Bridge] must never be mistaken for transposable chord names.
fn valid_suffix(suffix: &str) -> bool {
    let normalized = suffix.replace("6/9", "69");
    let mut rest = normalized.as_str();
    let mut depth = 0;
    let mut last_comma = false;
    while !rest.is_empty() {
        if let Some(word) = [
            "omit", "maj", "min", "dim", "aug", "sus", "add", "alt", "no", "mi", "m", "M", "h",
            "ø", "°", "Δ", "^",
        ]
        .into_iter()
        .find(|word| rest.starts_with(word))
        {
            rest = &rest[word.len()..];
            if matches!(word, "sus" | "add" | "omit" | "no")
                && !rest
                    .starts_with(|c: char| c.is_ascii_digit() || matches!(c, '#' | 'b' | '♭' | '♯'))
            {
                return false;
            }
            last_comma = false;
            continue;
        }
        let c = rest.chars().next().unwrap();
        match c {
            '0'..='9' => {
                let len = rest.bytes().take_while(u8::is_ascii_digit).count();
                let number = &rest[..len];
                if !matches!(
                    number,
                    "0" | "2"
                        | "3"
                        | "4"
                        | "5"
                        | "6"
                        | "7"
                        | "9"
                        | "11"
                        | "13"
                        | "69"
                        | "711"
                        | "911"
                ) {
                    return false;
                }
                rest = &rest[len..];
                last_comma = false;
            }
            '#' | 'b' | '♯' | '♭' => {
                rest = &rest[c.len_utf8()..];
                if !rest.starts_with(|c: char| c.is_ascii_digit()) {
                    return false;
                }
                last_comma = false;
            }
            '+' | '-' => {
                rest = &rest[1..];
                last_comma = false;
            }
            '(' => {
                if depth != 0 {
                    return false;
                }
                depth = 1;
                rest = &rest[1..];
                if rest.starts_with(')') {
                    return false;
                }
                last_comma = false;
            }
            ')' => {
                if depth != 1 || last_comma {
                    return false;
                }
                depth = 0;
                rest = &rest[1..];
                last_comma = false;
            }
            ',' => {
                if depth != 1 || last_comma {
                    return false;
                }
                rest = &rest[1..];
                last_comma = true;
            }
            _ => return false,
        }
    }
    depth == 0 && !last_comma
}
#[derive(Debug)]
struct Bracket<'a> {
    range: Range<usize>,
    text: &'a str,
}
fn brackets(body: &str) -> Vec<Bracket<'_>> {
    let mut offset = 0;
    let mut result = vec![];
    while let Some(start) = body[offset..].find('[').map(|i| offset + i + 1) {
        let Some(end) = body[start..].find(']').map(|i| start + i) else {
            break;
        };
        let raw = &body[start..end];
        let text = raw.trim();
        let leading = raw.len() - raw.trim_start().len();
        result.push(Bracket {
            range: start + leading..start + leading + text.len(),
            text,
        });
        offset = end + 1;
    }
    result
}
fn lyric_brackets(body: &str) -> Vec<Bracket<'_>> {
    crate::manuscript::lines(body)
        .into_iter()
        .filter(|line| line.kind == crate::manuscript::LineType::Lyric)
        .flat_map(|line| {
            brackets(line.text).into_iter().map(move |b| Bracket {
                range: line.range.start + b.range.start..line.range.start + b.range.end,
                text: b.text,
            })
        })
        .collect()
}
#[cfg(test)]
pub fn chords(body: &str) -> Vec<(String, usize)> {
    let mut result: Vec<(String, usize)> = vec![];
    let mut positions = HashMap::new();
    for b in lyric_brackets(body) {
        if Chord::parse(b.text).is_some() {
            let index = *positions.entry(b.text).or_insert_with(|| {
                result.push((b.text.into(), 0));
                result.len() - 1
            });
            result[index].1 += 1;
        }
    }
    result
}
struct Directive<'a> {
    name: String,
    value: &'a str,
    value_start: usize,
}
fn directive(line: &str) -> Option<Directive<'_>> {
    let trimmed = line.trim();
    let inner = trimmed.strip_prefix('{')?.strip_suffix('}')?;
    let start = line.len() - line.trim_start().len() + 1;
    let (name, raw, raw_start) = if let Some(colon) = inner.find(':') {
        (&inner[..colon], &inner[colon + 1..], start + colon + 1)
    } else {
        (inner, "", start + inner.len())
    };
    let value = raw.trim();
    let value_start = raw_start + raw.len() - raw.trim_start().len();
    Some(Directive {
        name: name.trim().to_lowercase(),
        value,
        value_start,
    })
}
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub title: String,
    pub line: usize,
    pub range: Range<usize>,
    pub lines: usize,
}
fn heading(line: &str) -> Option<String> {
    let line = line.trim();
    if crate::manuscript::LineType::classify(line) == crate::manuscript::LineType::Structure {
        let title = line[1..line.len() - 1].trim();
        return Some(if title.is_empty() { "Section" } else { title }.into());
    }
    let d = directive(line)?;
    let title = match d.name.as_str() {
        "start_of_verse" | "sov" => "Verse",
        "start_of_chorus" | "soc" => "Chorus",
        "start_of_bridge" | "sob" => "Bridge",
        "comment" | "c" | "comment_italic" | "ci" | "comment_box" | "cb" => "Section",
        _ => return None,
    };
    Some(if d.value.is_empty() {
        title.into()
    } else {
        d.value.into()
    })
}
pub fn sections(body: &str) -> Vec<Section> {
    let mut offset = 0;
    let mut result: Vec<Section> = vec![];
    for (line, text) in body.split_inclusive('\n').enumerate() {
        if let Some(title) = heading(text) {
            if let Some(previous) = result.last_mut() {
                previous.range.end = offset;
            }
            result.push(Section {
                title,
                line,
                range: offset..body.len(),
                lines: 0,
            });
        }
        offset += text.len();
    }
    for s in &mut result {
        s.lines = body[s.range.clone()]
            .lines()
            .filter(|l| !lyrics_only(l).trim().is_empty())
            .count();
    }
    result
}
pub fn stanzas(body: &str) -> Vec<Section> {
    let mut result = vec![];
    let mut start = None;
    let mut offset = 0;
    let mut count = 0;
    for (line, text) in body.split_inclusive('\n').enumerate() {
        if text.trim().is_empty() {
            if let Some((start, line)) = start.take() {
                if count > 0 {
                    result.push(Section {
                        title: format!("Stanza {}", result.len() + 1),
                        line,
                        range: start..offset,
                        lines: count,
                    });
                }
            }
            count = 0;
        } else {
            if start.is_none() {
                start = Some((offset, line));
            }
            if !lyrics_only(text).trim().is_empty() {
                count += 1;
            }
        }
        offset += text.len();
    }
    if let Some((start, line)) = start {
        if count > 0 {
            result.push(Section {
                title: format!("Stanza {}", result.len() + 1),
                line,
                range: start..body.len(),
                lines: count,
            });
        }
    }
    result
}
fn section_title(body: &str, name: &str) -> String {
    if name == "Verse" {
        let next = sections(body)
            .iter()
            .filter_map(|s| {
                s.title
                    .to_lowercase()
                    .strip_prefix("verse")
                    .and_then(|n| n.trim().parse::<usize>().ok())
            })
            .max()
            .unwrap_or(0)
            + 1;
        format!("Verse {next}")
    } else {
        name.into()
    }
}
pub fn insert_section(body: &str, cursor: usize, name: &str) -> Option<(String, usize)> {
    if cursor > body.len() || !body.is_char_boundary(cursor) {
        return None;
    }
    let start = body[..cursor].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let end = body[cursor..]
        .find('\n')
        .map(|i| cursor + i)
        .unwrap_or(body.len());
    let line = &body[start..end];
    let replace = matches!(
        crate::manuscript::LineType::classify(line),
        crate::manuscript::LineType::Blank | crate::manuscript::LineType::Structure
    );
    let header = format!("[{}]\n", section_title(body, name));
    let mut result = body.to_owned();
    let finish = if replace {
        end + usize::from(end < body.len())
    } else {
        start
    };
    result.replace_range(start..finish, &header);
    Some((result, start + header.len()))
}
pub fn append_section(body: &str, name: &str) -> (String, usize) {
    let title = section_title(body, name);
    let mut result = body.to_owned();
    separate(&mut result);
    result.push_str(&format!("[{title}]\n"));
    let cursor = result.len();
    (result, cursor)
}
pub fn append_stanza(body: &str) -> (String, usize) {
    let mut result = body.to_owned();
    separate(&mut result);
    let cursor = result.len();
    (result, cursor)
}
fn separate(text: &mut String) {
    if !text.is_empty() {
        if !text.ends_with('\n') {
            text.push('\n');
        }
        if !text.ends_with("\n\n") {
            text.push('\n');
        }
    }
}
pub fn move_section(body: &str, index: usize, direction: isize) -> Option<(String, usize)> {
    let sections = sections(body);
    let target = index.checked_add_signed(direction)?;
    if index >= sections.len() || target >= sections.len() || target == index {
        return None;
    }
    let mut chunks: Vec<_> = sections.iter().map(|s| &body[s.range.clone()]).collect();
    chunks.swap(index, target);
    let mut result = body[..sections[0].range.start].to_owned();
    let mut cursor = 0;
    for (i, chunk) in chunks.into_iter().enumerate() {
        if i > 0 {
            separate(&mut result);
        }
        if i == target {
            cursor = result.len();
        }
        result.push_str(chunk);
    }
    Some((result, cursor))
}
pub fn duplicate_section(body: &str, index: usize) -> Option<(String, usize)> {
    let sections = sections(body);
    let s = sections.get(index)?;
    let mut result = body[..s.range.end].to_owned();
    separate(&mut result);
    let cursor = result.len();
    result.push_str(&body[s.range.clone()]);
    if s.range.end < body.len() {
        separate(&mut result);
        result.push_str(&body[s.range.end..]);
    }
    Some((result, cursor))
}
#[derive(Debug)]
struct Edit {
    range: Range<usize>,
    replacement: String,
}
#[derive(Debug)]
pub struct Transposition {
    pub body: String,
    pub chord_count: usize,
    pub key_count: usize,
    edits: Vec<Edit>,
}
impl Transposition {
    pub fn map_cursor(&self, old: usize) -> usize {
        let mut delta: isize = 0;
        for e in &self.edits {
            if old >= e.range.end {
                delta += e.replacement.len() as isize - e.range.len() as isize;
            } else if old >= e.range.start {
                let mut local = (old - e.range.start).min(e.replacement.len());
                while !e.replacement.is_char_boundary(local) {
                    local -= 1;
                }
                return e.range.start.saturating_add_signed(delta) + local;
            } else {
                break;
            }
        }
        old.saturating_add_signed(delta).min(self.body.len())
    }
}
pub fn transpose(body: &str, steps: i8, spelling: Spelling) -> Result<Transposition> {
    let mut edits = vec![];
    let mut chord_count = 0;
    let mut key_count = 0;
    if steps.rem_euclid(12) == 0 {
        return Ok(Transposition {
            body: body.into(),
            chord_count,
            key_count,
            edits,
        });
    }
    for line in body.lines() {
        if directive(line).is_some_and(|d| matches!(d.name.as_str(), "define" | "chord")) {
            bail!(
                "This chart includes custom chord diagrams. Shift a copy without those definitions so the diagrams do not become misleading."
            );
        }
    }
    for b in lyric_brackets(body) {
        if let Some(chord) = Chord::parse(b.text) {
            let replacement = chord.transpose(steps, spelling);
            if replacement != b.text {
                edits.push(Edit {
                    range: b.range,
                    replacement,
                });
                chord_count += 1;
            }
        }
    }
    let mut offset = 0;
    for line in body.split_inclusive('\n') {
        if let Some(d) = directive(line) {
            let key = if matches!(d.name.as_str(), "key" | "k") {
                Some((d.value, d.value_start))
            } else if d.name == "meta"
                && d.value
                    .get(..3)
                    .is_some_and(|s| s.eq_ignore_ascii_case("key"))
                && d.value
                    .get(3..)
                    .is_some_and(|s| s.starts_with(char::is_whitespace))
            {
                let rest = &d.value[3..];
                Some((
                    rest.trim(),
                    d.value_start + 3 + rest.len() - rest.trim_start().len(),
                ))
            } else {
                None
            };
            if let Some((value, start)) = key {
                if let Some(chord) = Chord::parse(value) {
                    edits.push(Edit {
                        range: offset + start..offset + start + value.len(),
                        replacement: chord.transpose(steps, spelling),
                    });
                    key_count += 1;
                }
            }
        }
        offset += line.len();
    }
    edits.sort_by_key(|e| e.range.start);
    let mut result = String::new();
    let mut end = 0;
    for e in &edits {
        result.push_str(&body[end..e.range.start]);
        result.push_str(&e.replacement);
        end = e.range.end;
    }
    result.push_str(&body[end..]);
    Ok(Transposition {
        body: result,
        chord_count,
        key_count,
        edits,
    })
}
/// Text used for rhythm checks; the manuscript itself is never stripped.
pub fn lyrics_only(line: &str) -> String {
    if crate::manuscript::LineType::classify(line) != crate::manuscript::LineType::Lyric {
        return String::new();
    }
    let mut result = String::new();
    let mut offset = 0;
    for b in brackets(line) {
        let open = line[..b.range.start].rfind('[').unwrap();
        let close = b.range.end + line[b.range.end..].find(']').unwrap() + 1;
        result.push_str(&line[offset..open]);
        offset = close;
    }
    result.push_str(&line[offset..]);
    result
}
pub fn chordpro(title: &str, body: &str) -> String {
    let mut result = format!(
        "{{title: {}}}\n",
        title.replace(['{', '}', '\r', '\n'], " ")
    );
    for line in body.split_inclusive('\n') {
        if directive(line).is_some_and(|d| matches!(d.name.as_str(), "title" | "t")) {
            continue;
        }
        if line.trim().starts_with('[') {
            if let Some(title) = heading(line) {
                result.push_str(&format!("{{comment: {}}}", title.replace(['{', '}'], " ")));
                if line.ends_with('\n') {
                    result.push('\n');
                }
                continue;
            }
        }
        result.push_str(line);
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn structure_line_names_are_not_collected_or_transposed_as_chords() {
        let body = "[Am]\n[verse]\n[Am]words [G]home";
        assert_eq!(chords(body), vec![("Am".into(), 1), ("G".into(), 1)]);
        assert_eq!(
            transpose(body, 1, Spelling::Sharps).unwrap().body,
            "[Am]\n[verse]\n[A#m]words [G#]home"
        );
    }
    #[test]
    fn parses_common_chords_but_not_section_names_or_annotations() {
        for s in [
            "C",
            "Am7",
            "Bbmaj7",
            "D/F#",
            "C7(b9,#11)",
            "F#m7b5",
            "E♭m",
            "GΔ7",
            "C6/9/E",
            "Bdim7",
            "Cadd9",
        ] {
            assert!(Chord::parse(s).is_some(), "{s}");
        }
        for s in [
            "Chorus", "Bridge", "Coda", "A story", "Verse 1", "*Coda", "Cfoo", "N.C.", "C/7",
        ] {
            assert!(Chord::parse(s).is_none(), "{s}");
        }
    }
    #[test]
    fn transposes_roots_slash_basses_and_keys_without_touching_lyrics() {
        let body = "{KEY:  Am }\n[Verse 1]\n🎵 [Am]Café [G/B]rain [C7(b9)]again.\n{meta: key F#}\n[*Coda] [N.C.] [Bridge]";
        let t = transpose(body, 1, Spelling::Flats).unwrap();
        assert_eq!(
            t.body,
            "{KEY:  Bbm }\n[Verse 1]\n🎵 [Bbm]Café [Ab/C]rain [Db7(b9)]again.\n{meta: key G}\n[*Coda] [N.C.] [Bridge]"
        );
        assert_eq!((t.chord_count, t.key_count), (3, 2));
        assert_eq!(lyrics_only("🎵 [Am]Café [G/B]rain"), "🎵 Café rain");
    }
    #[test]
    fn rhythm_text_excludes_metadata_and_keeps_inside_word_chords_connected() {
        assert_eq!(lyrics_only("{key: Am}"), "");
        assert_eq!(lyrics_only("{comment: Chorus}"), "");
        assert_eq!(lyrics_only("[Chorus]"), "");
        assert_eq!(lyrics_only("be[Am]long [G/B]home"), "belong home");
        assert_eq!(lyrics_only("🎵 unfinished [chord"), "🎵 unfinished [chord");
    }
    #[test]
    fn cursor_mapping_handles_unicode_accidentals_and_emoji() {
        let body = "🎵 [E♭m]café [G/B]moon";
        let t = transpose(body, 1, Spelling::Sharps).unwrap();
        let point = body.find("café").unwrap();
        let mapped = t.map_cursor(point);
        assert!(t.body.is_char_boundary(mapped));
        assert!(t.body[mapped..].starts_with("café"));
        assert_eq!(t.map_cursor(body.len()), t.body.len());
    }
    #[test]
    fn zero_transposition_is_lossless_and_custom_diagrams_are_protected() {
        let b = "[C#]lyric [N.C.]\r\n";
        assert_eq!(transpose(b, 12, Spelling::Flats).unwrap().body, b);
        assert!(
            transpose(
                "{define: C frets x 3 2 0 1 0}\n[C]words",
                1,
                Spelling::Sharps
            )
            .is_err()
        );
    }
    #[test]
    fn section_outline_distinguishes_chords_and_understands_chordpro() {
        let b = "{key: C}\n[Verse 1]\n[C]Words\n\n{start_of_chorus}\n[Am]More words\n{end_of_chorus}\n[C]\n[N.C.]\n";
        let s = sections(b);
        assert_eq!(s.len(), 4);
        assert_eq!(s[2].title, "C");
        assert_eq!(s[3].title, "N.C.");
        assert_eq!(
            (s[0].title.as_str(), s[0].line, s[0].lines),
            ("Verse 1", 1, 1)
        );
        assert_eq!(s[1].title, "Chorus");
        assert_eq!(s[1].lines, 1);
    }
    #[test]
    fn rearranges_and_duplicates_sections_without_merging_lyric_lines() {
        let b = "{key: C}\n[Verse 1]\n🎵 First\n\n[Chorus]\nSecond";
        let (m, point) = move_section(b, 1, -1).unwrap();
        assert_eq!(m, "{key: C}\n[Chorus]\nSecond\n\n[Verse 1]\n🎵 First\n\n");
        assert!(m[point..].starts_with("[Chorus]"));
        let (d, point) = duplicate_section(b, 1).unwrap();
        assert_eq!(sections(&d).len(), 3);
        assert!(d[point..].starts_with("[Chorus]"));
        assert_eq!(d.matches("Second").count(), 2);
    }
    #[test]
    fn appends_numbered_verses_and_navigable_poem_stanzas() {
        let (b, point) = append_section("[Verse 3]\nWords", "Verse");
        assert!(b.ends_with("[Verse 4]\n"));
        assert_eq!(point, b.len());
        let s = stanzas("Café\nmoon\n\nrain\n\n");
        assert_eq!(s.len(), 2);
        assert_eq!((s[0].lines, s[1].line), (2, 3));
    }
    #[test]
    fn structure_shortcuts_insert_at_current_line_and_preserve_unicode_lyrics() {
        let body = "[Verse 1]\nCafé moon\nRiver home";
        let (inserted, point) =
            insert_section(body, body.find("moon").unwrap() + 2, "Chorus").unwrap();
        assert_eq!(inserted, "[Verse 1]\n[Chorus]\nCafé moon\nRiver home");
        assert_eq!(&inserted[point..], "Café moon\nRiver home");
        let (blank, point) = insert_section("line\n  \nnext", 6, "Verse").unwrap();
        assert_eq!(blank, "line\n[Verse 1]\nnext");
        assert_eq!(&blank[point..], "next");
        let (changed, point) = insert_section("[Intro]\nlyrics", 3, "Bridge").unwrap();
        assert_eq!(changed, "[Bridge]\nlyrics");
        assert_eq!(&changed[point..], "lyrics");
        for name in ["Verse", "Chorus", "Bridge", "Pre-chorus", "Intro", "Outro"] {
            let (inserted, point) = insert_section("", 0, name).unwrap();
            assert_eq!(point, inserted.len());
            assert!(inserted.ends_with("]\n"));
        }
        let (numbered, _) = insert_section("[Verse 4]\n", 10, "Verse").unwrap();
        assert!(numbered.ends_with("[Verse 5]\n"));
        assert!(insert_section("Café", 4, "Verse").is_none());
        assert!(insert_section("line", 5, "Verse").is_none());
    }
    #[test]
    fn structure_insertion_preserves_chord_and_key_metadata() {
        let draft =
            crate::library::Draft::new("Song", "SONG", "{key: Ebm}\n[Ebm]Café moon\nRiver home");
        let source = crate::song_metadata::encode(&draft.body, &draft.chords, &draft.keys);
        let point = crate::song_metadata::source_cursor(3, &draft.chords, &draft.keys);
        let (inserted, point) = insert_section(&source, point, "Chorus").unwrap();
        let next = crate::library::Draft::new("Song", "SONG", inserted.clone());
        assert_eq!(next.body, "[Chorus]\nCafé moon\nRiver home");
        assert_eq!(&next.body[next.chords[0].offset..], "Café moon\nRiver home");
        assert_eq!(next.keys[0].key, "Ebm");
        let extracted = crate::song_metadata::extract(&inserted);
        let decoded = crate::chord_layer::decode(&extracted.body);
        assert_eq!(
            decoded.map_cursor(extracted.map_cursor(point)),
            next.body.find("Café").unwrap()
        );
    }
    #[test]
    fn chordpro_export_turns_section_labels_into_comments_and_keeps_chords() {
        let b = chordpro(
            "New title",
            "{title: Old}\n[Verse 1]\n[Am]Words\n[Chorus]\n[C]More",
        );
        assert_eq!(
            b,
            "{title: New title}\n{comment: Verse 1}\n[Am]Words\n{comment: Chorus}\n[C]More"
        );
        assert_eq!(sections(&b).len(), 2);
    }
}
