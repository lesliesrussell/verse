//! Chords are annotations anchored to UTF-8 lyric positions, never editor text.
use crate::{
    manuscript::{self, LineType},
    music,
};
use serde::{Deserialize, Serialize};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ChordAnchor {
    pub offset: usize,
    pub symbol: String,
}
/// A quick-entry target must be an actual word in a song's lyric line.
/// At the word end, the insertion caret still belongs to that word.
pub fn word_target(kind: &str, body: &str, cursor: usize) -> Option<Range<usize>> {
    if kind != "SONG" || cursor > body.len() || !body.is_char_boundary(cursor) {
        return None;
    }
    let line = manuscript::lines(body)
        .into_iter()
        .find(|line| line.range.start <= cursor && cursor <= line.range.end)?;
    if line.kind != LineType::Lyric {
        return None;
    }
    line.text.unicode_word_indices().find_map(|(start, word)| {
        let start = line.range.start + start;
        let range = start..start + word.len();
        (start <= cursor && cursor <= range.end && word.chars().any(char::is_alphabetic))
            .then_some(range)
    })
}
pub struct Decoded {
    pub body: String,
    pub chords: Vec<ChordAnchor>,
    removed: Vec<Range<usize>>,
}
impl Decoded {
    pub fn map_cursor(&self, point: usize) -> usize {
        let removed: usize = self
            .removed
            .iter()
            .map(|r| point.saturating_sub(r.start).min(r.len()))
            .sum();
        point.saturating_sub(removed).min(self.body.len())
    }
}
/// Decode legacy/ChordPro notation only on lyric lines. [Verse] stays structure.
pub fn decode(body: &str) -> Decoded {
    let mut result = Decoded {
        body: String::new(),
        chords: vec![],
        removed: vec![],
    };
    let mut copied = 0;
    for line in manuscript::lines(body) {
        if line.kind != LineType::Lyric {
            continue;
        }
        let mut scan = 0;
        while let Some(open) = line.text[scan..].find('[').map(|i| i + scan) {
            let Some(close) = line.text[open + 1..].find(']').map(|i| i + open + 1) else {
                break;
            };
            let symbol = line.text[open + 1..close].trim();
            if music::Chord::parse(symbol).is_some() {
                let start = line.range.start + open;
                let end = line.range.start + close + 1;
                result.body.push_str(&body[copied..start]);
                result.chords.push(ChordAnchor {
                    offset: result.body.len(),
                    symbol: symbol.into(),
                });
                result.removed.push(start..end);
                copied = end;
            }
            scan = close + 1;
        }
    }
    result.body.push_str(&body[copied..]);
    result
}
/// ChordPro is the interchange representation; it is not the editing surface.
pub fn encode(body: &str, chords: &[ChordAnchor]) -> String {
    let mut anchors: Vec<_> = chords
        .iter()
        .filter(|c| c.offset <= body.len() && body.is_char_boundary(c.offset))
        .collect();
    anchors.sort_by_key(|c| c.offset);
    let mut result = String::new();
    let mut copied = 0;
    for chord in anchors {
        result.push_str(&body[copied..chord.offset]);
        result.push('[');
        result.push_str(&chord.symbol);
        result.push(']');
        copied = chord.offset;
    }
    result.push_str(&body[copied..]);
    result
}
/// Move surviving anchors with a text edit. Deleting the anchored text removes
/// its chord; the view remembers prior text/chord states for native text Undo.
pub fn rebase(chords: &[ChordAnchor], old: &str, new: &str) -> Vec<ChordAnchor> {
    if old == new {
        return chords.to_vec();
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
    chords
        .iter()
        .filter_map(|c| {
            let offset = if c.offset < prefix {
                c.offset
            } else if c.offset >= old_end {
                new_end + c.offset.saturating_sub(old_end)
            } else {
                return None;
            };
            (offset <= new.len() && new.is_char_boundary(offset)).then(|| ChordAnchor {
                offset,
                symbol: c.symbol.clone(),
            })
        })
        .collect()
}
pub fn valid(body: &str, chords: &[ChordAnchor]) -> bool {
    chords.iter().all(|c| {
        c.offset <= body.len()
            && body.is_char_boundary(c.offset)
            && music::Chord::parse(&c.symbol).is_some()
    })
}
pub fn palette(chords: &[ChordAnchor]) -> Vec<(String, usize)> {
    let mut result: Vec<(String, usize)> = vec![];
    for chord in chords {
        if let Some((_, count)) = result.iter_mut().find(|(name, _)| name == &chord.symbol) {
            *count += 1;
        } else {
            result.push((chord.symbol.clone(), 1));
        }
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keyboard_target_requires_a_song_lyric_word_and_preserves_unicode_boundaries() {
        let body = "[Verse]\nCafé river's light  moon\n\n{key: Am}";
        let point = body.find("river").unwrap();
        let target = word_target("SONG", body, point + 3).unwrap();
        assert_eq!(&body[target.clone()], "river's");
        assert_eq!(target.start, point);
        assert_eq!(
            &body[word_target("SONG", body, body.find("Café").unwrap() + 3).unwrap()],
            "Café"
        );
        assert!(word_target("POEM", body, point).is_none());
        assert!(word_target("SONG", body, 2).is_none());
        assert!(word_target("SONG", body, body.find("  ").unwrap() + 1).is_none());
        assert!(word_target("SONG", body, body.find("key").unwrap()).is_none());
        assert!(word_target("SONG", body, body.len() + 1).is_none());
        assert!(word_target("SONG", "🎵 ...", 0).is_none());
        assert!(word_target("SONG", "Café", 4).is_none());
        assert_eq!(word_target("SONG", "moon", 4), Some(0..4));
    }
    #[test]
    fn legacy_song_and_saved_versions_migrate_and_restore_their_chord_layers() {
        let raw = br#"{"schema_version":1,"drafts":[{"id":"song","title":"Song","kind":"SONG","body":"[Verse]\n[Am]home","history":[{"id":"old","title":"Song","kind":"SONG","body":"[C]home","saved_at":1,"label":"Earlier"}]}]}"#;
        let mut library = crate::library::Library::parse(raw).unwrap();
        assert_eq!(library.schema_version, 7);
        let draft = &mut library.drafts[0];
        assert_eq!(draft.body, "[Verse]\nhome");
        assert_eq!(draft.chords[0].symbol, "Am");
        assert_eq!(draft.history[0].body, "home");
        draft.restore("old").unwrap();
        assert_eq!(draft.body, "home");
        assert_eq!(draft.chords[0].symbol, "C");
        let json = serde_json::to_vec(&library).unwrap();
        assert_eq!(crate::library::Library::parse(&json).unwrap(), library);
    }
    #[test]
    fn section_reordering_and_repetition_keep_chords_attached_to_their_lyrics() {
        let decoded = decode("[Verse]\n[Am]Café moon\n\n[Chorus]\n[G]Silver rain");
        let source = encode(&decoded.body, &decoded.chords);
        let (moved, _) = music::move_section(&source, 1, -1).unwrap();
        let moved = decode(&moved);
        assert_eq!(moved.chords[0].symbol, "G");
        assert!(moved.body[moved.chords[0].offset..].starts_with("Silver"));
        let (repeated, _) = music::duplicate_section(&source, 1).unwrap();
        assert_eq!(decode(&repeated).chords.len(), 3);
    }
    #[test]
    fn decodes_chordpro_into_clean_lyrics_and_anchors_without_changing_structure() {
        let raw = "[Verse]\n[Am]Café [G/B]moon\nbe[C]long\n[Am]\n";
        let decoded = decode(raw);
        assert_eq!(decoded.body, "[Verse]\nCafé moon\nbelong\n[Am]\n");
        assert_eq!(decoded.chords.len(), 3);
        assert_eq!(encode(&decoded.body, &decoded.chords), raw);
        assert_eq!(
            decoded.map_cursor(raw.find("moon").unwrap()),
            decoded.body.find("moon").unwrap()
        );
    }
    #[test]
    fn anchors_follow_unicode_edits_and_are_removed_with_deleted_words() {
        let old = "Café moon";
        let chords = vec![ChordAnchor {
            offset: 6,
            symbol: "Am".into(),
        }];
        let moved = rebase(&chords, old, "🎵 Café moon");
        assert_eq!(moved[0].offset, 11);
        assert_eq!(rebase(&moved, "🎵 Café moon", old), chords);
        assert!(rebase(&chords, old, "Café ").is_empty());
        assert!(valid(old, &chords));
    }
}
