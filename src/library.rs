//! Versioned drafts and durable, single-writer local storage.
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use tempfile::NamedTempFile;
use uuid::Uuid;

const SCHEMA_VERSION: u32 = 7;
fn schema_version() -> u32 {
    1
}
fn id() -> String {
    Uuid::new_v4().to_string()
}
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Snapshot {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub body: String,
    #[serde(default)]
    pub poetics: crate::poetics::Poetics,
    #[serde(default)]
    pub directions: Vec<crate::performance::Direction>,
    #[serde(default)]
    pub chords: Vec<crate::chord_layer::ChordAnchor>,
    #[serde(default)]
    pub keys: Vec<crate::song_metadata::KeyChange>,
    pub saved_at: u64,
    pub label: String,
    #[serde(default)]
    pub automatic: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Draft {
    #[serde(default = "id")]
    pub id: String,
    pub title: String,
    pub kind: String,
    pub body: String,
    #[serde(default)]
    pub poetics: crate::poetics::Poetics,
    #[serde(default)]
    pub directions: Vec<crate::performance::Direction>,
    #[serde(default)]
    pub scratches: Vec<crate::scratches::Scratch>,
    #[serde(default)]
    pub chords: Vec<crate::chord_layer::ChordAnchor>,
    #[serde(default)]
    pub keys: Vec<crate::song_metadata::KeyChange>,
    #[serde(default)]
    pub history: Vec<Snapshot>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub archived: bool,
    #[serde(default)]
    pub updated_at: u64,
}
impl Draft {
    pub fn new(title: impl Into<String>, kind: impl Into<String>, body: impl Into<String>) -> Self {
        let mut draft = Self {
            id: id(),
            title: title.into(),
            kind: kind.into(),
            body: body.into(),
            poetics: Default::default(),
            directions: vec![],
            scratches: vec![],
            chords: vec![],
            keys: vec![],
            history: vec![],
            tags: vec![],
            favorite: false,
            archived: false,
            updated_at: now(),
        };
        draft.migrate_chords();
        draft.migrate_performance();
        draft
    }
    pub fn migrate_chords(&mut self) {
        if self.kind == "SONG" {
            let decoded = crate::chord_layer::decode(&self.body);
            if decoded.body != self.body {
                let mut existing = self.chords.clone();
                for chord in &mut existing {
                    chord.offset = decoded.map_cursor(chord.offset);
                }
                for key in &mut self.keys {
                    key.offset = decoded.map_cursor(key.offset);
                }
                existing.extend(decoded.chords);
                self.body = decoded.body;
                self.chords = existing;
            }
        }
        if self.kind == "SONG" {
            migrate_keys(&mut self.body, &mut self.chords, &mut self.keys);
        }
        for version in &mut self.history {
            if version.kind == "SONG" {
                let decoded = crate::chord_layer::decode(&version.body);
                if decoded.body != version.body {
                    for chord in &mut version.chords {
                        chord.offset = decoded.map_cursor(chord.offset);
                    }
                    for key in &mut version.keys {
                        key.offset = decoded.map_cursor(key.offset);
                    }
                    version.chords.extend(decoded.chords);
                    version.body = decoded.body;
                }
                migrate_keys(&mut version.body, &mut version.chords, &mut version.keys);
            }
        }
    }
    pub fn performed_body(&self) -> String {
        crate::performance::encode(&self.body, &self.directions)
    }
    pub fn migrate_performance(&mut self) {
        migrate_performance(
            &mut self.body,
            &mut self.directions,
            &mut self.chords,
            &mut self.keys,
            &mut self.poetics,
        );
        for v in &mut self.history {
            migrate_performance(
                &mut v.body,
                &mut v.directions,
                &mut v.chords,
                &mut v.keys,
                &mut v.poetics,
            );
        }
    }
    pub fn update(&mut self, title: String, body: String) -> bool {
        self.update_at(title, body, now())
    }
    fn update_at(&mut self, title: String, body: String, at: u64) -> bool {
        if self.title == title && self.body == body {
            return false;
        }
        if self.history.is_empty() {
            self.checkpoint_at("First version", false, at);
        } else if at.saturating_sub(self.history.last().unwrap().saved_at) >= 300 {
            self.checkpoint_at("Writing session", true, at);
        }
        self.directions = crate::performance::rebase(&self.directions, &self.body, &body);
        self.chords = crate::chord_layer::rebase(&self.chords, &self.body, &body);
        self.keys = crate::song_metadata::rebase(&self.keys, &self.body, &body);
        self.poetics.readings = crate::poetics::rebase(&self.poetics.readings, &self.body, &body);
        self.title = title;
        self.body = body;
        self.updated_at = at;
        true
    }
    pub fn checkpoint(&mut self, label: &str) -> bool {
        self.checkpoint_at(label, false, now())
    }
    fn checkpoint_at(&mut self, label: &str, automatic: bool, at: u64) -> bool {
        if self.history.last().is_some_and(|v| {
            v.title == self.title
                && v.kind == self.kind
                && v.body == self.body
                && v.chords == self.chords
                && v.keys == self.keys
                && v.directions == self.directions
                && v.poetics == self.poetics
        }) {
            return false;
        }
        self.history.push(Snapshot {
            id: id(),
            title: self.title.clone(),
            kind: self.kind.clone(),
            body: self.body.clone(),
            poetics: self.poetics.clone(),
            directions: self.directions.clone(),
            chords: self.chords.clone(),
            keys: self.keys.clone(),
            saved_at: at,
            label: label.into(),
            automatic,
        });
        // Deliberate checkpoints and the first version are never pruned.
        let mut automatic_count = self.history.iter().filter(|v| v.automatic).count();
        self.history.retain(|v| {
            if v.automatic && automatic_count > 50 {
                automatic_count -= 1;
                false
            } else {
                true
            }
        });
        true
    }
    pub fn restore(&mut self, snapshot_id: &str) -> Result<bool> {
        let v = self
            .history
            .iter()
            .find(|v| v.id == snapshot_id)
            .cloned()
            .context("That version is no longer available")?;
        if self.title == v.title
            && self.kind == v.kind
            && self.body == v.body
            && self.chords == v.chords
            && self.keys == v.keys
            && self.directions == v.directions
            && self.poetics == v.poetics
        {
            return Ok(false);
        }
        self.checkpoint("Before restore");
        self.title = v.title;
        self.kind = v.kind;
        self.body = v.body;
        self.chords = v.chords;
        self.keys = v.keys;
        self.poetics = v.poetics;
        self.directions = v.directions;
        self.updated_at = now();
        Ok(true)
    }
}
fn migrate_performance(
    body: &mut String,
    notes: &mut Vec<crate::performance::Direction>,
    chords: &mut Vec<crate::chord_layer::ChordAnchor>,
    keys: &mut Vec<crate::song_metadata::KeyChange>,
    poetics: &mut crate::poetics::Poetics,
) {
    let d = crate::performance::decode(body);
    if d.body == *body {
        return;
    }
    for n in notes.iter_mut() {
        n.offset = d.map(n.offset);
    }
    for n in chords.iter_mut() {
        n.offset = d.map(n.offset);
    }
    for n in keys.iter_mut() {
        n.offset = d.map(n.offset);
    }
    for n in poetics.readings.iter_mut() {
        n.offset = d.map(n.offset);
    }
    notes.extend(d.directions.clone());
    *body = d.body;
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Library {
    #[serde(default = "schema_version")]
    pub schema_version: u32,
    #[serde(default)]
    pub preferences: crate::preferences::Preferences,
    pub drafts: Vec<Draft>,
    #[serde(default)]
    pub collections: Vec<crate::collections::Collection>,
}
impl Library {
    pub fn new(drafts: Vec<Draft>) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            preferences: Default::default(),
            drafts,
            collections: vec![],
        }
    }
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let mut library: Self =
            serde_json::from_slice(bytes).context("This is not a readable Verse library")?;
        if library.schema_version == 0 || library.schema_version > SCHEMA_VERSION {
            bail!(
                "This library needs a different version of Verse (format {})",
                library.schema_version
            );
        }
        library.schema_version = SCHEMA_VERSION;
        library.preferences.normalize();
        for draft in &mut library.drafts {
            draft.migrate_chords();
            draft.migrate_performance();
            if !crate::performance::valid(&draft.body, &draft.directions)
                || draft
                    .history
                    .iter()
                    .any(|v| !crate::performance::valid(&v.body, &v.directions))
            {
                bail!("A performance direction has an invalid line anchor");
            }
            if !draft.poetics.valid(&draft.body)
                || draft.history.iter().any(|v| !v.poetics.valid(&v.body))
            {
                bail!("A draft has an invalid personal reading or poetry guide");
            }
            let mut scratch_ids = std::collections::HashSet::new();
            if draft
                .scratches
                .iter()
                .any(|s| !s.valid() || !scratch_ids.insert(&s.id))
            {
                bail!("A scratch contains an invalid passage or repeated identity");
            }
            if !crate::song_metadata::valid(&draft.body, &draft.keys)
                || draft
                    .history
                    .iter()
                    .any(|v| !crate::song_metadata::valid(&v.body, &v.keys))
                || !crate::chord_layer::valid(&draft.body, &draft.chords)
                || draft
                    .history
                    .iter()
                    .any(|v| !crate::chord_layer::valid(&v.body, &v.chords))
            {
                bail!("A draft has an invalid chord anchor");
            }
        }
        let mut ids = std::collections::HashSet::new();
        for draft in &library.drafts {
            if draft.id.is_empty() || !ids.insert(&draft.id) {
                bail!("The library contains missing or repeated draft identities");
            }
            let mut versions = std::collections::HashSet::new();
            if draft
                .history
                .iter()
                .any(|v| v.id.is_empty() || !versions.insert(&v.id))
            {
                bail!("A draft contains missing or repeated version identities");
            }
        }
        let mut shelves = std::collections::HashSet::new();
        for shelf in &library.collections {
            let mut members = std::collections::HashSet::new();
            if shelf.id.is_empty()
                || !shelves.insert(&shelf.id)
                || shelf.title.trim().is_empty()
                || shelf
                    .drafts
                    .iter()
                    .any(|id| !ids.contains(id) || !members.insert(id))
            {
                bail!("A collection has missing or repeated identities or an empty name");
            }
        }
        Ok(library)
    }
}

