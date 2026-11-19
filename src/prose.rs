//! Pure manuscript editing operations; all offsets are UTF-8 boundaries.
use crate::{
    emacs::Command,
    manuscript::{self, LineType},
};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;
#[derive(Debug)]
pub struct Edit {
    pub range: Range<usize>,
    pub text: String,
    pub anchor: usize,
    pub point: usize,
    pub lines: Vec<(Range<usize>, usize)>,
}
impl Edit {
    pub fn map(&self, offset: usize) -> usize {
        self.lines
            .iter()
            .find(|(r, _)| r.contains(&offset))
            .map(|(r, n)| n + offset - r.start)
            .unwrap_or_else(|| {
                if offset >= self.range.end {
                    self.range.start + self.text.len() + offset - self.range.end
                } else if offset >= self.range.start {
                    self.range.start
                } else {
                    offset
                }
            })
    }
}
fn change(range: Range<usize>, text: String, point: usize) -> Edit {
    Edit {
        range,
        text,
        anchor: point,
        point,
        lines: vec![],
    }
}
pub fn line_start(s: &str, p: usize) -> usize {
    s[..p].rfind('\n').map_or(0, |i| i + 1)
}
pub fn line_end(s: &str, p: usize) -> usize {
    s[p..].find('\n').map_or(s.len(), |i| p + i)
}
pub fn words(s: &str) -> Vec<Range<usize>> {
    s.unicode_word_indices()
        .map(|(i, w)| i..i + w.len())
        .collect()
}
pub fn stanza(s: &str, p: usize) -> Range<usize> {
    let rows = manuscript::lines(s);
    let i = rows.iter().rposition(|l| l.range.start <= p).unwrap_or(0);
    let mut a = i;
    let mut b = i;
    while a > 0 && rows[a - 1].kind != LineType::Blank && rows[a].kind != LineType::Structure {
        a -= 1;
    }
    while b + 1 < rows.len()
        && rows[b + 1].kind != LineType::Blank
        && rows[b + 1].kind != LineType::Structure
    {
        b += 1;
    }
    rows[a].range.start..rows[b].range.end
}
pub fn sentence(s: &str, p: usize, forward: bool) -> usize {
    let mut starts = vec![0];
    for (i, c) in s.char_indices() {
        if matches!(c, '.' | '!' | '?' | '\n') {
            let mut end = i + c.len_utf8();
            while end < s.len() {
                let ch = s[end..].chars().next().unwrap();
                if !ch.is_whitespace() {
                    break;
                }
                end += ch.len_utf8();
            }
            if c == '\n' || end > i + c.len_utf8() || end == s.len() {
                starts.push(end);
            }
        }
    }
    if forward {
        starts.into_iter().find(|&n| n > p).unwrap_or(s.len())
    } else {
        starts.into_iter().filter(|&n| n < p).last().unwrap_or(0)
    }
}
pub fn selection(s: &str, p: usize, cmd: Command) -> Range<usize> {
    use Command::*;
    match cmd {
        MarkAll => 0..s.len(),
        MarkLine => line_start(s, p)..(line_end(s, p) + 1).min(s.len()),
        MarkStanza => stanza(s, p),
        _ => words(s).into_iter().find(|r| r.end > p).unwrap_or(p..p),
    }
}
pub fn plan_count(s: &str, p: usize, sel: Range<usize>, cmd: Command, count: i32) -> Option<Edit> {
    use Command::*;
    if count == 0 {
        return None;
    }
    if count == 1 {
        return plan(s, p, sel, cmd);
    }
    let cmd = if count < 0 {
        match cmd {
            MoveLinesUp => MoveLinesDown,
            MoveLinesDown => MoveLinesUp,
            MoveStanzaUp => MoveStanzaDown,
            MoveStanzaDown => MoveStanzaUp,
            _ => cmd,
        }
    } else {
        cmd
    };
    let mut text = s.to_owned();
    let mut point = p;
    let mut anchor = if p == sel.start { sel.end } else { sel.start };
    let mut mapping: Vec<_> = s
        .char_indices()
        .map(|(i, c)| (i..i + c.len_utf8(), i))
        .collect();
    mapping.push((s.len()..s.len() + 1, s.len()));
    let mut moved = false;
    let mut changed = false;
    for _ in 0..count.unsigned_abs() {
        let Some(e) = plan(&text, point, anchor.min(point)..anchor.max(point), cmd) else {
            break;
        };
        if !e.lines.is_empty() {
            moved = true;
            for (_, p) in &mut mapping {
                *p = e.map(*p)
            }
        }
        text.replace_range(e.range, &e.text);
        point = e.point;
        anchor = e.anchor;
        changed = true;
    }
    changed.then(|| Edit {
        range: 0..s.len(),
        text,
        anchor,
        point,
        lines: if moved { mapping } else { vec![] },
    })
}

