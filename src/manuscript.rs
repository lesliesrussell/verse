//! Shared, derived line types. Byte ranges and row numbers refer to unmodified text.
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineType {
    Lyric,
    Structure,
    Blank,
    Directive,
}
impl LineType {
    pub fn classify(text: &str) -> Self {
        let text = text.trim();
        if text.is_empty() {
            return Self::Blank;
        }
        if enclosed(text, '[', ']') {
            return Self::Structure;
        }
        if enclosed(text, '{', '}') {
            return Self::Directive;
        }
        Self::Lyric
    }
    pub fn has_gutter(self) -> bool {
        self == Self::Lyric
    }
}

/// Byte offset after a section's top-level colon. The source stays verbatim;
/// the editor presents its tail as a quieter performance direction.
pub fn direction_start(line: &str) -> Option<usize> {
    if LineType::classify(line) != LineType::Structure {
        return None;
    }
    let mut depth = 0usize;
    for (i, ch) in line.char_indices() {
        match ch {
            '[' => depth += 1,
            ']' => depth = depth.saturating_sub(1),
            ':' if depth == 1 => {
                let tail = &line[i + 1..];
                return (!tail.trim().trim_end_matches(']').trim().is_empty()
                    && !line[..i].trim().trim_start_matches('[').trim().is_empty())
                .then_some(i + 1);
            }
            _ => {}
        }
    }
    None
}

// Require one enclosing pair around the whole line. Inline chord placements and
// adjacent bracket groups do not turn ordinary lyric text into structure.
fn enclosed(text: &str, open: char, close: char) -> bool {
    if !text.starts_with(open) || !text.ends_with(close) {
        return false;
    }
    let mut depth = 0usize;
    for (offset, ch) in text.char_indices() {
        if ch == open {
            depth += 1;
        }
        if ch == close {
            let Some(next) = depth.checked_sub(1) else {
                return false;
            };
            depth = next;
            if depth == 0 && offset + ch.len_utf8() != text.len() {
                return false;
            }
        }
    }
    depth == 0
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManuscriptLine<'a> {
    /// Zero-based editor row, including blank and trailing lines.
    pub row: usize,
    /// Byte range excluding the newline. The original text is never rewritten.
    pub range: Range<usize>,
    pub text: &'a str,
    pub kind: LineType,
}
pub fn lines(body: &str) -> Vec<ManuscriptLine<'_>> {
    let mut start = 0;
    body.split('\n')
        .enumerate()
        .map(|(row, text)| {
            let range = start..start + text.len();
            start += text.len() + 1;
            ManuscriptLine {
                row,
                range,
                text,
                kind: LineType::classify(text),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{LineType, lines};
    #[test]
    fn any_whole_bracketed_label_is_structure_regardless_of_word_or_case() {
        for text in [
            "[verse]",
            "[chorus]",
            " [A completely custom section]  ",
            "[]",
            "[Am]",
            "[N.C.]",
            "[a [nested] cue]",
            "[🎵 Café]",
            "[verse]\r",
        ] {
            assert_eq!(LineType::classify(text), LineType::Structure, "{text}");
            assert!(!LineType::classify(text).has_gutter());
        }
        for text in [
            "[Am]walking home",
            "walking [C]home",
            "[Am]walking[C]",
            "[unclosed",
            "[verse] [chorus]",
        ] {
            assert_eq!(LineType::classify(text), LineType::Lyric, "{text}");
        }
        assert_eq!(LineType::classify("  \r"), LineType::Blank);
        assert_eq!(LineType::classify(" {key: Am} "), LineType::Directive);
    }
    #[test]
    fn typed_rows_keep_unicode_byte_ranges_and_trailing_blank_lines() {
        let body = "[verse]\r\nCafé moon\n\n[chorus]\n";
        let rows = lines(body);
        assert_eq!(rows.len(), 5);
        for (row, line) in rows.iter().enumerate() {
            assert_eq!(line.row, row);
            assert_eq!(&body[line.range.clone()], line.text);
        }
        assert_eq!(rows[1].kind, LineType::Lyric);
        assert_eq!(rows[2].kind, LineType::Blank);
        assert_eq!(rows[3].kind, LineType::Structure);
        assert_eq!(rows[4].kind, LineType::Blank);
    }
}

#[cfg(test)]
mod direction_tests {
    use super::*;
    #[test]
    fn section_directions_are_unicode_safe_and_do_not_rewrite_source() {
        let line = "  [verse: close, conversational; leave space after Café]  ";
        let start = direction_start(line).unwrap();
        assert_eq!(&line[..start], "  [verse:");
        assert_eq!(
            &line[start..],
            " close, conversational; leave space after Café]  "
        );
        assert_eq!(LineType::classify(line), LineType::Structure);
        for line in [
            "[Chorus]",
            "[Verse:]",
            "[: direction]",
            "[Verse: unfinished",
            "a lyric: with words",
            "[C]lyric",
            "{comment: whisper}",
        ] {
            assert_eq!(direction_start(line), None, "{line}");
        }
        assert_eq!(
            direction_start("[bridge [key: C]: swell]"),
            Some("[bridge [key: C]:".len())
        );
    }
    #[test]
    fn suno_keeps_performance_directions_exactly() {
        let body = "[intimate intro: two steel-string guitars; no rolling fingerpicking]

[verse: close vocal; leave space after each line]
Café moon

[chorus: modest lift; no belt]";
        let draft = crate::library::Draft::new("Performance", "SONG", body);
        assert_eq!(crate::transfer::suno_lyrics(&draft), body);
    }
}
