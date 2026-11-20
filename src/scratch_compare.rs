//! Read-only passage comparison. Byte ranges always refer to the original UTF-8 strings.
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;
#[derive(Debug)]
pub struct Row {
    pub left: Option<usize>,
    pub right: Option<usize>,
    pub removed: Vec<Range<usize>>,
    pub added: Vec<Range<usize>>,
}
fn matches(a: &[&str], b: &[&str]) -> Vec<(usize, usize)> {
    // Bound work for large pasted passages. Equal prefixes/suffixes still align.
    if a.len().saturating_mul(b.len()) > 250_000 {
        let prefix = a.iter().zip(b).take_while(|(a, b)| a == b).count();
        let suffix = a[prefix..]
            .iter()
            .rev()
            .zip(b[prefix..].iter().rev())
            .take_while(|(a, b)| a == b)
            .count();
        return (0..prefix)
            .map(|i| (i, i))
            .chain(
                (0..suffix)
                    .rev()
                    .map(|i| (a.len() - 1 - i, b.len() - 1 - i)),
            )
            .collect();
    }
    let width = b.len() + 1;
    let mut dp = vec![0usize; (a.len() + 1) * width];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            dp[i * width + j] = if a[i] == b[j] {
                1 + dp[(i + 1) * width + j + 1]
            } else {
                dp[(i + 1) * width + j].max(dp[i * width + j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut out = vec![];
    while i < a.len() && j < b.len() {
        if a[i] == b[j] {
            out.push((i, j));
            i += 1;
            j += 1;
        } else if dp[(i + 1) * width + j] >= dp[i * width + j + 1] {
            i += 1
        } else {
            j += 1
        }
    }
    out
}
fn changed(a: &str, b: &str) -> (Vec<Range<usize>>, Vec<Range<usize>>) {
    let aa: Vec<_> = a.split_word_bound_indices().collect();
    let bb: Vec<_> = b.split_word_bound_indices().collect();
    let equal = matches(
        &aa.iter().map(|(_, s)| *s).collect::<Vec<_>>(),
        &bb.iter().map(|(_, s)| *s).collect::<Vec<_>>(),
    );
    let mut left = vec![true; aa.len()];
    let mut right = vec![true; bb.len()];
    for (i, j) in equal {
        left[i] = false;
        right[j] = false;
    }
    let ranges = |tokens: Vec<(usize, &str)>, flags: Vec<bool>| {
        let mut out: Vec<Range<usize>> = vec![];
        for ((i, t), changed) in tokens.into_iter().zip(flags) {
            if changed {
                let end = i + t.len();
                if let Some(last) = out.last_mut().filter(|last| last.end == i) {
                    last.end = end
                } else {
                    out.push(i..end)
                }
            }
        }
        out
    };
    (ranges(aa, left), ranges(bb, right))
}
pub fn rows(a: &str, b: &str) -> Vec<Row> {
    let left: Vec<_> = a.split('\n').collect();
    let right: Vec<_> = b.split('\n').collect();
    let anchors = matches(&left, &right);
    let (mut i, mut j) = (0, 0);
    let mut out = vec![];
    for (x, y) in anchors
        .into_iter()
        .chain(std::iter::once((left.len(), right.len())))
    {
        while i < x || j < y {
            let l = (i < x).then_some(i);
            let r = (j < y).then_some(j);
            let (removed, added) = changed(l.map_or("", |n| left[n]), r.map_or("", |n| right[n]));
            out.push(Row {
                left: l,
                right: r,
                removed,
                added,
            });
            i += usize::from(l.is_some());
            j += usize::from(r.is_some());
        }
        if x < left.len() {
            out.push(Row {
                left: Some(x),
                right: Some(y),
                removed: vec![],
                added: vec![],
            });
            i = x + 1;
            j = y + 1;
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aligns_insertions_and_preserves_repeated_lines() {
        let r = rows(
            "[Verse]\nMoon\nMoon\nStone",
            "[Verse]\nNew\nMoon\nMoon\nStone",
        );
        assert_eq!(
            r.iter().map(|r| (r.left, r.right)).collect::<Vec<_>>(),
            vec![
                (Some(0), Some(0)),
                (None, Some(1)),
                (Some(1), Some(2)),
                (Some(2), Some(3)),
                (Some(3), Some(4))
            ]
        );
    }
    #[test]
    fn highlights_unicode_words_and_punctuation_without_splitting_bytes() {
        let a = "Café 🌙, carry me home.";
        let b = "Café 🌙, carry us home!";
        let r = rows(a, b);
        assert_eq!(r.len(), 1);
        let l: Vec<_> = r[0].removed.iter().map(|r| &a[r.clone()]).collect();
        let right: Vec<_> = r[0].added.iter().map(|r| &b[r.clone()]).collect();
        assert_eq!(l, vec!["me", "."]);
        assert_eq!(right, vec!["us", "!"]);
    }
    #[test]
    fn includes_deletions_blank_lines_and_trailing_newline() {
        let r = rows("one\n\ntwo\n", "one\ntwo");
        assert_eq!(r.iter().filter(|r| r.right.is_none()).count(), 2);
        let r = rows("", "new");
        assert_eq!(r[0].added, vec![0..3]);
        assert!(rows("same", "same")[0].added.is_empty());
    }
    #[test]
    fn large_changes_are_bounded_and_keep_equal_edges() {
        let a = format!("head\n{}\ntail", "a\n".repeat(800));
        let b = format!("head\n{}\ntail", "b\n".repeat(800));
        let r = rows(&a, &b);
        assert!(r.first().unwrap().removed.is_empty());
        assert!(r.last().unwrap().added.is_empty());
        assert_eq!(
            r.iter().filter(|r| r.left.is_some()).count(),
            a.split('\n').count()
        );
    }
}
