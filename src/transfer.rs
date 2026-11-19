//! Portable writing formats. Import adds drafts; it never replaces the active library.
use crate::library::{Draft, Library, atomic_write};
use anyhow::{Context, Result, bail};
use std::{fs, path::Path};
const MAX_IMPORT_BYTES: u64 = 20 * 1024 * 1024;
#[derive(Clone, Copy)]
pub enum ExportFormat {
    CollectionText,
    CollectionMarkdown,
    Text,
    Markdown,
    ChordPro,
    Library,
}
impl ExportFormat {
    pub fn extension(self) -> &'static str {
        match self {
            Self::CollectionText => "txt",
            Self::CollectionMarkdown => "md",
            Self::Text => "txt",
            Self::Markdown => "md",
            Self::ChordPro => "cho",
            Self::Library => "verse.json",
        }
    }
}
#[cfg(test)]
pub fn import(path: &Path) -> Result<Vec<Draft>> {
    Ok(import_bundle(path)?.drafts)
}
pub fn import_bundle(path: &Path) -> Result<Library> {
    if fs::metadata(path)?.len() > MAX_IMPORT_BYTES {
        bail!("This file is larger than 20 MB; split it into smaller files before importing");
    }
    let bytes = fs::read(path)?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if ext == "json" {
        let mut library = Library::parse(&bytes)?;
        // Import is a copy: fresh identities prevent collisions with the source library.
        let mut remap = std::collections::HashMap::new();
        for draft in &mut library.drafts {
            let next = uuid::Uuid::new_v4().to_string();
            remap.insert(draft.id.clone(), next.clone());
            draft.id = next;
            draft.updated_at = crate::library::now();
        }
        for shelf in &mut library.collections {
            shelf.id = uuid::Uuid::new_v4().to_string();
            for id in &mut shelf.drafts {
                *id = remap[id].clone();
            }
        }
        return Ok(library);
    }
    if !["txt", "md", "markdown", "cho", "chordpro", "pro"].contains(&ext.as_str()) {
        bail!("Choose a text, Markdown, ChordPro, or Verse JSON file");
    }
    let text = String::from_utf8(bytes).context("This file is not UTF-8 text")?;
    let text = text
        .trim_start_matches('\u{feff}')
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let fallback = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Imported draft");
    let kind = if ["cho", "chordpro", "pro"].contains(&ext.as_str()) {
        "SONG"
    } else {
        "POEM"
    };
    let mut title = fallback.to_owned();
    let mut body = text.clone();
    if matches!(ext.as_str(), "md" | "markdown") {
        if let Some(first) = text.lines().next().and_then(|l| l.strip_prefix("# ")) {
            title = first.trim().to_owned();
            body = text
                .split_once('\n')
                .map(|(_, b)| b.strip_prefix('\n').unwrap_or(b).to_owned())
                .unwrap_or_default();
        }
    } else if kind == "SONG" {
        let mut lines = vec![];
        for line in text.lines() {
            let trimmed = line.trim();
            if let Some(t) = trimmed
                .strip_prefix("{title:")
                .or_else(|| trimmed.strip_prefix("{t:"))
                .and_then(|t| t.strip_suffix('}'))
            {
                title = t.trim().to_owned();
            } else {
                lines.push(line);
            }
        }
        body = lines.join("\n");
        if text.ends_with('\n') {
            body.push('\n');
        }
    }
    if title.is_empty() {
        title = fallback.into();
    }
    Ok(Library::new(vec![Draft::new(title, kind, body)]))
}
pub fn export(path: &Path, format: ExportFormat, draft: &Draft, library: &Library) -> Result<()> {
    let bytes = match format {
        ExportFormat::CollectionText | ExportFormat::CollectionMarkdown => library
            .collections
            .first()
            .ok_or_else(|| anyhow::anyhow!("Select a collection first"))?
            .text(
                &library.drafts,
                matches!(format, ExportFormat::CollectionMarkdown),
            )
            .into_bytes(),
        ExportFormat::Text => draft.performed_body().into_bytes(),
        ExportFormat::Markdown => format!(
            "# {}\n\n{}",
            draft.title.replace(['\n', '\r'], " "),
            draft.performed_body()
        )
        .into_bytes(),
        ExportFormat::ChordPro => {
            let body = draft.performed_body();
            let mut chords = draft.chords.clone();
            let mut keys = draft.keys.clone();
            for n in &mut chords {
                n.offset =
                    crate::performance::output_offset(&draft.body, &draft.directions, n.offset);
            }
            for n in &mut keys {
                n.offset =
                    crate::performance::output_offset(&draft.body, &draft.directions, n.offset);
            }
            crate::music::chordpro(
                &draft.title,
                &crate::song_metadata::encode(&body, &chords, &keys),
            )
            .into_bytes()
        }
        ExportFormat::Library => serde_json::to_vec_pretty(library)?,
    };
    atomic_write(path, &bytes)
}
/// Plain text for Suno's Lyrics field: section cues and lyrics, never song metadata.
/// This is an export view; the manuscript and its annotations are untouched.
pub fn suno_lyrics(draft: &Draft) -> String {
    let body = draft
        .performed_body()
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let body = crate::chord_layer::decode(&body).body;
    let sections = crate::music::sections(&body);
    let mut lines: Vec<String> = vec![];
    for line in crate::manuscript::lines(&body) {
        use crate::manuscript::LineType;
        let heading = sections.iter().find(|s| s.line == line.row);
        let text = match line.kind {
            LineType::Structure => line.text.trim().to_owned(),
            LineType::Directive => {
                let Some(section) = heading else {
                    continue;
                };
                let title = section.title.trim();
                if LineType::classify(title) == LineType::Structure {
                    title.to_owned()
                } else {
                    format!("[{title}]")
                }
            }
            LineType::Blank => String::new(),
            LineType::Lyric => line.text.trim_end().to_owned(),
        };
        if heading.is_some() && lines.last().is_some_and(|line| !line.is_empty()) {
            lines.push(String::new());
        }
        lines.push(text);
    }
    lines.join("\n").trim_matches('\n').to_owned()
}

