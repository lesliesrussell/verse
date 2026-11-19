//! Passage alternatives and conservative anchors. Audition never mutates a draft.
use serde::{Deserialize, Serialize};
use std::ops::Range;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scratch {
    pub id: String,
    pub label: String,
    pub base_body: String,
    pub base_range: Range<usize>,
    pub anchor_body: String,
    pub anchor_range: Range<usize>,
    pub text: String,
    pub ready: bool,
    pub created_at: u64,
    pub updated_at: u64,
}
pub fn valid_range(body: &str, range: &Range<usize>) -> bool {
    range.start < range.end && body.get(range.clone()).is_some()
}
impl Scratch {
    pub fn new(body: &str, range: Range<usize>, number: usize) -> Option<Self> {
        if !valid_range(body, &range) {
            return None;
        }
        let text = body[range.clone()].to_owned();
        if text.trim().is_empty() {
            return None;
        }
        let now = crate::library::now();
        Some(Self {
            id: uuid::Uuid::new_v4().to_string(),
            label: format!("Alternative {number}"),
            base_body: body.into(),
            base_range: range.clone(),
            anchor_body: body.into(),
            anchor_range: range,
            text,
            ready: false,
            created_at: now,
            updated_at: now,
        })
    }
    pub fn original(&self) -> &str {
        &self.base_body[self.base_range.clone()]
    }
    pub fn valid(&self) -> bool {
        !self.id.is_empty()
            && valid_range(&self.base_body, &self.base_range)
            && self.anchor_range.start <= self.anchor_range.end
            && self.anchor_body.get(self.anchor_range.clone()).is_some()
    }
    pub fn resolve(&self, current: &str) -> Option<Range<usize>> {
        resolve(&self.anchor_body, &self.anchor_range, current)
            .or_else(|| resolve(&self.base_body, &self.base_range, current))
    }
    pub fn preview(&self, current: &str) -> Option<(String, Range<usize>)> {
        let range = self.resolve(current)?;
        let mut body = current.to_owned();
        body.replace_range(range.clone(), &self.text);
        Some((body, range))
    }
}
fn resolve(base: &str, range: &Range<usize>, current: &str) -> Option<Range<usize>> {
    if base.get(range.clone()).is_none() {
        return None;
    }
    if base == current {
        return Some(range.clone());
    }
    let mut prefix = base
        .bytes()
        .zip(current.bytes())
        .take_while(|(a, b)| a == b)
        .count();
    while !base.is_char_boundary(prefix) || !current.is_char_boundary(prefix) {
        prefix -= 1;
    }
    let mut suffix = base[prefix..]
        .bytes()
        .rev()
        .zip(current[prefix..].bytes().rev())
        .take_while(|(a, b)| a == b)
        .count();
    while !base.is_char_boundary(base.len() - suffix)
        || !current.is_char_boundary(current.len() - suffix)
    {
        suffix -= 1;
    }
    let old_end = base.len() - suffix;
    let new_end = current.len() - suffix;
    // Only edits wholly outside the passage can move it automatically.
    if range.end <= prefix {
        return Some(range.clone());
    }
    if range.start >= old_end {
        return Some(new_end + range.start - old_end..new_end + range.end - old_end);
    }
    None
}
/// Re-anchor all alternatives for the same passage after an explicit adoption.
pub fn adopted(
    scratches: &mut [Scratch],
    before: &str,
    range: &Range<usize>,
    after: &str,
    replacement_len: usize,
) {
    let matching: Vec<_> = scratches
        .iter()
        .map(|s| s.resolve(before).as_ref() == Some(range))
        .collect();
    for (scratch, matches) in scratches.iter_mut().zip(matching) {
        if matches {
            scratch.anchor_body = after.into();
            scratch.anchor_range = range.start..range.start + replacement_len;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn anchors_rebase_outside_edits_and_reject_ambiguous_or_changed_passages() {
        let original = "First\nCafé river\nLast";
        let range = original.find("Café").unwrap()..original.find("\nLast").unwrap();
        let s = Scratch::new(original, range.clone(), 1).unwrap();
        assert_eq!(s.resolve(original), Some(range.clone()));
        assert_eq!(
            s.resolve(&format!("Intro\n{original}")),
            Some(range.start + 6..range.end + 6)
        );
        assert_eq!(
            s.resolve(&format!("{original}\nOutro")),
            Some(range.clone())
        );
        assert!(s.resolve("First\nCafé ocean\nLast").is_none());
        assert!(s.resolve("Café river\nFirst\nCafé ocean\nLast").is_none());
        assert!(Scratch::new(original, range.start + 4..range.end, 1).is_none());
    }
    #[test]
    fn auditions_are_pure_and_adoption_keeps_alternatives_reusable_after_undo() {
        let body = "A river runs.";
        let mut first = Scratch::new(body, 2..7, 1).unwrap();
        first.text = "moon".into();
        let mut second = Scratch::new(body, 2..7, 2).unwrap();
        second.text = "light".into();
        let (preview, range) = first.preview(body).unwrap();
        assert_eq!(preview, "A moon runs.");
        assert_eq!(first.original(), "river");
        let mut all = vec![first, second];
        adopted(&mut all, body, &range, &preview, 4);
        assert_eq!(all[1].preview(&preview).unwrap().0, "A light runs.");
        assert_eq!(all[1].preview(body).unwrap().0, "A light runs.");
        assert_eq!(all[0].original(), "river");
    }
    #[test]
    fn scratch_selection_validation_and_portable_round_trip() {
        assert!(Scratch::new("words", 2..2, 1).is_none());
        assert!(Scratch::new("   ", 0..3, 1).is_none());
        assert!(Scratch::new("words", 0..20, 1).is_none());
        let mut d = crate::library::Draft::new("Poem", "POEM", "Café moon");
        d.scratches.push(Scratch::new(&d.body, 0..5, 1).unwrap());
        d.scratches[0].text = "Silver".into();
        d.scratches[0].ready = true;
        let library = crate::library::Library::new(vec![d]);
        assert_eq!(
            crate::library::Library::parse(&serde_json::to_vec(&library).unwrap()).unwrap(),
            library
        );
    }
    #[test]
    fn restore_keeps_alternatives_and_rejects_corrupt_persistence() {
        let mut d = crate::library::Draft::new("Poem", "POEM", "Café river");
        d.scratches.push(Scratch::new(&d.body, 6..11, 1).unwrap());
        d.checkpoint("Original");
        let version = d.history.last().unwrap().id.clone();
        d.update("Poem".into(), "Café ocean".into());
        d.restore(&version).unwrap();
        assert_eq!(d.scratches.len(), 1);
        assert_eq!(d.scratches[0].resolve(&d.body), Some(6..11));
        let mut lib = crate::library::Library::new(vec![d]);
        lib.drafts[0].scratches[0].anchor_range = 1..999;
        assert!(crate::library::Library::parse(&serde_json::to_vec(&lib).unwrap()).is_err());
        lib.drafts[0].scratches[0].anchor_range = 6..11;
        let duplicate = lib.drafts[0].scratches[0].clone();
        lib.drafts[0].scratches.push(duplicate);
        assert!(crate::library::Library::parse(&serde_json::to_vec(&lib).unwrap()).is_err());
    }
}
