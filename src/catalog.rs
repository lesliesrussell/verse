//! Library views retain the original draft identities and never reorder stored drafts.
use crate::library::Draft;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scope {
    #[default]
    All,
    Songs,
    Poems,
    Favorites,
    Archive,
}
impl Scope {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All drafts",
            Self::Songs => "Songs",
            Self::Poems => "Poems",
            Self::Favorites => "Favorites",
            Self::Archive => "Archive",
        }
    }
    pub fn accepts(self, d: &Draft) -> bool {
        if self == Self::Archive {
            return d.archived;
        }
        !d.archived
            && match self {
                Self::Songs => d.kind == "SONG",
                Self::Poems => d.kind == "POEM",
                Self::Favorites => d.favorite,
                _ => true,
            }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    #[default]
    Recent,
    Title,
}
impl Sort {
    pub fn label(self) -> &'static str {
        match self {
            Self::Recent => "Recent first",
            Self::Title => "Title A–Z",
        }
    }
}
pub fn tags(input: &str) -> Vec<String> {
    let mut tags = vec![];
    let mut keys = std::collections::HashSet::new();
    for tag in input.split(',') {
        let tag = tag.split_whitespace().collect::<Vec<_>>().join(" ");
        if !tag.is_empty() && keys.insert(tag.to_lowercase()) {
            tags.push(tag);
        }
    }
    tags
}
pub fn visible(
    drafts: &[Draft],
    scope: Scope,
    query: &str,
    tag: Option<&str>,
    sort: Sort,
) -> Vec<usize> {
    let terms: Vec<_> = query
        .to_lowercase()
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    let tag = tag.map(str::to_lowercase);
    let mut indices: Vec<_> = drafts
        .iter()
        .enumerate()
        .filter(|(_, d)| {
            if !scope.accepts(d) {
                return false;
            }
            if tag
                .as_ref()
                .is_some_and(|tag| !d.tags.iter().any(|t| t.to_lowercase() == *tag))
            {
                return false;
            }
            if terms.is_empty() {
                return true;
            }
            let text = format!("{}\n{}\n{}", d.title, d.body, d.tags.join(" ")).to_lowercase();
            terms.iter().all(|term| text.contains(term))
        })
        .map(|(i, _)| i)
        .collect();
    match sort {
        Sort::Recent => indices.sort_by_key(|&i| (std::cmp::Reverse(drafts[i].updated_at), i)),
        Sort::Title => indices.sort_by_cached_key(|&i| (drafts[i].title.to_lowercase(), i)),
    }
    indices
}
pub fn tag_counts(drafts: &[Draft], scope: Scope) -> Vec<(String, usize)> {
    let mut counts: BTreeMap<String, (String, usize)> = BTreeMap::new();
    for draft in drafts.iter().filter(|d| scope.accepts(d)) {
        let mut seen = std::collections::HashSet::new();
        for tag in &draft.tags {
            let key = tag.to_lowercase();
            if !seen.insert(key.clone()) {
                continue;
            }
            let entry = counts.entry(key).or_insert_with(|| (tag.clone(), 0));
            entry.1 += 1;
        }
    }
    counts.into_values().collect()
}
/// Move within the displayed order, clamping at either end. Stored drafts stay put.
pub fn step(visible: &[usize], current: Option<usize>, direction: isize) -> Option<usize> {
    if visible.is_empty() {
        return None;
    }
    let Some(position) = current.and_then(|i| visible.iter().position(|&v| v == i)) else {
        return visible.first().copied();
    };
    let next = position
        .saturating_add_signed(direction)
        .min(visible.len() - 1);
    Some(visible[next])
}