pub struct Store {
    pub path: PathBuf,
    lock: Option<File>,
    disk: Option<Vec<u8>>,
    pub warning: Option<String>,
    pub can_recover: bool,
    pub needs_migration: bool,
}
pub struct Opened {
    pub store: Store,
    pub library: Library,
}
impl Store {
    pub fn open(path: PathBuf, seed: impl FnOnce() -> Library) -> Opened {
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let preparation = fs::create_dir_all(parent).and_then(|_| fs::canonicalize(parent));
        let path = if path.exists() {
            fs::canonicalize(&path).unwrap_or(path)
        } else {
            preparation
                .as_ref()
                .map(|parent| parent.join(path.file_name().unwrap_or_default()))
                .unwrap_or(path)
        };
        let mut store = Self {
            path,
            lock: None,
            disk: None,
            warning: None,
            can_recover: false,
            needs_migration: false,
        };
        if let Err(e) = preparation {
            store.warning = Some(format!(
                "Library folder could not open: {e}. Export your work to keep a copy."
            ));
        } else {
            let lock = OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .open(store.path.with_extension("lock"));
            match lock {
                Ok(lock) => match lock.try_lock() {
                    Ok(()) => store.lock = Some(lock),
                    Err(std::fs::TryLockError::WouldBlock) => {
                        store.warning = Some("This library is open in another Verse window. You can read and export here; close the other window and reopen to edit.".into());
                    }
                    Err(std::fs::TryLockError::Error(_)) => {
                        store.warning = Some("Verse could not open this library for editing. Check the folder permissions, or export a copy to another folder.".into());
                    }
                },
                Err(e) => {
                    store.warning = Some(format!("Library could not be locked: {e}. Viewing only."))
                }
            }
        }
        let bytes = match fs::read(&store.path) {
            Ok(bytes) => Some(bytes),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => {
                store.warning = Some(format!("Library could not be read: {e}. Saving disabled."));
                return Opened {
                    store,
                    library: Library::new(vec![]),
                };
            }
        };
        store.disk = bytes.clone();
        match bytes {
            None => Opened {
                store,
                library: seed(),
            },
            Some(bytes) => match Library::parse(&bytes) {
                Ok(library) => {
                    store.needs_migration = serde_json::from_slice::<serde_json::Value>(&bytes)
                        .ok()
                        .and_then(|v| v.get("schema_version").and_then(|n| n.as_u64()))
                        .unwrap_or(1)
                        < SCHEMA_VERSION as u64;
                    Opened { store, library }
                }
                Err(error) => {
                    let backup = fs::read(store.backup_path())
                        .ok()
                        .and_then(|b| Library::parse(&b).ok());
                    store.can_recover = backup.is_some() && store.lock.is_some();
                    store.warning = Some(if backup.is_some() {
                        format!(
                            "The library could not open ({error}). Showing the last good backup; your original file is untouched."
                        )
                    } else {
                        format!(
                            "The library could not open ({error}). Your original file is untouched; saving is disabled."
                        )
                    });
                    Opened {
                        store,
                        library: backup.unwrap_or_else(|| Library::new(vec![])),
                    }
                }
            },
        }
    }
    pub fn can_write(&self) -> bool {
        self.lock.is_some() && self.warning.is_none()
    }
    pub fn is_internal_path(&self, path: &Path) -> bool {
        let resolved = fs::canonicalize(path).unwrap_or_else(|_| {
            let parent = path.parent().unwrap_or(Path::new("."));
            fs::canonicalize(parent)
                .map(|p| p.join(path.file_name().unwrap_or_default()))
                .unwrap_or_else(|_| path.to_owned())
        });
        [
            self.path.clone(),
            self.backup_path(),
            self.path.with_extension("lock"),
        ]
        .contains(&resolved)
    }
    pub fn backup_path(&self) -> PathBuf {
        self.path.with_extension("json.bak")
    }
    fn verify_disk(&mut self) -> Result<()> {
        let current = match fs::read(&self.path) {
            Ok(bytes) => Some(bytes),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(e.into()),
        };
        if current != self.disk {
            self.warning=Some("The library changed outside Verse. Your edits are still here: export a copy, then reopen the library to continue.".into());
            bail!("The library changed outside Verse; your edits have not been written over it");
        }
        Ok(())
    }
    pub fn save(&mut self, library: &Library) -> Result<()> {
        if !self.can_write() {
            bail!("The library is viewing only");
        }
        self.verify_disk()?;
        let bytes = serde_json::to_vec_pretty(library)?;
        if self.disk.as_ref() == Some(&bytes) {
            return Ok(());
        }
        if let Some(previous) = &self.disk {
            Library::parse(previous)?;
            atomic_write(&self.backup_path(), previous)?;
        } else {
            atomic_write(&self.backup_path(), &bytes)?;
        }
        atomic_write(&self.path, &bytes)?;
        self.disk = Some(bytes);
        Ok(())
    }
    /// Explicit recovery archives the unreadable file before replacing it with the previewed backup.
    pub fn recover(&mut self, library: &Library) -> Result<PathBuf> {
        if !self.can_recover || self.lock.is_none() {
            bail!("No backup is available for recovery");
        }
        self.verify_disk()?;
        let archive = self
            .path
            .with_extension(format!("unreadable-{}.json", id()));
        let bytes = self
            .disk
            .as_ref()
            .context("The unreadable library disappeared")?;
        atomic_write(&archive, bytes)?;
        let replacement = serde_json::to_vec_pretty(library)?;
        atomic_write(&self.path, &replacement)?;
        self.disk = Some(replacement);
        self.warning = None;
        self.can_recover = false;
        Ok(archive)
    }
}
/// Same-directory replacement: a partial write never truncates an existing destination.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut temp = NamedTempFile::new_in(parent)
        .with_context(|| format!("Could not create a temporary file in {}", parent.display()))?;
    if let Ok(metadata) = fs::metadata(path) {
        temp.as_file().set_permissions(metadata.permissions())?;
    }
    temp.write_all(bytes)?;
    temp.as_file().sync_all()?;
    temp.persist(path)
        .map_err(|e| e.error)
        .with_context(|| format!("Could not replace {}", path.display()))?;
    #[cfg(unix)]
    {
        File::open(parent)?.sync_all()?;
    }
    Ok(())
}
pub fn library_path() -> PathBuf {
    #[cfg(feature = "workflow-test")]
    {
        PathBuf::from(env!(
            "VERSE_TEST_LIBRARY",
            "Set VERSE_TEST_LIBRARY when building the isolated workflow test"
        ))
    }
    #[cfg(not(feature = "workflow-test"))]
    {
        if let Some(path) =
            std::env::var_os("VERSE_LIBRARY").filter(|_| !cfg!(feature = "assistant-experiment"))
        {
            return path.into();
        }
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default();
        #[cfg(target_os = "macos")]
        let base = home.join("Library/Application Support");
        #[cfg(target_os = "windows")]
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or(home);
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        let base = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".local/share"));
        base.join(if cfg!(feature = "assistant-experiment") {
            "Verse Assistant Test/library.json"
        } else {
            "Verse/library.json"
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Draft, Library, Store, atomic_write};
    use std::fs;
    fn sample() -> Library {
        Library::new(vec![Draft::new("River", "POEM", "🎵 first\nsecond")])
    }
    #[test]
    fn migrates_unversioned_libraries_without_losing_unicode() {
        let l =
            Library::parse(br#"{"drafts":[{"title":"Legacy","kind":"SONG","body":"original"}]}"#)
                .unwrap();
        assert!(!l.drafts[0].id.is_empty());
        assert!(l.drafts[0].history.is_empty());
        assert_eq!(Library::parse(&serde_json::to_vec(&l).unwrap()).unwrap(), l);
    }
    #[test]
    fn restoration_preserves_the_displaced_draft_and_its_history() {
        let mut d = sample().drafts.remove(0);
        d.update_at("New title".into(), "changed".into(), 1000);
        let original = d.history[0].clone();
        d.checkpoint("Chorus idea");
        let count = d.history.len();
        assert!(d.restore(&original.id).unwrap());
        assert_eq!(d.body, "🎵 first\nsecond");
        assert_eq!(d.history.len(), count);
        assert!(d.history.iter().any(|v| v.body == "changed"));
        let changed = d
            .history
            .iter()
            .find(|v| v.body == "changed")
            .unwrap()
            .id
            .clone();
        d.restore(&changed).unwrap();
        assert_eq!(d.body, "changed");
    }
    #[test]
    fn automatic_versions_are_timed_and_manual_versions_are_not_pruned() {
        let mut d = Draft::new("a", "POEM", "0");
        d.update_at("a".into(), "1".into(), 1000);
        d.update_at("a".into(), "2".into(), 1001);
        assert_eq!(d.history.len(), 1);
        for n in 1..80 {
            d.update_at("a".into(), n.to_string(), 1001 + n * 301);
        }
        assert_eq!(d.history.iter().filter(|v| v.automatic).count(), 50);
        assert_eq!(d.history[0].label, "First version");
    }
    #[test]
    fn locking_backup_and_external_change_detection_protect_the_library() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("library.json");
        let mut first = Store::open(path.clone(), sample);
        first.store.save(&first.library).unwrap();
        let second = Store::open(path.clone(), sample);
        assert!(!second.store.can_write());
        assert_eq!(second.library, first.library);
        drop(second);
        let original = fs::read(&path).unwrap();
        first.library.drafts[0].update("Edited".into(), "new words".into());
        first.store.save(&first.library).unwrap();
        assert_eq!(fs::read(first.store.backup_path()).unwrap(), original);
        fs::write(&path, b"external edit").unwrap();
        assert!(first.store.save(&first.library).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"external edit");
        drop(first);
        let reopened = Store::open(path, sample);
        assert!(reopened.store.can_recover);
    }
    #[test]
    fn recovery_requires_explicit_action_and_archives_unreadable_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("library.json");
        fs::write(&path, b"broken original").unwrap();
        fs::write(
            path.with_extension("json.bak"),
            serde_json::to_vec(&sample()).unwrap(),
        )
        .unwrap();
        let mut opened = Store::open(path.clone(), sample);
        assert!(!opened.store.can_write());
        assert_eq!(fs::read(&path).unwrap(), b"broken original");
        let archive = opened.store.recover(&opened.library).unwrap();
        assert_eq!(fs::read(archive).unwrap(), b"broken original");
        assert!(opened.store.can_write());
        assert_eq!(
            Library::parse(&fs::read(path).unwrap()).unwrap(),
            opened.library
        );
    }
    #[test]
    fn failed_replacement_keeps_the_destination_intact() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("destination");
        fs::create_dir(&path).unwrap();
        fs::write(path.join("keep"), b"original").unwrap();
        assert!(atomic_write(&path, b"new").is_err());
        assert_eq!(fs::read(path.join("keep")).unwrap(), b"original");
    }
    #[test]
    fn refuses_newer_library_versions() {
        assert!(Library::parse(br#"{"schema_version":99,"drafts":[]}"#).is_err());
    }
    #[test]
    fn unreadable_library_without_backup_does_not_substitute_sample_writing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("library.json");
        fs::write(&path, b"broken original").unwrap();
        let opened = Store::open(path.clone(), sample);
        assert!(opened.library.drafts.is_empty());
        assert!(!opened.store.can_write());
        assert!(!opened.store.can_recover);
        assert_eq!(fs::read(path).unwrap(), b"broken original");
    }
    #[test]
    #[cfg(unix)]
    fn aliases_share_the_lock_and_internal_paths_are_not_export_destinations() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("library.json");
        let mut first = Store::open(path.clone(), sample);
        first.store.save(&first.library).unwrap();
        let alias = dir.path().join("alias.json");
        std::os::unix::fs::symlink(&path, &alias).unwrap();
        let second = Store::open(alias.clone(), sample);
        assert!(!second.store.can_write());
        assert!(first.store.is_internal_path(&alias));
        assert!(first.store.is_internal_path(&path.with_extension("lock")));
        assert!(first.store.is_internal_path(&first.store.backup_path()));
        assert!(!first.store.is_internal_path(&dir.path().join("export.txt")));
    }
}

fn migrate_keys(
    body: &mut String,
    chords: &mut [crate::chord_layer::ChordAnchor],
    keys: &mut Vec<crate::song_metadata::KeyChange>,
) {
    let extracted = crate::song_metadata::extract(body);
    if extracted.body != *body {
        for chord in chords {
            chord.offset = extracted.map_cursor(chord.offset);
        }
        for key in keys.iter_mut() {
            key.offset = extracted.map_cursor(key.offset);
        }
        keys.extend(extracted.keys);
        keys.sort_by_key(|k| k.offset);
        *body = extracted.body;
    }
}
