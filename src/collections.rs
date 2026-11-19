//! Ordered shelves refer to canonical drafts; membership never copies writing.
use crate::library::Draft;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Collection {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub drafts: Vec<String>,
}
impl Collection {
    pub fn new(title: &str) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            title: title.trim().into(),
            description: String::new(),
            drafts: vec![],
        }
    }
    pub fn toggle(&mut self, id: &str) {
        if self.drafts.iter().any(|v| v == id) {
            self.drafts.retain(|v| v != id);
        } else {
            self.drafts.push(id.into());
        }
    }
    pub fn move_draft(&mut self, id: &str, delta: isize) {
        if let Some(i) = self.drafts.iter().position(|v| v == id) {
            let j = i.saturating_add_signed(delta).min(self.drafts.len() - 1);
            self.drafts.swap(i, j);
        }
    }
    pub fn text(&self, drafts: &[Draft], markdown: bool) -> String {
        let mut out = if markdown {
            format!("# {}\n\n", self.title)
        } else {
            format!("{}\n\n", self.title)
        };
        if !self.description.is_empty() {
            out.push_str(&self.description);
            out.push_str("\n\n");
        }
        for id in &self.drafts {
            if let Some(d) = drafts.iter().find(|d| d.id == *id) {
                if markdown {
                    out.push_str("## ");
                }
                out.push_str(&d.title);
                out.push_str("\n\n");
                out.push_str(&d.performed_body());
                out.push_str("\n\n");
            }
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shelves_share_drafts_and_export_in_order() {
        let mut a = Draft::new("One", "POEM", "First");
        let b = Draft::new("Two", "SONG", "Second");
        let mut shelf = Collection::new("Album");
        shelf.toggle(&a.id);
        shelf.toggle(&b.id);
        shelf.move_draft(&b.id, -1);
        a.body = "Changed".into();
        let text = shelf.text(&[a.clone(), b], false);
        assert!(text.find("Second").unwrap() < text.find("Changed").unwrap());
        shelf.toggle(&a.id);
        assert_eq!(shelf.drafts.len(), 1);
        assert_eq!(a.body, "Changed");
    }
}

#[cfg(test)]
mod persistence_tests {
    use super::*;
    use crate::library::Library;
    #[test]
    fn library_migrates_and_rejects_broken_membership() {
        let d = Draft::new("Title", "POEM", "Words");
        let mut l = Library::new(vec![d.clone()]);
        let mut shelf = Collection::new("Book");
        shelf.toggle(&d.id);
        l.collections.push(shelf);
        let bytes = serde_json::to_vec(&l).unwrap();
        assert_eq!(Library::parse(&bytes).unwrap(), l);
        l.collections[0].drafts.push(d.id.clone());
        assert!(Library::parse(&serde_json::to_vec(&l).unwrap()).is_err());
        l.collections[0].drafts = vec!["missing".into()];
        assert!(Library::parse(&serde_json::to_vec(&l).unwrap()).is_err());
        let old = serde_json::json!({"schema_version":5,"drafts":[d]});
        assert!(
            Library::parse(&serde_json::to_vec(&old).unwrap())
                .unwrap()
                .collections
                .is_empty()
        );
    }
    #[test]
    fn backup_import_remaps_shelves_to_copied_drafts() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("library.json");
        let d = Draft::new("Shared", "POEM", "Words");
        let mut l = Library::new(vec![d.clone()]);
        for title in ["Book", "Set"] {
            let mut s = Collection::new(title);
            s.toggle(&d.id);
            l.collections.push(s);
        }
        crate::transfer::export(&path, crate::transfer::ExportFormat::Library, &d, &l).unwrap();
        let copy = crate::transfer::import_bundle(&path).unwrap();
        assert_ne!(copy.drafts[0].id, d.id);
        assert_ne!(copy.collections[0].id, l.collections[0].id);
        assert_eq!(copy.collections[0].drafts, vec![copy.drafts[0].id.clone()]);
        assert_eq!(copy.collections[0].drafts, copy.collections[1].drafts);
    }
}