pub fn plan(s: &str, p: usize, sel: Range<usize>, cmd: Command) -> Option<Edit> {
    use Command::*;
    match cmd {
        MoveLinesUp | MoveLinesDown | MoveStanzaUp | MoveStanzaDown => {
            return move_passage(s, p, sel, cmd);
        }
        TransposeChars => {
            let end = if p == s.len() || s[p..].starts_with('\n') {
                p
            } else {
                s[p..]
                    .graphemes(true)
                    .next()
                    .map(|g| p + g.len())
                    .unwrap_or(p)
            };
            let pair: Vec<_> = s[..end].grapheme_indices(true).rev().take(2).collect();
            if pair.len() < 2 || pair.iter().any(|(_, g)| g.contains('\n')) {
                return None;
            }
            let a = pair[1].0;
            let mut edit = change(a..end, format!("{}{}", pair[0].1, pair[1].1), end);
            edit.lines = vec![
                (pair[1].0..pair[0].0, a + pair[0].1.len()),
                (pair[0].0..end, a),
            ];
            return Some(edit);
        }
        TransposeWords => {
            let ws = words(s);
            let right = ws.iter().position(|r| r.start >= p).unwrap_or(ws.len());
            let (a, b) = if right == ws.len() {
                if ws.len() < 2 {
                    return None;
                }
                (ws.len() - 2, ws.len() - 1)
            } else {
                if right == 0 {
                    return None;
                }
                (right - 1, right)
            };
            let a = &ws[a];
            let b = &ws[b];
            let mut edit = change(
                a.start..b.end,
                format!("{}{}{}", &s[b.clone()], &s[a.end..b.start], &s[a.clone()]),
                b.end,
            );
            edit.lines = vec![
                (a.clone(), a.start + b.len() + b.start - a.end),
                (b.clone(), a.start),
                (a.end..b.start, a.start + b.len()),
            ];
            return Some(edit);
        }
        UpperWord | LowerWord | CapitalizeWord | UpperRegion | LowerRegion => {
            let r = if matches!(cmd, UpperRegion | LowerRegion) {
                sel
            } else {
                let r = words(s).into_iter().find(|r| r.end > p)?;
                p.max(r.start)..r.end
            };
            if r.is_empty() {
                return None;
            }
            let text = match cmd {
                UpperWord | UpperRegion => s[r.clone()].to_uppercase(),
                LowerWord | LowerRegion => s[r.clone()].to_lowercase(),
                _ => {
                    let mut chars = s[r.clone()].chars();
                    chars.next()?.to_uppercase().collect::<String>()
                        + &chars.as_str().to_lowercase()
                }
            };
            let end = r.start + text.len();
            let mut edit = change(r.clone(), text, end);
            let mut mapped = r.start;
            for (i, ch) in s[r.clone()].char_indices() {
                edit.lines
                    .push((r.start + i..r.start + i + ch.len_utf8(), mapped));
                mapped += match cmd {
                    UpperWord | UpperRegion => ch.to_uppercase().collect::<String>().len(),
                    LowerWord | LowerRegion => ch.to_lowercase().collect::<String>().len(),
                    _ => {
                        if i == 0 {
                            ch.to_uppercase().collect::<String>().len()
                        } else {
                            ch.to_lowercase().collect::<String>().len()
                        }
                    }
                };
            }
            return Some(edit);
        }
        OpenLine => return Some(change(p..p, "\n".into(), p)),
        OneSpace | DeleteSpace => {
            let a = s[..p]
                .char_indices()
                .rev()
                .take_while(|(_, c)| matches!(c, ' ' | '\t'))
                .last()
                .map_or(p, |(i, _)| i);
            let b = p + s[p..]
                .chars()
                .take_while(|c| matches!(c, ' ' | '\t'))
                .map(char::len_utf8)
                .sum::<usize>();
            let t = if cmd == OneSpace { " " } else { "" };
            return Some(change(a..b, t.into(), a + t.len()));
        }
        JoinLine => {
            let start = line_start(s, p);
            if start == 0 {
                return None;
            }
            let a = s[..start - 1].trim_end_matches([' ', '\t']).len();
            let end = start
                + s[start..]
                    .chars()
                    .take_while(|c| matches!(c, ' ' | '\t'))
                    .map(char::len_utf8)
                    .sum::<usize>();
            let t = if a > 0 && end < s.len() { " " } else { "" };
            return Some(change(a..end, t.into(), a + t.len()));
        }
        _ => {}
    }
    None
}
fn move_passage(s: &str, p: usize, sel: Range<usize>, cmd: Command) -> Option<Edit> {
    use Command::*;
    let rows = manuscript::lines(s);
    let count = rows.len();
    let mut groups = vec![0];
    let stanza_mode = matches!(cmd, MoveStanzaUp | MoveStanzaDown);
    if stanza_mode {
        for i in 1..count {
            if rows[i].kind == LineType::Structure
                || (rows[i].kind != LineType::Blank && rows[i - 1].kind == LineType::Blank)
            {
                groups.push(i)
            }
        }
    } else {
        groups.extend(1..count)
    }
    groups.push(count);
    let arow = rows
        .iter()
        .rposition(|l| l.range.start <= sel.start)
        .unwrap_or(0);
    let end = if sel.is_empty() {
        p
    } else {
        sel.end.saturating_sub(1)
    };
    let brow = rows
        .iter()
        .rposition(|l| l.range.start <= end)
        .unwrap_or(arow);
    let a = groups.partition_point(|&i| i <= arow) - 1;
    let b = groups.partition_point(|&i| i <= brow) - 1;
    let up = matches!(cmd, MoveLinesUp | MoveStanzaUp);
    if (up && a == 0) || (!up && b + 2 >= groups.len()) {
        return None;
    }
    let (lo, mid, hi) = if up {
        (groups[a - 1], groups[a], groups[b + 1])
    } else {
        (groups[a], groups[b + 1], groups[b + 2])
    };
    let mut order: Vec<_> = (0..count).collect();
    if stanza_mode {
        let mut blocks: Vec<_> = (0..groups.len() - 1).collect();
        let (ga, gm, gb) = if up {
            (a - 1, a, b + 1)
        } else {
            (a, b + 1, b + 2)
        };
        blocks[ga..gb].rotate_left(gm - ga);
        order.clear();
        for (slot, &block) in blocks.iter().enumerate() {
            let mut end = groups[block + 1];
            while end > groups[block] && rows[end - 1].kind == LineType::Blank {
                end -= 1;
            }
            order.extend(groups[block]..end);
            let mut sep = groups[slot + 1];
            while sep > groups[slot] && rows[sep - 1].kind == LineType::Blank {
                sep -= 1;
            }
            order.extend(sep..groups[slot + 1]);
        }
    } else {
        order[lo..hi].rotate_left(mid - lo);
    }
    let mut text = String::new();
    let mut mapping = vec![];
    for (i, &row) in order.iter().enumerate() {
        if i > 0 {
            text.push('\n')
        }
        mapping.push((rows[row].range.start..(rows[row].range.end + 1), text.len()));
        text.push_str(rows[row].text);
    }
    let mut edit = change(0..s.len(), text, 0);
    edit.lines = mapping;
    let endpoint = |edit: &Edit, point: usize| {
        if !sel.is_empty() && point == sel.end {
            edit.map(point - 1) + 1
        } else {
            edit.map(point)
        }
    };
    edit.point = endpoint(&edit, p).min(edit.text.len());
    edit.anchor = if sel.is_empty() {
        edit.point
    } else {
        let anchor = if p == sel.start { sel.end } else { sel.start };
        endpoint(&edit, anchor).min(edit.text.len())
    };
    Some(edit)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn apply(s: &str, p: usize, c: Command) -> String {
        let e = plan(s, p, p..p, c).unwrap();
        let mut x = s.to_owned();
        x.replace_range(e.range, &e.text);
        x
    }
    #[test]
    fn corrections_are_unicode_safe() {
        assert_eq!(apply("aé", 1, Command::TransposeChars), "éa");
        assert_eq!(apply("one two", 3, Command::TransposeWords), "two one");
        assert_eq!(apply("élan", 0, Command::UpperWord), "ÉLAN");
        assert_eq!(apply("a  \tb", 3, Command::OneSpace), "a b");
        assert_eq!(apply("a\n  b", 4, Command::JoinLine), "a b");
    }
    #[test]
    fn moves_map_every_line_including_repeated_lines() {
        let s = "[verse]\nsame\n\n[chorus]\nsame";
        let e = plan(s, 0, 0..0, Command::MoveStanzaDown).unwrap();
        assert_eq!(e.text, "[chorus]\nsame\n\n[verse]\nsame");
        for row in manuscript::lines(s) {
            let n = e.map(row.range.start);
            assert!(e.text[n..].starts_with(row.text));
        }
        assert_eq!(e.point, 15);
    }
    #[test]
    fn selected_lines_keep_endpoints_and_counted_moves_keep_offsets() {
        let e = plan("one\ntwo\nthree", 4, 4..8, Command::MoveLinesUp).unwrap();
        assert_eq!(e.text, "two\none\nthree");
        assert_eq!((e.anchor, e.point), (4, 0));
        let e = plan_count("one\ntwo\nthree", 0, 0..0, Command::MoveLinesDown, 2).unwrap();
        assert_eq!(e.text, "two\nthree\none");
        assert_eq!(e.map(1), 11);
        let e = plan_count("one two", 0, 0..0, Command::UpperWord, 2).unwrap();
        assert_eq!(e.text, "ONE TWO");
    }
    #[test]
    fn correction_offsets_keep_word_annotations_and_line_notes() {
        let e = plan("one two", 3, 3..3, Command::TransposeWords).unwrap();
        assert_eq!(e.map(0), 4);
        assert_eq!(e.map(4), 0);
        let e = plan("ß one", 0, 0..0, Command::UpperWord).unwrap();
        assert_eq!(e.text, "SS");
        assert_eq!(e.map(3), 3);
        let e = plan_count("ß one", 0, 0..0, Command::UpperWord, 2).unwrap();
        assert_eq!(e.text, "SS ONE");
        assert_eq!(e.map(3), 3);
    }
    #[test]
    fn annotations_follow_identical_lines_without_text_changes() {
        let s = "same\nsame";
        let e = plan(s, 0, 0..0, Command::MoveLinesDown).unwrap();
        assert_eq!(e.text, s);
        assert_eq!(e.map(0), 5);
        assert_eq!(e.map(5), 0);
        let notes = vec![
            crate::performance::Direction {
                offset: e.map(0),
                text: "whisper".into(),
                original: None,
            },
            crate::performance::Direction {
                offset: e.map(5),
                text: "shout".into(),
                original: None,
            },
        ];
        assert!(crate::performance::valid(&e.text, &notes));
        assert_eq!(
            crate::performance::encode(&e.text, &notes),
            "[shout]\nsame\n[whisper]\nsame"
        );
    }
    #[test]
    fn line_selection_edges_and_motion() {
        assert_eq!(selection("one\ntwo", 0, Command::MarkLine), 0..4);
        assert_eq!(sentence("First. Next!", 0, true), 7);
        assert_eq!(apply("one\ntwo", 0, Command::MoveLinesDown), "two\none");
        assert!(plan("one", 0, 0..0, Command::MoveLinesUp).is_none());
    }
}
