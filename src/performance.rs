//! Writer-owned performance directions, anchored to logical manuscript lines.
use crate::manuscript::{self, LineType};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Direction {
    pub offset: usize,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original: Option<String>,
}
pub struct Decoded {
    pub body: String,
    pub directions: Vec<Direction>,
    removed: Vec<std::ops::Range<usize>>,
}
impl Decoded {
    pub fn map(&self, offset: usize) -> usize {
        offset
            .saturating_sub(
                self.removed
                    .iter()
                    .map(|r| offset.saturating_sub(r.start).min(r.len()))
                    .sum::<usize>(),
            )
            .min(self.body.len())
    }
}
fn parts(line: &str) -> Option<(usize, usize)> {
    let start = manuscript::direction_start(line)?;
    let close = line.rfind(']')?;
    Some((start, close))
}
pub fn decode(body: &str) -> Decoded {
    let mut result = Decoded {
        body: String::new(),
        directions: vec![],
        removed: vec![],
    };
    for line in manuscript::lines(body) {
        if line.row > 0 {
            result.body.push('\n');
        }
        if let Some((start, close)) = parts(line.text) {
            result.directions.push(Direction {
                offset: result.body.len(),
                text: line.text[start..close].trim().into(),
                original: Some(line.text.into()),
            });
            result.body.push_str(&line.text[..start - 1]);
            result.body.push_str(&line.text[close..]);
            result
                .removed
                .push(line.range.start + start - 1..line.range.start + close);
        } else {
            result.body.push_str(line.text);
        }
    }
    result
}
pub fn valid(body: &str, notes: &[Direction]) -> bool {
    let mut seen = std::collections::HashSet::new();
    notes.iter().all(|n| {
        n.offset <= body.len()
            && body.is_char_boundary(n.offset)
            && (n.offset == 0 || body.as_bytes().get(n.offset - 1) == Some(&b'\n'))
            && seen.insert(n.offset)
            && !n.text.trim().is_empty()
            && n.text.len() <= 8192
            && n.original
                .as_ref()
                .is_none_or(|s| s.len() <= 16384 && parts(s).is_some())
    })
}
pub fn encode(body: &str, notes: &[Direction]) -> String {
    let mut out = String::new();
    for line in manuscript::lines(body) {
        if line.row > 0 {
            out.push('\n');
        }
        let Some(note) = notes.iter().find(|n| n.offset == line.range.start) else {
            out.push_str(line.text);
            continue;
        };
        if let Some(original) = &note.original {
            let decoded = decode(original);
            if decoded.body == line.text
                && decoded
                    .directions
                    .first()
                    .is_some_and(|n| n.text == note.text)
            {
                out.push_str(original);
                continue;
            }
        }
        if line.kind == LineType::Structure {
            let close = line.text.rfind(']').unwrap();
            out.push_str(&line.text[..close]);
            out.push_str(": ");
            out.push_str(&note.text);
            out.push_str(&line.text[close..]);
        } else {
            out.push('[');
            out.push_str(&note.text);
            out.push_str("]\n");
            out.push_str(line.text);
        }
    }
    out
}
fn start(body: &str, offset: usize) -> usize {
    body[..offset.min(body.len())]
        .rfind('\n')
        .map(|p| p + 1)
        .unwrap_or(0)
}
pub fn rebase(notes: &[Direction], old: &str, new: &str) -> Vec<Direction> {
    if old == new {
        return notes.to_vec();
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
    let old_lines = manuscript::lines(old);
    let new_lines = manuscript::lines(new);
    let mut out: Vec<Direction> = vec![];
    for note in notes {
        let Some(line) = old_lines.iter().find(|l| l.range.start == note.offset) else {
            continue;
        };
        let exact: Vec<_> = new_lines.iter().filter(|l| l.text == line.text).collect();
        let unique = exact.len() == 1
            && old_lines.iter().filter(|l| l.text == line.text).count() == 1
            && !line.text.is_empty();
        let context_target = if line.kind == LineType::Structure && exact.len() > 1 {
            let old_row = line.row;
            let mut scores: Vec<_> = exact
                .iter()
                .map(|candidate| {
                    let mut score = 0;
                    for distance in 1..=4 {
                        if let (Some(a), Some(b)) = (
                            old_lines.get(old_row + distance),
                            new_lines.get(candidate.row + distance),
                        ) && a.kind == LineType::Lyric
                            && a.text == b.text
                        {
                            score += 16 - distance;
                        }
                    }
                    (score, candidate.range.start)
                })
                .collect();
            scores.sort_by_key(|s| std::cmp::Reverse(s.0));
            scores
                .first()
                .filter(|s| s.0 > 0 && scores.get(1).is_none_or(|second| second.0 < s.0))
                .map(|s| s.1)
        } else {
            None
        };
        let offset = if let Some(target) = context_target {
            target
        } else if unique {
            exact[0].range.start
        } else if note.offset < prefix {
            note.offset
        } else if note.offset >= old_end {
            start(new, new_end + note.offset - old_end)
        } else {
            let line_end = (line.range.end + 1).min(old.len());
            if prefix <= line.range.start && old_end >= line_end && new_end == prefix {
                continue;
            }
            start(new, prefix)
        };
        let mut n = note.clone();
        n.offset = offset.min(new.len());
        if let Some(existing) = out.iter_mut().find(|n| n.offset == offset) {
            existing.text.push('\n');
            existing.text.push_str(&n.text);
            existing.original = None;
        } else {
            out.push(n);
        }
    }
    out.sort_by_key(|n| n.offset);
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn migration_preserves_exact_bracket_output_and_unicode_offsets() {
        let body = " [verse: hushed Café] \nCafé moon\n\n[chorus: lift; no belt]\nSing";
        let d = decode(body);
        assert_eq!(d.body, " [verse] \nCafé moon\n\n[chorus]\nSing");
        assert!(valid(&d.body, &d.directions));
        assert_eq!(encode(&d.body, &d.directions), body);
        assert_eq!(&d.body[d.map(body.find("Sing").unwrap())..], "Sing");
    }
    #[test]
    fn line_anchors_follow_edits_insertions_moves_and_drop_deleted_lines() {
        let old = "[Verse]\nCafé moon\nOther";
        let n = Direction {
            offset: 8,
            text: "Whisper".into(),
            original: None,
        };
        let inserted = "Intro\n[Verse]\nCafé moon\nOther";
        assert_eq!(
            rebase(std::slice::from_ref(&n), old, inserted)[0].offset,
            14
        );
        assert_eq!(
            rebase(
                std::slice::from_ref(&n),
                old,
                "[Verse]\nCafé bright moon\nOther"
            )[0]
            .offset,
            8
        );
        assert_eq!(
            rebase(std::slice::from_ref(&n), old, "Other\nCafé moon\n[Verse]")[0].offset,
            6
        );
        assert!(rebase(&[n], old, "[Verse]\nOther").is_empty());
    }
    #[test]
    fn any_line_can_have_a_bracketed_output_direction() {
        let n = Direction {
            offset: 0,
            text: "softly".into(),
            original: None,
        };
        assert_eq!(encode("Café", std::slice::from_ref(&n)), "[softly]\nCafé");
        assert_eq!(encode("[Verse]", &[n]), "[Verse: softly]");
    }
}

/// Clipboard selections include directions only for complete selected lines.
pub fn copy_range(body: &str, notes: &[Direction], range: std::ops::Range<usize>) -> String {
    let selected = &body[range.clone()];
    let selected_notes: Vec<_> = notes
        .iter()
        .filter(|n| {
            manuscript::lines(body).iter().any(|l| {
                l.range.start == n.offset
                    && l.range.start >= range.start
                    && l.range.end <= range.end
            })
        })
        .map(|n| {
            let mut n = n.clone();
            n.offset -= range.start;
            n
        })
        .collect();
    encode(selected, &selected_notes)
}
/// Map a canonical anchor into a bracketed output copy, without ambiguous diff matching.
pub fn output_offset(body: &str, notes: &[Direction], point: usize) -> usize {
    let mut output = 0;
    for line in manuscript::lines(body) {
        let local: Vec<_> = notes
            .iter()
            .filter(|n| n.offset == line.range.start)
            .map(|n| {
                let mut n = n.clone();
                n.offset = 0;
                n
            })
            .collect();
        let rendered = encode(line.text, &local);
        if line.range.start <= point && point <= line.range.end {
            let relative = point - line.range.start;
            let insertion = if local.is_empty() {
                0
            } else if line.kind != LineType::Structure
                || relative >= line.text.rfind(']').unwrap_or(line.text.len())
            {
                rendered.len() - line.text.len()
            } else {
                0
            };
            return output + relative + insertion;
        }
        output += rendered.len() + 1;
    }
    output.saturating_sub(1)
}

#[cfg(test)]
mod persistence_tests {
    use super::*;
    use crate::library::{Draft, Library};
    #[test]
    fn metadata_round_trips_history_and_invalid_anchors_are_rejected() {
        let mut d = Draft::new("Song", "SONG", "[verse: softly]\nCafé moon");
        let body = d.body.clone();
        d.checkpoint("Direction");
        d.directions[0].text = "louder".into();
        let first = d.history[0].id.clone();
        assert!(d.restore(&first).unwrap());
        assert_eq!(d.body, body);
        assert_eq!(d.directions[0].text, "softly");
        let mut l = Library::new(vec![d]);
        let bytes = serde_json::to_vec(&l).unwrap();
        assert_eq!(Library::parse(&bytes).unwrap(), l);
        l.drafts[0].directions[0].offset = 1;
        assert!(Library::parse(&serde_json::to_vec(&l).unwrap()).is_err());
    }
    #[test]
    fn selection_copy_and_chordpro_keep_directions_and_chord_positions() {
        let draft = Draft::new(
            "Performance",
            "SONG",
            "[Verse: softly]\n[C]Café moon\n[Verse: louder]\n[G]Moon rise",
        );
        assert_eq!(
            copy_range(&draft.body, &draft.directions, 0..draft.body.len()),
            draft.performed_body()
        );
        let lyric = draft.body.find("Café").unwrap();
        assert_eq!(
            copy_range(&draft.body, &draft.directions, lyric..lyric + "Café".len()),
            "Café"
        );
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("song.cho");
        crate::transfer::export(
            &path,
            crate::transfer::ExportFormat::ChordPro,
            &draft,
            &Library::new(vec![draft.clone()]),
        )
        .unwrap();
        let result = std::fs::read_to_string(path).unwrap();
        assert!(result.contains("softly"));
        assert!(result.contains("louder"));
        assert!(result.contains("[C]Café moon"));
        assert!(result.contains("[G]Moon rise"));
    }
    #[test]
    fn duplicate_section_names_follow_their_own_lyrics_when_reordered() {
        let old = "[verse]\nFirst verse words\n\n[verse]\nSecond verse words";
        let new = "[verse]\nSecond verse words\n\n[verse]\nFirst verse words";
        let notes = vec![
            Direction {
                offset: 0,
                text: "hushed".into(),
                original: None,
            },
            Direction {
                offset: old.rfind("[verse]").unwrap(),
                text: "strong".into(),
                original: None,
            },
        ];
        let result = rebase(&notes, old, new);
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].text, "strong");
        assert_eq!(result[1].text, "hushed");
    }
}
