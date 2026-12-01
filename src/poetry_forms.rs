//! Optional form templates. Observations describe departures without grading poems.
//! References: https://poets.org/glossary/{sonnet,villanelle,sestina}
use crate::{
    manuscript,
    poetics::{Form, Poetics},
    words::{Dictionary, Document},
};
#[derive(Debug)]
pub struct Custom {
    pub counts: Vec<usize>,
    pub stanzas: Vec<usize>,
    pub rhyme: Vec<char>,
}
pub fn custom(counts: &str, rhyme: &str) -> Result<Custom, String> {
    if counts.len() > 1024 || rhyme.len() > 256 {
        return Err("Keep the custom form to 100 lines.".into());
    }
    let mut values = vec![];
    let mut stanzas = vec![];
    for stanza in counts.split('/') {
        let mut n = 0;
        for value in stanza.split_whitespace() {
            let count = value
                .parse::<usize>()
                .ok()
                .filter(|v| (1..=40).contains(v))
                .ok_or("Use syllable counts from 1 to 40, with / between stanzas.")?;
            values.push(count);
            n += 1;
        }
        if n == 0 {
            return Err("Each stanza needs at least one count.".into());
        }
        stanzas.push(n);
    }
    if values.len() > 100 {
        return Err("Keep the custom form to 100 lines.".into());
    }
    let letters: Vec<_> = rhyme
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '/')
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if !letters.is_empty()
        && (letters.len() != values.len() || !letters.iter().all(char::is_ascii_uppercase))
    {
        return Err("Use one rhyme letter per line, or leave rhyme blank.".into());
    }
    Ok(Custom {
        counts: values,
        stanzas,
        rhyme: letters,
    })
}
#[derive(Debug)]
pub struct Check {
    pub row: Option<usize>,
    pub label: String,
    pub detail: String,
    pub aligned: Option<bool>,
}
#[derive(Debug)]
pub struct Report {
    pub summary: String,
    pub checks: Vec<Check>,
}
fn stanza_lengths(body: &str) -> Vec<usize> {
    let mut result = vec![];
    let mut n = 0;
    for line in manuscript::lines(body) {
        if line.kind == manuscript::LineType::Lyric && line.text.chars().any(char::is_alphabetic) {
            n += 1;
        } else if n > 0 {
            result.push(n);
            n = 0;
        }
    }
    if n > 0 {
        result.push(n);
    }
    result
}
fn normalized(text: &str) -> String {
    use unicode_segmentation::UnicodeSegmentation;
    text.unicode_words()
        .map(crate::words::normalize)
        .collect::<Vec<_>>()
        .join(" ")
}
// verse-yxr
/// The Petrarchan sestet is CDECDE or CDCDCD: choose CDCDCD when line 11
/// already rhymes with line 9, otherwise CDECDE.
fn petrarchan_sestet(
    dict: &Dictionary,
    body: &str,
    analysis: &Document,
    p: &Poetics,
) -> &'static str {
    let gutter = dict.gutter_with_readings(body, analysis, &p.readings);
    let scheme = |i: usize| {
        let row = analysis.lines.get(i)?.number - 1;
        gutter
            .get(row)?
            .as_ref()
            .map(|g| g.scheme.clone())
            .filter(|s| s != "—")
    };
    match (scheme(8), scheme(10)) {
        (Some(a), Some(b)) if a == b => "CDCDCD",
        _ => "CDECDE",
    }
}
// verse-pi1
/// End-words match when equal or when they share a stem of at least three
/// letters and differ only by a short ending (sun/suns, love/loving).
fn same_word(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let stem = a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count();
    stem >= 3 && a.chars().count() - stem <= 3 && b.chars().count() - stem <= 3
}
/// Contemporary villanelles often vary refrains: a line still echoes its
/// source when it ends on the same word or keeps at least half its words.
fn refrain_echoes(line: &str, source: &str) -> bool {
    let words = |s: &str| -> Vec<String> { s.split_whitespace().map(str::to_string).collect() };
    let (a, b) = (words(line), words(source));
    if a.is_empty() || b.is_empty() {
        return false;
    }
    if a.last().zip(b.last()).is_some_and(|(x, y)| same_word(x, y)) {
        return true;
    }
    let shared = a.iter().filter(|w| b.contains(w)).count();
    shared * 2 >= a.len().max(b.len())
}
pub fn report(dict: &Dictionary, body: &str, analysis: &Document, p: &Poetics) -> Report {
    let parsed = custom(&p.custom_counts, &p.custom_rhyme).unwrap_or(Custom {
        counts: vec![],
        stanzas: vec![],
        rhyme: vec![],
    });
    let (counts, stanzas, scheme, total, description) = match p.form {
        Form::Free => (
            vec![],
            vec![],
            vec![],
            0,
            "Free form · follow the rhythm of your words.",
        ),
        Form::Haiku => (
            vec![5, 7, 5],
            vec![3],
            vec![],
            3,
            "5 / 7 / 5 syllable practice · one possible English-language exercise.",
        ),
        Form::Sonnet => (
            vec![10; 14],
            vec![4, 4, 4, 2],
            "ABABCDCDEFEFGG".chars().collect(),
            14,
            "English sonnet template · three quatrains and a couplet.",
        ),
        // verse-yxr
        Form::Petrarchan => {
            let sestet = petrarchan_sestet(dict, body, analysis, p);
            (
                vec![10; 14],
                vec![8, 6],
                format!("ABBAABBA{sestet}").chars().collect(),
                14,
                if sestet == "CDCDCD" {
                    "Petrarchan sonnet template · octave ABBAABBA, sestet CDCDCD · the turn falls after line 8."
                } else {
                    "Petrarchan sonnet template · octave ABBAABBA, sestet CDECDE (CDCDCD also fits) · the turn falls after line 8."
                },
            )
        }
        Form::Spenserian => (
            vec![10; 14],
            vec![4, 4, 4, 2],
            "ABABBCBCCDCDEE".chars().collect(),
            14,
            "Spenserian sonnet template · interlocked quatrains and a couplet.",
        ),
        Form::Villanelle => (
            vec![],
            vec![3, 3, 3, 3, 3, 4],
            "ABAABAABAABAABAABAA".chars().collect(),
            19,
            "Villanelle template · alternating refrains · two rhyme sounds · no prescribed meter.",
        ),
        Form::Sestina => (
            vec![],
            vec![6, 6, 6, 6, 6, 6, 3],
            vec![],
            39,
            "Sestina template · six rotating end-words, then a three-line envoi.",
        ),
        Form::Custom => {
            let total = parsed.counts.len();
            (
                parsed.counts,
                parsed.stanzas,
                parsed.rhyme,
                total,
                "Your custom syllable and rhyme template.",
            )
        }
    };
    let lines = manuscript::lines(body);
    let mut checks = vec![];
    let row_at = |i: usize| analysis.lines.get(i).map(|l| l.number - 1);
    if total > 0 {
        checks.push(Check {
            row: None,
            label: "Line count".into(),
            detail: format!("{} written · template {total}", analysis.lines.len()),
            aligned: Some(analysis.lines.len() == total),
        });
        let actual = stanza_lengths(body);
        checks.push(Check {
            row: None,
            label: "Stanza lengths".into(),
            detail: format!(
                "{} · template {}",
                actual
                    .iter()
                    .map(usize::to_string)
                    .collect::<Vec<_>>()
                    .join(" / "),
                stanzas
                    .iter()
                    .map(usize::to_string)
                    .collect::<Vec<_>>()
                    .join(" / ")
            ),
            aligned: Some(actual == stanzas),
        });
    }
    // verse-8x3
    // The turn is a note, never graded: `aligned: None` renders as a neutral "…".
    let turns: &[(usize, &str, &str)] = match p.form {
        Form::Petrarchan => &[(
            8,
            "Turn · after line 8",
            "The volta: octave poses, sestet answers or shifts.",
        )],
        Form::Sonnet => &[
            (
                8,
                "Turn · near line 9",
                "Many English sonnets shift here, after the second quatrain.",
            ),
            (
                12,
                "Turn · couplet",
                "The couplet often carries the conclusion.",
            ),
        ],
        Form::Spenserian => &[
            (
                8,
                "Turn · near line 9",
                "A shift often arrives with the third quatrain.",
            ),
            (
                12,
                "Turn · couplet",
                "The couplet often carries the conclusion.",
            ),
        ],
        _ => &[],
    };
    for (i, label, detail) in turns {
        checks.push(Check {
            row: row_at(*i),
            label: (*label).into(),
            detail: (*detail).into(),
            aligned: None,
        });
    }
    for (i, target) in counts.iter().enumerate() {
        let line = analysis.lines.get(i);
        checks.push(Check {
            row: row_at(i),
            label: format!("Line {} · syllables", i + 1),
            detail: line
                .map(|l| format!("{} · aim {target}", l.count()))
                .unwrap_or_else(|| format!("Not written · aim {target}")),
            aligned: line.map(|l| l.min <= *target && *target <= l.max),
        });
    }
    if !scheme.is_empty() {
        let gutter = dict.gutter_with_readings(body, analysis, &p.readings);
        let mut first = std::collections::HashMap::new();
        let mut sounds_seen = std::collections::HashSet::new();
        for (i, letter) in scheme.iter().enumerate() {
            let reference = *first.entry(*letter).or_insert(i);
            let current = row_at(i)
                .and_then(|r| gutter.get(r)?.as_ref())
                .map(|g| g.scheme.as_str());
            let expected = row_at(reference)
                .and_then(|r| gutter.get(r)?.as_ref())
                .map(|g| g.scheme.as_str());
            let known = current.is_some_and(|v| v != "—") && expected.is_some_and(|v| v != "—");
            checks.push(Check {
                row: row_at(i),
                label: format!("Line {} · rhyme {letter}", i + 1),
                detail: if reference == i {
                    "First line of this rhyme group".into()
                } else {
                    format!("Explore the end sound with line {}", reference + 1)
                },
                aligned: known.then(|| {
                    if reference == i {
                        sounds_seen.insert(current.unwrap())
                    } else {
                        current == expected
                    }
                }),
            });
        }
    }
    if p.form == Form::Villanelle {
        for (i, source) in [(5, 0), (8, 2), (11, 0), (14, 2), (17, 0), (18, 2)] {
            let at = row_at(i);
            let base = row_at(source);
            // verse-pi1
            let texts = at
                .zip(base)
                .map(|(a, b)| (normalized(lines[a].text), normalized(lines[b].text)));
            let exact = texts.as_ref().map(|(a, b)| a == b);
            let varied = texts
                .as_ref()
                .is_some_and(|(a, b)| a != b && refrain_echoes(a, b));
            checks.push(Check {
                row: at,
                label: format!("Line {} · refrain", i + 1),
                detail: if varied {
                    format!("Varied refrain · still echoes line {}", source + 1)
                } else {
                    format!("Return to the words of line {}", source + 1)
                },
                aligned: exact.map(|e| e || varied),
            });
        }
    }
    if p.form == Form::Sestina {
        let endings: Vec<_> = analysis
            .lines
            .iter()
            .map(|l| {
                crate::poetics::tokens(dict, body, lines[l.number - 1].range.clone(), &p.readings)
                    .last()
                    .map(|t| crate::words::normalize(&t.word))
            })
            .collect();
        let order = [
            [0, 1, 2, 3, 4, 5],
            [5, 0, 4, 1, 3, 2],
            [2, 5, 3, 0, 1, 4],
            [4, 2, 1, 5, 0, 3],
            [3, 4, 0, 2, 5, 1],
            [1, 3, 5, 4, 2, 0],
        ];
        for (stanza, rotation) in order.iter().enumerate().skip(1) {
            for (slot, &source) in rotation.iter().enumerate() {
                let i = stanza * 6 + slot;
                let word = endings.get(source).and_then(Option::as_ref);
                checks.push(Check {
                    row: row_at(i),
                    label: format!("Line {} · end-word", i + 1),
                    detail: word
                        .map(|w| format!("Return to “{w}”"))
                        .unwrap_or_else(|| format!("Choose end-word {} in stanza 1", source + 1)),
                    // verse-pi1
                    aligned: word
                        .zip(endings.get(i).and_then(Option::as_ref))
                        .map(|(a, b)| same_word(a, b)),
                });
            }
        }
        let envoi = analysis
            .lines
            .iter()
            .skip(36)
            .take(3)
            .map(|l| normalized(lines[l.number - 1].text))
            .collect::<Vec<_>>()
            .join(" ");
        let present: std::collections::HashSet<_> = envoi.split_whitespace().collect();
        let baseline: Vec<_> = endings.iter().take(6).filter_map(Option::as_ref).collect();
        checks.push(Check{row:row_at(36),label:"Envoi · all six words".into(),detail:"Bring all six original end-words into the final three lines; E / C / A or A / C / E at the ends.".into(),aligned:(baseline.len()==6&&analysis.lines.len()>=39).then(||baseline.iter().all(|w|present.iter().any(|p|same_word(w,p))))}); // verse-pi1
        let actual: Vec<_> = endings
            .iter()
            .skip(36)
            .take(3)
            .filter_map(Option::as_ref)
            .collect();
        let ace: Vec<_> = [0, 2, 4]
            .into_iter()
            .filter_map(|n| endings.get(n).and_then(Option::as_ref))
            .collect();
        let eca: Vec<_> = [4, 2, 0]
            .into_iter()
            .filter_map(|n| endings.get(n).and_then(Option::as_ref))
            .collect();
        checks.push(Check {
            row: row_at(36),
            label: "Envoi · ending order".into(),
            detail: "Use A / C / E or E / C / A, once each.".into(),
            // verse-pi1
            aligned: (actual.len() == 3 && ace.len() == 3).then(|| {
                let matches =
                    |order: &[&String]| actual.iter().zip(order).all(|(a, b)| same_word(a, b));
                matches(&ace) || matches(&eca)
            }),
        });
        for (slot, allowed) in [vec![0, 4], vec![2], vec![0, 4]].into_iter().enumerate() {
            let i = 36 + slot;
            let word = endings.get(i).and_then(Option::as_ref);
            checks.push(Check {
                row: row_at(i),
                label: format!("Line {} · envoi ending", i + 1),
                detail: if slot == 1 {
                    "End with original word C".into()
                } else {
                    "End with original word A or E (use each once)".into()
                },
                // verse-pi1
                aligned: word.map(|w| {
                    allowed.iter().any(|&n| {
                        endings
                            .get(n)
                            .and_then(Option::as_ref)
                            .is_some_and(|o| same_word(o, w))
                    })
                }),
            });
        }
    }
    Report {
        summary: description.into(),
        checks,
    }
}
#[cfg(test)]
mod tests {
    use super::{custom, report};
    use crate::{
        poetics::{Form, Poetics},
        words::dictionary,
    };
    #[test]
    fn custom_forms_validate_stanza_counts_and_rhyme_length() {
        let c = custom("8 6 / 8 6", "ABAB").unwrap();
        assert_eq!(c.stanzas, vec![2, 2]);
        assert_eq!(c.counts, vec![8, 6, 8, 6]);
        for (a, b) in [
            ("0 7", "AA"),
            ("8 / / 6", "AA"),
            ("8 6", "ABC"),
            ("41", "A"),
            ("8", "1"),
        ] {
            assert!(custom(a, b).is_err());
        }
    }
    #[test]
    fn villanelle_refrains_keep_editor_rows_and_allow_unwritten_lines() {
        let p = Poetics {
            form: Form::Villanelle,
            ..Poetics::default()
        };
        let body = "[Poem]\nOne light\nThe moon\nThe night\n\nA light\nA moon\nOne light";
        let a = dictionary().analyze(body);
        let r = report(dictionary(), body, &a, &p);
        let check = r
            .checks
            .iter()
            .find(|c| c.label == "Line 6 · refrain")
            .unwrap();
        assert_eq!(check.row, Some(7));
        assert_eq!(check.aligned, Some(true));
        assert!(r.checks.iter().any(|c| c.row.is_none()));
    }
    // verse-pi1
    #[test]
    fn varied_villanelle_refrains_are_not_flagged_but_unrelated_lines_are() {
        let p = Poetics {
            form: Form::Villanelle,
            ..Poetics::default()
        };
        let refrain = |last: &str| {
            let body = format!("[Poem]\nOne light\nThe moon\nThe night\n\nA light\nA moon\n{last}");
            let a = dictionary().analyze(&body);
            report(dictionary(), &body, &a, &p)
                .checks
                .into_iter()
                .find(|c| c.label == "Line 6 · refrain")
                .unwrap()
        };
        assert_eq!(refrain("One light").aligned, Some(true));
        let varied = refrain("One last light");
        assert_eq!(varied.aligned, Some(true));
        assert!(varied.detail.starts_with("Varied refrain"));
        assert_eq!(refrain("Something else entirely").aligned, Some(false));
    }
    // verse-8x3
    #[test]
    fn sonnet_turns_are_neutral_notes_at_the_right_lines() {
        let body = "red\nmoon\ntree\ndog\npie\nsun\ncat\nowl\nfish\nbear\nwolf\nhen\ngoat\npig";
        let a = dictionary().analyze(body);
        let mut p = Poetics::default();
        for (form, labels) in [
            (Form::Petrarchan, vec!["Turn · after line 8"]),
            (Form::Sonnet, vec!["Turn · near line 9", "Turn · couplet"]),
            (
                Form::Spenserian,
                vec!["Turn · near line 9", "Turn · couplet"],
            ),
        ] {
            p.form = form;
            let turns: Vec<_> = report(dictionary(), body, &a, &p)
                .checks
                .into_iter()
                .filter(|c| c.label.starts_with("Turn"))
                .collect();
            assert_eq!(
                turns.iter().map(|c| c.label.as_str()).collect::<Vec<_>>(),
                labels
            );
            assert!(turns.iter().all(|c| c.aligned.is_none()));
        }
        assert_eq!(
            report(dictionary(), body, &a, &p)
                .checks
                .iter()
                .find(|c| c.label == "Turn · near line 9")
                .unwrap()
                .row,
            Some(8)
        );
        p.form = Form::Villanelle;
        assert!(
            !report(dictionary(), body, &a, &p)
                .checks
                .iter()
                .any(|c| c.label.starts_with("Turn"))
        );
    }
    // verse-yxr
    #[test]
    fn sonnet_variants_use_their_own_rhyme_schemes() {
        let mut p = Poetics::default();
        let body = "red\nmoon\ntree\ndog\npie\nsun\ncat\nowl\nfish\nbear\nwolf\nhen\ngoat\npig";
        let a = dictionary().analyze(body);
        let rhymes = |p: &Poetics| -> String {
            report(dictionary(), body, &a, p)
                .checks
                .iter()
                .filter(|c| c.label.contains("· rhyme "))
                .filter_map(|c| c.label.chars().last())
                .collect()
        };
        p.form = Form::Spenserian;
        assert_eq!(rhymes(&p), "ABABBCBCCDCDEE");
        p.form = Form::Petrarchan;
        assert_eq!(rhymes(&p), "ABBAABBACDECDE");
        let r = report(dictionary(), body, &a, &p);
        assert!(
            r.checks
                .iter()
                .any(|c| c.label == "Stanza lengths" && c.detail.ends_with("template 8 / 6"))
        );
    }
    #[test]
    fn petrarchan_sestet_follows_a_cdcdcd_draft() {
        let p = Poetics {
            form: Form::Petrarchan,
            ..Poetics::default()
        };
        let mut lines = vec!["x"; 8];
        lines.extend(["light", "moon", "night", "June", "bright", "tune"]);
        let body = lines.join("\n");
        let a = dictionary().analyze(&body);
        assert!(
            report(dictionary(), &body, &a, &p)
                .summary
                .contains("CDCDCD")
        );
    }
    // verse-pi1
    #[test]
    fn sestina_end_words_tolerate_short_inflections() {
        assert!(super::same_word("sun", "suns"));
        assert!(super::same_word("love", "loving"));
        assert!(!super::same_word("sun", "moon"));
        assert!(!super::same_word("cat", "car"));
    }
    #[test]
    fn sestina_rotation_and_envoi_are_checked_without_inventing_meter() {
        let words = ["one", "two", "three", "four", "five", "six"];
        let order = [
            [0, 1, 2, 3, 4, 5],
            [5, 0, 4, 1, 3, 2],
            [2, 5, 3, 0, 1, 4],
            [4, 2, 1, 5, 0, 3],
            [3, 4, 0, 2, 5, 1],
            [1, 3, 5, 4, 2, 0],
        ];
        let mut stanzas: Vec<_> = order
            .iter()
            .map(|s| {
                s.iter()
                    .map(|&i| format!("word {}", words[i]))
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .collect();
        stanzas.push("two five\nfour three\nsix one".into());
        let body = stanzas.join("\n\n");
        let p = Poetics {
            form: Form::Sestina,
            ..Poetics::default()
        };
        let a = dictionary().analyze(&body);
        let r = report(dictionary(), &body, &a, &p);
        assert!(r.checks.iter().all(|c| c.aligned != Some(false)));
        assert!(!r.checks.iter().any(|c| c.label.contains("syllables")));
    }
    #[test]
    fn custom_distinct_rhyme_letters_notice_a_shared_sound() {
        let mut p = Poetics {
            form: Form::Custom,
            custom_counts: "1 1".into(),
            custom_rhyme: "AB".into(),
            ..Poetics::default()
        };
        let body = "light\nnight";
        let a = dictionary().analyze(body);
        let r = report(dictionary(), body, &a, &p);
        assert_eq!(
            r.checks
                .iter()
                .find(|c| c.label == "Line 2 · rhyme B")
                .unwrap()
                .aligned,
            Some(false)
        );
        p.custom_rhyme = "AA".into();
        let r = report(dictionary(), body, &a, &p);
        assert_eq!(
            r.checks
                .iter()
                .find(|c| c.label == "Line 2 · rhyme A")
                .unwrap()
                .aligned,
            Some(true)
        );
    }
}