#[cfg(test)]
mod tests {
    use super::{Scope, Sort, tag_counts, tags, visible};
    use crate::library::{Draft, Library};
    fn drafts() -> Vec<Draft> {
        let mut song = Draft::new("Night river", "SONG", "Silver rain");
        song.tags = tags("Album one, Nature");
        song.updated_at = 10;
        let mut poem = Draft::new("Café windows", "POEM", "A home in the snow");
        poem.favorite = true;
        poem.tags = tags("nature, fragments");
        poem.updated_at = 20;
        let mut old = Draft::new("Earlier chorus", "SONG", "Silver moon");
        old.archived = true;
        old.favorite = true;
        old.tags = tags("Album one");
        old.updated_at = 30;
        vec![song, poem, old]
    }
    #[test]
    fn keyboard_navigation_preserves_filtered_order_and_clamps_boundaries() {
        let order = [7, 2, 9];
        assert_eq!(super::step(&order, Some(7), 1), Some(2));
        assert_eq!(super::step(&order, Some(9), -1), Some(2));
        assert_eq!(super::step(&order, Some(7), -1), Some(7));
        assert_eq!(super::step(&order, Some(9), 1), Some(9));
        assert_eq!(super::step(&order, Some(5), 1), Some(7));
        assert_eq!(super::step(&[], None, 1), None);
    }
    #[test]
    fn searches_titles_body_and_tags_with_all_terms_and_unicode_case() {
        let d = drafts();
        assert_eq!(
            visible(&d, Scope::All, "CAFÉ snow", None, Sort::Recent),
            vec![1]
        );
        assert_eq!(
            visible(&d, Scope::All, "silver album", None, Sort::Recent),
            vec![0]
        );
        assert!(visible(&d, Scope::All, "no match", None, Sort::Recent).is_empty());
    }
    #[test]
    fn archive_is_separate_and_restoration_preserves_history_and_identity() {
        let mut d = drafts();
        assert_eq!(visible(&d, Scope::Archive, "", None, Sort::Recent), vec![2]);
        assert_eq!(
            visible(&d, Scope::Favorites, "", None, Sort::Recent),
            vec![1]
        );
        d[0].checkpoint("Keep");
        let original = d[0].clone();
        d[0].archived = true;
        let saved = serde_json::to_vec(&Library::new(d)).unwrap();
        let mut reopened = Library::parse(&saved).unwrap();
        assert!(reopened.drafts[0].archived);
        assert_eq!(
            visible(&reopened.drafts, Scope::All, "", None, Sort::Recent),
            vec![1]
        );
        reopened.drafts[0].archived = false;
        let restored = Library::parse(&serde_json::to_vec(&reopened).unwrap()).unwrap();
        assert_eq!(restored.drafts[0], original);
    }
    #[test]
    fn composes_type_tag_search_and_sort_without_mutating_storage_order() {
        let d = drafts();
        let original = d.clone();
        assert_eq!(
            visible(&d, Scope::Songs, "", Some("NATURE"), Sort::Title),
            vec![0]
        );
        assert_eq!(visible(&d, Scope::All, "", None, Sort::Recent), vec![1, 0]);
        assert_eq!(visible(&d, Scope::All, "", None, Sort::Title), vec![1, 0]);
        assert_eq!(d, original);
    }
    #[test]
    fn normalizes_tag_spacing_deduplicates_case_and_counts_per_draft() {
        assert_eq!(
            tags("  Album   one, Nature, nature, , Réfrain,réfrain"),
            vec!["Album one", "Nature", "Réfrain"]
        );
        let counts = tag_counts(&drafts(), Scope::All);
        assert_eq!(
            counts
                .iter()
                .find(|(t, _)| t.to_lowercase() == "nature")
                .unwrap()
                .1,
            2
        );
        assert_eq!(
            tag_counts(&drafts(), Scope::Archive),
            vec![("Album one".into(), 1)]
        );
    }
    #[test]
    fn organization_metadata_round_trips_and_legacy_defaults_are_safe() {
        let d = drafts();
        let l = Library::new(d.clone());
        assert_eq!(
            Library::parse(&serde_json::to_vec(&l).unwrap())
                .unwrap()
                .drafts,
            d
        );
        let old = Library::parse(br#"{"drafts":[{"title":"Old","kind":"POEM","body":"words"}]}"#)
            .unwrap();
        let old = &old.drafts[0];
        assert!(!old.archived);
        assert!(!old.favorite);
        assert!(old.tags.is_empty());
        assert_eq!(old.updated_at, 0);
    }
}