pub fn filename(title: &str, format: ExportFormat) -> String {
    let safe: String = title
        .chars()
        .map(|c| {
            if c.is_control() || "/\\:*?\"<>|".contains(c) {
                '-'
            } else {
                c
            }
        })
        .take(100)
        .collect();
    let safe = safe.trim().trim_matches('.');
    format!(
        "{}.{}",
        if safe.is_empty() { "Untitled" } else { safe },
        format.extension()
    )
}
#[cfg(test)]
mod tests {
    use super::{ExportFormat, export, filename, import};
    use crate::library::{Draft, Library};
    use std::fs;
    #[test]
    fn imports_markdown_unicode_and_windows_line_endings() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("poem.md");
        fs::write(&p, "\u{feff}# The river\r\n\r\n🎵 café\r\nmoon\r\n").unwrap();
        let d = import(&p).unwrap().remove(0);
        assert_eq!(d.title, "The river");
        assert_eq!(d.body, "🎵 café\nmoon\n");
    }
    #[test]
    fn imports_chordpro_without_losing_chords_or_section_directives() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("song.cho");
        fs::write(
            &p,
            "{title: River}\n{start_of_chorus}\n[Am]Silver [G]rain\n",
        )
        .unwrap();
        let d = import(&p).unwrap().remove(0);
        assert_eq!(d.title, "River");
        assert_eq!(d.kind, "SONG");
        assert_eq!(d.body, "{start_of_chorus}\nSilver rain\n");
        assert_eq!(
            d.chords
                .iter()
                .map(|c| c.symbol.as_str())
                .collect::<Vec<_>>(),
            vec!["Am", "G"]
        );
    }
    #[test]
    fn text_and_library_exports_round_trip_and_import_uses_fresh_identities() {
        let dir = tempfile::tempdir().unwrap();
        let d = Draft::new("River", "POEM", "🎵 café\nmoon\n");
        let library = Library::new(vec![d.clone()]);
        let p = dir.path().join("poem.txt");
        export(&p, ExportFormat::Text, &d, &library).unwrap();
        assert_eq!(import(&p).unwrap()[0].body, d.body);
        let p = dir.path().join("library.verse.json");
        export(&p, ExportFormat::Library, &d, &library).unwrap();
        let imported = import(&p).unwrap();
        assert_ne!(imported[0].id, d.id);
        assert_eq!(imported[0].body, d.body);
    }
    #[test]
    fn chordpro_export_round_trips_title_chords_and_section_outline() {
        let dir = tempfile::tempdir().unwrap();
        let draft = Draft::new(
            "Café lights",
            "SONG",
            "{key: Am}\n[Verse 1]\n[Am]Café [G/B]home\n",
        );
        let path = dir.path().join("song.cho");
        export(
            &path,
            ExportFormat::ChordPro,
            &draft,
            &Library::new(vec![draft.clone()]),
        )
        .unwrap();
        let imported = import(&path).unwrap().remove(0);
        assert_eq!(imported.title, draft.title);
        assert_eq!(imported.chords.len(), draft.chords.len());
        for (a, b) in imported.chords.iter().zip(&draft.chords) {
            assert_eq!(a.symbol, b.symbol);
            assert_eq!(&imported.body[a.offset..], &draft.body[b.offset..]);
        }
        assert_eq!(crate::music::sections(&imported.body)[0].title, "Verse 1");
        assert!(!imported.body.contains("{key:"));
        assert_eq!(imported.keys, draft.keys);
    }
    #[test]
    fn suno_clipboard_preserves_sections_and_lyrics_without_title_or_annotations() {
        let draft = Draft::new(
            "Do not sing this title",
            "SONG",
            "{title: Old title}\n{key: Ebm}\n{tempo: 90}\n[Verse 1]\n[Ebm]Café [Bb]moon\n\n[Chorus]\nCome home (come home)\n[Whispered outro]\nStay…\n",
        );
        let before = draft.clone();
        assert_eq!(
            super::suno_lyrics(&draft),
            "[Verse 1]\nCafé moon\n\n[Chorus]\nCome home (come home)\n\n[Whispered outro]\nStay…"
        );
        assert_eq!(draft, before);
        assert!(!draft.chords.is_empty());
        assert_eq!(draft.keys[0].key, "Ebm");
    }
    #[test]
    fn suno_clipboard_converts_chordpro_sections_and_drops_other_directives() {
        let draft = Draft::new(
            "Song",
            "SONG",
            "{artist: Writer}\n{sov: Verse 2}\nWords\n{eov}\n{soc}\nSing\n{eoc}\n{comment: [Instrumental Break]}\n{start_of_bridge}\nSoftly\n{end_of_bridge}\n{define: C base-fret 1 frets x 3 2 0 1 0}\n",
        );
        assert_eq!(
            super::suno_lyrics(&draft),
            "[Verse 2]\nWords\n\n[Chorus]\nSing\n\n[Instrumental Break]\n\n[Bridge]\nSoftly"
        );
    }
    #[test]
    fn suno_clipboard_handles_poems_blank_drafts_and_line_endings() {
        let draft = Draft::new(
            "Poem title",
            "POEM",
            "\r\n🎵 A line\r\n\r\nAnother line\r\n",
        );
        assert_eq!(super::suno_lyrics(&draft), "🎵 A line\n\nAnother line");
        assert_eq!(
            super::suno_lyrics(&Draft::new("Empty", "SONG", "{key: C}\n")),
            ""
        );
        assert_eq!(
            super::suno_lyrics(&Draft::new("Cue", "SONG", "[Instrumental]")),
            "[Instrumental]"
        );
    }
    #[test]
    fn rejects_binary_files_and_sanitizes_suggested_names() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("file.pdf");
        fs::write(&p, b"not a text import").unwrap();
        assert!(import(&p).is_err());
        assert_eq!(
            filename("../River: moon", ExportFormat::Text),
            "-River- moon.txt"
        );
    }
    #[test]
    fn markdown_export_keeps_title_and_body_and_library_export_keeps_versions() {
        let dir = tempfile::tempdir().unwrap();
        let mut draft = Draft::new("Café river", "SONG", "first");
        draft.checkpoint("Original");
        draft.update("Café river".into(), "[Chorus]\n🎵 Silver rain\n".into());
        let library = Library::new(vec![draft.clone()]);
        let md = dir.path().join("song.md");
        export(&md, ExportFormat::Markdown, &draft, &library).unwrap();
        let imported = import(&md).unwrap().remove(0);
        assert_eq!(imported.title, draft.title);
        assert_eq!(imported.body, draft.body);
        let json = dir.path().join("backup.verse.json");
        export(&json, ExportFormat::Library, &draft, &library).unwrap();
        let imported = import(&json).unwrap().remove(0);
        assert_eq!(imported.history, draft.history);
        assert_eq!(imported.kind, "SONG");
    }
}
