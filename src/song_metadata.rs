//! Song keys live beside the lyrics; directives are only an interchange format.
use crate::{
    chord_layer::{self, ChordAnchor},
    chord_search::Key,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KeyChange {
    pub offset: usize,
    pub key: String,
}

pub struct Extracted {
    pub body: String,
    pub keys: Vec<KeyChange>,
    removed: Vec<std::ops::Range<usize>>,
}
impl Extracted {
    pub fn map_cursor(&self, point: usize) -> usize {
        point.saturating_sub(
            self.removed
                .iter()
                .map(|r| point.min(r.end).saturating_sub(r.start))
                .sum::<usize>(),
        )
    }
}
pub fn extract(body: &str) -> Extracted {
    let mut result = Extracted {
        body: String::new(),
        keys: vec![],
        removed: vec![],
    };
    let mut start = 0;
    for line in body.split_inclusive('\n') {
        if let Some(key) = crate::chord_search::directive_key(line) {
            result.keys.push(KeyChange {
                offset: result.body.len(),
                key: key.symbol(),
            });
            result.removed.push(start..start + line.len());
        } else {
            result.body.push_str(line);
        }
        start += line.len();
    }
    result
}
pub fn at(keys: &[KeyChange], point: usize) -> Option<Key> {
    keys.iter()
        .rev()
        .find(|k| k.offset <= point)
        .or_else(|| keys.first())
        .and_then(|k| Key::parse(&k.key))
}
pub fn set(keys: &mut Vec<KeyChange>, point: usize, key: &Key) {
    if let Some(i) = keys
        .iter()
        .rposition(|k| k.offset <= point)
        .or_else(|| (!keys.is_empty()).then_some(0))
    {
        keys[i].key = key.symbol();
    } else {
        keys.push(KeyChange {
            offset: 0,
            key: key.symbol(),
        });
    }
}
pub fn rebase(keys: &[KeyChange], old: &str, new: &str) -> Vec<KeyChange> {
    let mut edit_start = old
        .bytes()
        .zip(new.bytes())
        .take_while(|(a, b)| a == b)
        .count();
    while !new.is_char_boundary(edit_start) {
        edit_start -= 1;
    }
    let mut result: Vec<_> = keys
        .iter()
        .map(|key| {
            let anchors = chord_layer::rebase(
                &[ChordAnchor {
                    offset: key.offset,
                    symbol: "C".into(),
                }],
                old,
                new,
            );
            KeyChange {
                offset: if key.offset == 0 {
                    0
                } else {
                    {
                        let offset = anchors.first().map(|a| a.offset).unwrap_or(edit_start);
                        new[..offset].rfind('\n').map(|i| i + 1).unwrap_or(0)
                    }
                },
                key: key.key.clone(),
            }
        })
        .collect();
    result.sort_by_key(|k| k.offset);
    result
}
pub fn encode(body: &str, chords: &[ChordAnchor], keys: &[KeyChange]) -> String {
    let mut result = chord_layer::encode(body, chords);
    for key in keys.iter().rev() {
        let offset = key.offset
            + chords
                .iter()
                .filter(|c| c.offset < key.offset)
                .map(|c| c.symbol.len() + 2)
                .sum::<usize>();
        if offset <= result.len() && result.is_char_boundary(offset) {
            result.insert_str(offset, &format!("{{key: {}}}\n", key.key));
        }
    }
    result
}
pub fn source_cursor(point: usize, chords: &[ChordAnchor], keys: &[KeyChange]) -> usize {
    point
        + chords
            .iter()
            .filter(|c| c.offset <= point)
            .map(|c| c.symbol.len() + 2)
            .sum::<usize>()
        + keys
            .iter()
            .filter(|k| k.offset <= point)
            .map(|k| format!("{{key: {}}}\n", k.key).len())
            .sum::<usize>()
}

pub fn valid(body: &str, keys: &[KeyChange]) -> bool {
    keys.iter().all(|k| {
        k.offset <= body.len()
            && body.is_char_boundary(k.offset)
            && (k.offset == 0 || body.as_bytes()[k.offset - 1] == b'\n')
            && Key::parse(&k.key).is_some()
    }) && keys.windows(2).all(|pair| pair[0].offset <= pair[1].offset)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::{Draft, Library};
    #[test]
    fn migrates_keys_chords_and_history_without_changing_lyrics() {
        let raw = r#"{"schema_version":2,"drafts":[{"id":"s","title":"Song","kind":"SONG","body":"{key: Ebm}\n[Verse]\nCafé river","chords":[{"offset":25,"symbol":"Ebm"}],"history":[{"id":"v","title":"Song","kind":"SONG","body":"{key: C}\n[C]Café river","saved_at":1,"label":"Old"}]}]}"#;
        let mut library = Library::parse(raw.as_bytes()).unwrap();
        let draft = &mut library.drafts[0];
        assert_eq!(draft.body, "[Verse]\nCafé river");
        assert_eq!(&draft.body[draft.chords[0].offset..], "river");
        assert_eq!(at(&draft.keys, 0).unwrap().symbol(), "Ebm");
        assert_eq!(at(&draft.keys, 0).unwrap().label(), "E♭ minor");
        draft.restore("v").unwrap();
        assert_eq!(draft.body, "Café river");
        assert_eq!(draft.chords[0].offset, 0);
        assert_eq!(at(&draft.keys, 0).unwrap().symbol(), "C");
        let saved = serde_json::to_vec(&library).unwrap();
        assert_eq!(Library::parse(&saved).unwrap(), library);
    }
    #[test]
    fn editing_rebases_modulations_to_line_boundaries_and_exports_clean_text() {
        let mut draft = Draft::new(
            "Song",
            "SONG",
            "{key: C}\nCafé moon\n{key: Dm}\nRiver home\n",
        );
        draft.update("Song".into(), "New line\nCafé moon\nRiver home\n".into());
        assert!(valid(&draft.body, &draft.keys));
        assert_eq!(&draft.body[draft.keys[1].offset..], "River home\n");
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("song.txt");
        crate::transfer::export(
            &path,
            crate::transfer::ExportFormat::Text,
            &draft,
            &Library::new(vec![draft.clone()]),
        )
        .unwrap();
        assert_eq!(std::fs::read_to_string(path).unwrap(), draft.body);
        draft.update("Song".into(), "Only line".into());
        assert!(valid(&draft.body, &draft.keys));
    }
    #[test]
    fn picker_key_changes_only_metadata_and_versions_restore_it() {
        let mut draft = Draft::new("Song", "SONG", "Café river");
        draft.checkpoint("Before key");
        let before = draft.history[0].id.clone();
        set(&mut draft.keys, 3, &Key::parse("Ebm").unwrap());
        assert_eq!(draft.body, "Café river");
        assert!(draft.checkpoint("With key"));
        draft.restore(&before).unwrap();
        assert!(draft.keys.is_empty());
    }
    #[test]
    fn modulations_and_transposition_round_trip_with_anchored_chords() {
        let draft = Draft::new(
            "Song",
            "SONG",
            "{key: C}\n[C]Café moon\n{key: Dm}\n[A7]River home\n",
        );
        assert_eq!(draft.keys.len(), 2);
        let source = encode(&draft.body, &draft.chords, &draft.keys);
        let shifted = crate::music::transpose(&source, 1, crate::music::Spelling::Flats).unwrap();
        let transposed = Draft::new("Song", "SONG", shifted.body);
        assert_eq!(transposed.body, draft.body);
        assert_eq!(at(&transposed.keys, 0).unwrap().symbol(), "Db");
        assert_eq!(
            at(&transposed.keys, draft.body.len()).unwrap().symbol(),
            "Ebm"
        );
        assert_eq!(transposed.chords[1].symbol, "Bb7");
        let mapped = extract(&source);
        let point = mapped.map_cursor(source_cursor(
            draft.body.find("River").unwrap(),
            &draft.chords,
            &draft.keys,
        ));
        let decoded = chord_layer::decode(&mapped.body);
        assert_eq!(decoded.map_cursor(point), draft.body.find("River").unwrap());
    }
}
