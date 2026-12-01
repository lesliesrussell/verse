# Verse

A native writing room for songwriters and poets. Rust, GPUI 0.2.2,
and gpui-component 0.5.1.

## Run

On macOS with a current Rust toolchain and Xcode command-line tools installed
(the storage layer uses standard-library file locking, available in Rust 1.89+):

```sh
cargo run
```

Build a Finder-launchable macOS bundle with `scripts/bundle-macos.sh`, then open
`target/Verse.app`. The bundle is a local development build, unsigned.

GitHub Actions (`.github/workflows/ci.yml`) checks formatting, lints and tests on
macOS, and builds a Windows release on every push, uploading `Verse-windows-x86_64.zip`
as an artifact. The Windows build is unsigned and has not yet been run on Windows;
the app has so far been used only on macOS.

Create songs or poems in the sidebar, edit the title and text, and enter focus
mode to hide the side panels. The library scrolls as it grows. Changes save to
`~/Library/Application Support/Verse/library.json` using an atomic replacement.
Set `VERSE_LIBRARY` to use a different library file. Existing unversioned Verse
libraries load without a separate migration command. Other platforms have data
paths implemented, but only macOS has been verified so far.

## Your writing library

Search titles, manuscript text, and tags from the sidebar. Search terms combine,
so `river chorus` finds drafts containing both words. Switch between All drafts,
Songs, Poems, Favorites, and Archive; filters do not replace the draft you are
currently reading. The sort control switches between recent writing activity and
alphabetical title order.

Use the star beside a draft's title to keep it in Favorites. **Details** lets you
add comma-separated tags, change between song and poem, or archive the draft.
Tags ignore repeated spaces and duplicate letter-case variants; tag browsing in
the sidebar shows counts and filters without moving drafts between folders.
Changing form saves the earlier form in history before switching.

Archived drafts are excluded from the live library and favorites, but retain their
text, tags, stars, and versions. Open Archive to read or export them, then choose
**Restore draft** to edit again. There is no permanent-delete action. Full Verse
JSON backups include this organization metadata; older libraries load with safe
defaults. New and imported drafts clear the current library filters so they stay
findable.

## Collections

Use **+** beside Collections to create an ordered shelf for an album, poetry
sequence, or set. Give it a name and optional description. Its **…** menu adds
or removes existing drafts and moves pieces up/down. Membership and order save
immediately; **Save collection** (⌘Return) saves its name and description.
Escape/C-g dismisses the floating editor.

A draft can appear on several shelves; every shelf uses the same manuscript.
Removing a piece from a shelf keeps the draft in All drafts. Tags remain useful
for finding related writing independently of collections. Select a shelf to
browse its sequence; All returns to the complete library. Archived pieces stay
in the collection and its export but are hidden from live draft browsing.

With a collection selected, Export offers collection clipboard, text, and
Markdown options in its saved order, including titles and description. Entire
library backups retain collections; importing a backup copies both drafts and
shelves with fresh identities and preserved links.

## Bring writing in, take it out

Use **Import writing…** in the sidebar or File menu (Command-O) to add UTF-8 text,
Markdown, ChordPro (`.cho`, `.chordpro`, `.pro`), or Verse JSON files. Multiple files
can be selected. Markdown's first `#` heading becomes the title; ChordPro title
metadata becomes the song title. Recognized song chords become positioned
annotations above clean lyrics; other directives remain in the manuscript. Imports add copies, with fresh draft identities, and leave the
source files unchanged. Files larger than 20 MB and unsupported formats are
reported rather than silently accepted. Word/PDF import is not implemented yet.

**Export…** offers the active draft as plain text (body only) or Markdown (title
plus body), and a **Library backup** containing every draft and its history.
Command-Shift-E exports the active draft as text. A Verse JSON backup is the format
to choose when you want to retain song/poem type and versions. Importing that backup
adds copies to the current library; it does not overwrite it.

## Versions and recovery

**Save version** (Command-Shift-S) captures the current title and manuscript. Open
**History** to preview earlier writing beside your current draft, then restore a
version. Restoring preserves the displaced draft in history first. Repeating a
checkpoint without changes does not create duplicate entries.

Verse also captures the first version before editing and an automatic version
when editing resumes at least five minutes after the last checkpoint. The newest
50 automatic checkpoints are retained; deliberate checkpoints and the first
version are kept. Autosave and these checkpoints serve different purposes:
autosave keeps current text, while checkpoints keep earlier text.

Autosave runs after a 350 ms pause in editing and flushes before closing. Each save
uses a same-directory temporary file, sync, and atomic replacement. The previous
good library is kept alongside it as `library.json.bak`. A process lock makes a
second instance viewing-only. Changes made by outside software are checked before
saving; conflicts keep your in-memory edits available for export instead of
writing over the outside changes.

If the library becomes unreadable, Verse previews a valid backup with editing
disabled. **Use this backup** explicitly recovers it, archiving the unreadable bytes
under a unique filename first. If no readable backup exists, the original stays
untouched and saving remains disabled. An unsuccessful save is shown in the app;
closing with unsaved edits offers Keep writing or Close without saving.

## Word desk

The embedded CMU pronunciation dictionary supplies over 120,000 words offline.
Search perfect rhymes or vowel echoes (assonance), filter by syllable count, and
page through results. Click a word to collect it into the kill ring, then C-y to
insert it in the editor. The dictionary includes names and regional pronunciations.

The rhythm check shows syllable ranges where a word has alternate readings and
word stress (`●` primary, `◐` secondary, `·` unstressed). A `~` count and `?` stress
mark unknown words estimated by a spelling heuristic. Dictionary stress is an aid;
performance and poetic meter may differ. Bracketed section labels and chords do
not contribute to the counts. Line numbers match the manuscript, including blank
lines and section headings.

Data attribution and checksum: [assets/README.md](assets/README.md).
[CMUdict license](assets/CMUDICT-LICENSE) is included in the app bundle.

## Emacs editing

C means Control; M means Option/Alt. These bindings work in the manuscript,
title, word-desk search, library search, and tag input. Native Command-key editing also works.

| Keys | Action |
| --- | --- |
| C-f / C-b | Forward / backward character |
| C-n / C-p | Next / previous visual line, preserving the preferred column |
| C-a / C-e | Beginning / end of line |
| M-f / M-b | Forward / backward word |
| M-{ / M-} | Beginning / end of stanza; repeat to visit the next stanza |
| C-M-p / C-M-n | Previous / next bracketed section heading (verse, chorus, custom labels) |
| C-u | Repeat count: four by default; type digits for a count, minus for reverse |
| M-< / M-> | Beginning / end of buffer |
| C-v / M-v | Page down / up |
| C-space | Activate / deactivate mark; move to select a region |
| C-g | Cancel mark and selection, preserving text |
| C-w / M-w | Kill / copy region into the ring |
| C-k | Kill to line end; at line end, kill the newline |
| M-d / M-Backspace | Kill next / previous word |
| C-y | Yank newest kill; use clipboard if the ring is empty |
| M-y | Immediately after a yank, replace it with an older kill |
| C-d / C-h | Delete forward / backward |
| C-/ | Undo |
| C-s | Start floating incremental search; repeat for next match (wraps) |
| C-r | Previous match while searching |
| Esc / C-g | Close search and resume editing at the found text |
| C-x C-s | Save library (also saves automatically as you edit) |

Vertical motion keeps its preferred horizontal position through short lines,
including when extending a marked region or using Shift-Up/Down. Horizontal
character movement and deletion keep combining marks and joined emoji together.
Stanza boundaries follow runs of lyric/poetry lines separated by blank lines,
section headings, or directives. Section movement visits any bracketed heading.
Both support marking and counts.

For example, **C-u 3 C-n** moves three visual lines; **C-u - 2 M-f** moves back
two words; **C-u 3 x** inserts three `x` characters as one undoable edit.
Repeated **C-u** multiplies by four. Counts apply to character/word/line/stanza/
section motions, deletion, kills, and Emacs undo/redo. A counted **C-k** kills
through that many newline boundaries; **C-u 0 C-k** kills back to line start.
Numeric **C-y** selects the corresponding kill-ring entry; numeric **M-y** steps
through entries. C-g cancels a pending count; another control action or leaving
the input clears it. Counts are limited to 10,000.

Consecutive kills join into one ring entry; backward kills prepend in reading
order. Movement, typing, focus changes, and mouse relocation separate kill
sequences. The ring holds 60 entries and is shared across the text inputs
for the current session. Native selection and undo history are retained.

## Start here

A new library opens with a welcome page: create a song or poem, import writing,
explore the samples, or borrow one of three original opening lines. Choosing an
opening creates a separate draft. Dismissing the welcome page saves the initial
library; subsequent launches go directly to your writing.

Return to the guide through **?** in the header or **Help → Start here & keyboard
guide**. **Esc** returns to the editor. **⌘N** creates a song; **⌘⇧N** creates a
poem. The guide explains Emacs notation, marking, kill/yank, search, save, native
Undo, version history, and the offline word desk.

## Song and poetry tools

Open **Writing tools** (⌘⇧T) for a manuscript outline. Songs support numbered
verses, choruses, bridges, pre-choruses, intros and outros; jump to, move, or repeat
sections. Chord buttons place annotations above the writing cursor, without
inserting text. Transpose the chord layer and song keys by semitone with
sharp/flat spelling, including slash basses. Structural text changes retain
native Undo; chord-only changes retain their earlier layer in History.

Export songs as ChordPro (`.cho`). Square section headings become comment
directives, while chords and lyrics stay together. Common chord suffixes are
supported conservatively; unknown notation stays unchanged. Transposition stops
for custom chord diagrams rather than leaving misleading fingerings.

Poems have stanza navigation and insertion. **⌘⌥I** opens a translucent,
caret-anchored line inspector with Reading, Meter, Sound, and Form tabs.
Choose dictionary pronunciations or set syllable stress for a single word
occurrence; personal readings update the gutter and survive edits, history,
and library export. Changing the word resets its reading. Escape/C-g returns
to writing; Option-Up/Down visits nearby lyric lines.

Meter exploration offers iambic, trochaic, anapestic, and dactylic pulses with
one to eight feet. Ambiguous readings stay visibly uncertain. Sound observations
show internal rhyme, alliteration, vowel echoes, and repetition across the
current line or a passage selected before opening the inspector. These use
bundled English pronunciations; unknown words have estimated counts and no
invented phonetic matches.

Optional forms include free verse, an English 5/7/5 practice, English,
Petrarchan, and Spenserian sonnets, villanelle, sestina, and custom
syllable/stanza/rhyme templates. Sonnet guides add a neutral "Turn" note where
the volta usually falls. Villanelle refrains may vary, and sestina end-words may
change by a short ending (sun/suns); both still count as returning. The sestina
sets no syllable count. Click a guide row to visit its line. Personal readings, meter, and form choices save with each
draft and version. Templates invite exploration, not authoritative scansion.
Form references: Academy of American Poets on the
[sonnet](https://poets.org/glossary/sonnet),
[villanelle](https://poets.org/glossary/villanelle), and
[sestina](https://poets.org/glossary/sestina).

## Current scope

The app provides a local draft library, native editing, focus mode, pronunciation
tools, import/export, and draft history.
Audio recording, AI suggestions,
and collaboration remain unfinished. This is an active development
build, not a production release. See [PROGRESS.md](PROGRESS.md).

## Inspiration

[Songcraft](https://songcraft.io/) inspired keeping writing and rhythm tools
together. [MasterWriter](https://masterwriter.com/songwriters/) inspired a quiet
word desk for collecting possibilities. [LyricStudio](https://lyricstudio.net/)
was also reviewed, though its page did not expose readable content to the research
tool. The sample writing is original.

## Verify

```sh
cargo check
cargo test
cargo fmt --check
```

The tests cover pronunciation matching and filters, alternate readings, estimated
words, manuscript line numbering, Unicode edit ranges, line-kill boundaries,
consecutive kill order, ring capacity, legacy-library migration, checkpoint
restoration, locking/aliases, failed replacements, backup recovery, portable
format round trips, combined catalog filters/sorting, metadata migration, and
archive retention.

Native checks have covered editing, focus mode, version preview/restore, Markdown
import, exact text export, full-history JSON export, and a second instance that
cannot edit the same library. Native catalog checks also cover favorites, tag
normalization/counts/filtering, manuscript search with type filters, alphabetical
sorting, archive/restore, form changes with retained history, persistence after
relaunch, and compact layouts. `scripts/native-workflow-test.sh` builds a separate
app with a disposable library path embedded into the test binary, so desktop
relaunches cannot accidentally select the real library. It prints the app and
fixture paths. Run the normal bundle script afterward to build the regular app.

Song/poetry verification adds chord parsing, slash-bass/key transposition,
Unicode cursor mapping, section movement/repetition, ChordPro export/import,
and metadata-free rhythm text tests. Native checks verified transposition and
Undo, numbered section insertion/movement, and 5/7/5 guidance in a compact window.

Welcome checks cover a missing-library first launch, Escape dismissal, optional
opening creation without replacing samples, File-menu new poem, keyboard new poem,
persistence after relaunch, and scrolling/wrapping at compact window size.
Use `scripts/native-workflow-test.sh --first-run` to build an isolated app without
an existing library; its seed fixture is retained separately.

## Move around by keyboard

**⌘L** focuses library search, revealing the sidebar if needed. Type a title,
lyric, or tag; **↑/↓** moves the highlighted candidate through the current
filtered order and scrolls it into view. **Return** opens that draft and focuses
its manuscript. **Esc** returns to the current manuscript without opening a
result. An empty search result leaves the current draft open.

**⌘⌥1** focuses the manuscript. **⌘⌥2** reveals the word desk and focuses its rhyme
query. These routes also work from the welcome page and focus mode. Normal
Emacs movement stays available in input fields. File-menu navigation entries
provide the same routes. Existing libraries now focus the editor on startup,
so commands work immediately, without an initial click.

## Make the page comfortable

Open **Verse → Writing preferences…** or **⌘,**. Choose **Ember** (dark),
**Porcelain** (light), or **System** under Rosewood appearance. Both themes use
the Rosewood palette across the page, sidebar, native input controls, menus,
search badges, and floating tools. System follows the Mac’s appearance and
updates while the app is open. The choice saves with your library; Ember is
the default for existing libraries.

The manuscript defaults to
**Courier Prime**, a bundled fixed-width typeface designed for screenplays.
Use the searchable **Manuscript font** list to choose any installed font, or
the Courier Prime / Menlo / Courier New quick choices when available. Font
changes apply only to the manuscript and preview, and save with your library.
An unavailable saved font falls back to Courier Prime without losing the choice.
Legacy explicit sans/mono choices are preserved. Choose a size from 16–28 and
close, airy, or open line spacing. A live
preview and the manuscript update immediately; **Restore defaults** returns to
20-point Courier Prime with airy spacing. These choices save with the local library and
full-library backup, without changing draft text, timestamps, or version history.
Imported individual drafts keep the receiving library's preferences.

Preferences are view-only when the library is locked or in recovery preview. Native checks
cover live large-type layout, saved choices after relaunch, preview scrolling,
and restoring defaults; model tests cover legacy defaults and durable saves.

## Manuscript gutter

Every song and poem has a right-side gutter with compact fixed-width **SY**, **RY**
and **SC** columns. Each lyric line shows its syllable count, end-rhyme type
and rhyme-scheme letter, updated while editing:

- **=** (perfect): shares a pronunciation rhyme ending with a different line-ending word.
- **≈** (vowel): shares the stressed-vowel tail (assonance), without a perfect match.
- **↺** (repeat): the same ending word occurs elsewhere, with no stronger match.
- **—** (unmatched): a known word with no matching ending in this draft.
- **?** (unknown): the ending word has no dictionary pronunciation.

Structure, blank, and directive lines have **no gutter entry**. A **~** marks estimated
syllables; ranges reflect alternate pronunciations. Comparisons span the current
draft. A soft-wrapped line keeps one annotation beside its first visual row.
The gutter follows the editor's actual layout and scroll position, including
manuscript typography preferences, rather than estimating row positions.

Scheme letters follow exact pronunciation rhyme endings: the first sound is A,
the next new sound B, giving patterns such as A B A B. Repeated ending words
share a letter. Vowel echoes alone get separate letters. Letters span the draft
and continue after Z as AA, AB, etc.; unknown endings show **—**. Alternate
pronunciations prefer the variant supported by the most other lyric endings.

Press **⌘⇧G** to show or hide the gutter, or choose **File → Toggle rhyme gutter**.
Hiding it gives the manuscript the freed space. The choice saves with your
writing preferences and applies to all drafts.

The pinned GPUI Component crate is vendored with a small read-only layout accessor;
see `vendor/README.md`. Annotations do not enter the manuscript or its exports.

When **Find the next word** is empty, it follows the word under the manuscript
cursor (including the end of a word). The “At cursor” label shows the word in
use. Typing a search overrides this behavior; clearing it resumes following the
cursor. Whitespace between words shows a prompt instead of guessing a word.

## Line types

The editor derives explicit `Lyric`, `Structure`, `Blank`, and `Directive` types
from the current text. A whole line enclosed in one pair of square brackets is
`Structure`: `[verse]`, `[chorus]`, `[any custom label]`, and even `[Am]` or `[]`.
Surrounding whitespace and capitalization do not matter. Legacy/ChordPro
notation such as `[Am]walking home` is decoded into lyric text plus a separate
chord annotation when songs load or import. Blank lines and whole curly-braced
metadata/directive lines are classified separately.

Only lyric lines receive syllable/rhyme annotations. Structure lines do not
contribute to word counts, meter, rhyme comparisons, chord collection, or chord
transposition. Section navigation uses the same structure classification. The
line types are derived on edits/load; bracketed structure labels stay intact. The shared model in `src/manuscript.rs` retains editor row numbers and
Unicode byte ranges for future line-aware tools.

## Chords above the lyrics

Chords are a separate saved layer, anchored to UTF-8 lyric positions. They appear
above the corresponding words in the native editor, including wrapped rows,
and follow edits and scrolling. Songs with chords reserve space for that layer.
The right syllable/rhyme gutter stays aligned with the lyric text.

Place the writing cursor by a lyric word, open **Writing tools**, enter a chord,
and choose **Place chord above lyrics**. Choosing a palette chord places it at
the same cursor; placing at an existing anchor replaces that chord. Remove
individual chords from the placed-chord list. Transpose changes the annotations
without inserting notation into your lyrics. Whole bracketed lines remain
structure; you cannot place a new chord on a structure line.

Native text Undo restores remembered chord positions for that editing session.
Chord-only placement/removal/transposition saves the prior layer in **History**;
restore that version to recover an earlier chord arrangement. Section movement
and repetition carry their chords. Plain text/Markdown export clean lyrics;
ChordPro export encodes the layer in its standard interchange notation. Full
library backup and draft versions retain the annotations separately.

Library format 3 protects chord and key metadata from older Verse builds. Formats 1, 2 and
unversioned libraries migrate on load, including saved versions; the existing
atomic-save backup preserves the prior file when the migrated library is saved.

## Clipboard export for Suno

Choose **Export… → Clipboard for Suno**, or **File → Export to clipboard for Suno**.
Paste into Suno's **Lyrics** field. The clipboard contains plain lyrics with
bracketed structure labels and custom cues, retaining line/stanza breaks.
Imported ChordPro section markers become bracketed labels such as `[Chorus]`.
Song titles, key/tempo/artist metadata, chord annotations and editor gutter
values are excluded. The draft stays unchanged and nothing is truncated.
Empty output leaves the clipboard untouched. This also works for poems and
archived/read-only drafts.

## Rhyme picker

Press **⌘R** in the manuscript or word-desk search to open a floating picker
of the currently available rhymes. It uses the word desk's source word, rhyme
mode and syllable filter, including results beyond the desk's current page.
If the desk search is empty, the manuscript word at the cursor supplies the
source. Type to fuzzy-filter the list, use **↑/↓** or **Tab/Shift-Tab** to select,
and **Enter** to insert the selected word at the saved manuscript cursor.
**Esc**, **C-g**, or clicking outside cancels. The picker works for both songs
and poems on lyric/blank lines; structure/directive lines are protected.

Insertion adds the word at the cursor without replacing surrounding text or
adding spaces. Native **C-/** undo and **C-?** redo work. A source, body or draft
change cannot redirect an open picker to another insertion target.
The same command is available at **File → Insert rhyme at cursor…**.

## Structure-line shortcuts

In an editable song manuscript, use **⌘1–6** (Command-number):

| Key | Structure line |
| --- | --- |
| ⌘1 | Verse (automatically numbered) |
| ⌘2 | Chorus |
| ⌘3 | Bridge |
| ⌘4 | Pre-chorus |
| ⌘5 | Intro |
| ⌘6 | Outro |

The shortcut replaces a blank or structure line, or inserts a heading before
the current lyric line, preserving the lyrics. The caret lands below the heading.
The **Structure** menu lists these commands. Existing click controls continue
to append sections. These shortcuts apply only in the song manuscript.

**C-/**, **C-_**, and **C-x u** undo text edits and structure insertion.
**C-?** (Control-Shift-/) or **C-M-_** (Control-Option-underscore) redo.
Command-Z/Command-Shift-Z remain available. These use the native editor's
undo/redo history; chord-only changes retain their earlier layer in History.

## Chord shortcut

With the manuscript focused, put the caret anywhere on a word in an editable
**song lyric** line and press **⌘K**. A floating popup searches chord names,
qualities and inversions, including fuzzy shorthand such as `cmj7` for `Cmaj7`.
Use **↑/↓** (or Tab/Shift-Tab) to choose and **Enter** to place the chord above
that word. **Esc** or clicking outside cancels. Editing resumes at
the original caret position; the chord anchors to the beginning of the word.

The entry identifies its target word and prefills an existing chord at that
anchor so it can be replaced. Suggestions narrow to the song’s key metadata; minor keys include natural and
harmonic minor choices. The key appears beside the song status above the title,
never as a line of lyrics. Existing key directives migrate automatically, including
saved versions and key changes within a song. ChordPro import/export retains key
directives for interchange; text and Markdown exports contain clean lyrics.
Click the key chip to set or change the key, or switch **In key** to **All chords**
for borrowed and custom chords. Songs without a key initially show all chords.
An existing chord remains available even when it falls outside the selected key.
An unmatched search keeps the popup open with guidance.
Structure/directive/blank lines, punctuation/whitespace gaps, poems, archived
and read-only drafts do not open entry. If the lyric target changes while entry
is open, placement cancels rather than applying to stale text. The same action
is available at **File → Place chord at word…**. Control-K remains Emacs kill-line.

### Passage scratches

Select any word, line, stanza, or section and press **⌘⇧D** to create a named
alternative. Edit it with the same Emacs keys and manuscript font; nearby source
context remains visible. Edits autosave separately from the manuscript.
**⌘S** marks the scratch ready; **⌘Return** returns to the current manuscript.

**⌘⇧P** opens a fuzzy-searchable picker of this draft's scratches (also available
through the Scratch menu or Scratches button). Search names or text, use ↑/↓,
and press Enter to audition the alternative in the complete manuscript.
**⌘⇧Return** explicitly keeps it; ⌘Return cancels the preview. Adoption is a
native undoable edit and preserves the previous manuscript in History.
Scratches remain available after adoption, undo, restarting, and restoring a
manuscript version; full-library backups include them.

If a source passage has changed, Verse shows the original, alternative, and
current manuscript. Return, select the intended target, reopen the alternative,
and choose **Preview over current selection** before deciding whether to Keep.
Verse never guesses which repeated passage to replace.

### Floating interface

App-owned transient tools share the manuscript search badge's translucent green
surface, soft border, rounded corners and quiet controls. Chord, rhyme and scratch
pickers float at the writing caret; export opens beside its toolbar control.
Notices and storage/recovery messages float above the page without moving it.
Font dropdowns and component popovers use the same palette. Escape closes export
and restores writing focus; clicking outside closes the writing pickers.

New popups should use `src/floating.rs` and
`gpui_component::floating::{surface, install}` rather than defining another style.
Project UI conventions are recorded in `AGENTS.md`.


### Next word settings

The gear beside **Find the next word** opens its floating settings popup.
Choose **Perfect** or **Vowel echoes**, then use the four-stop syllable slider:
**Any → 1 → 2 → 3+**. Results update immediately. Arrow keys adjust the slider;
Home selects Any and End selects 3+. Escape, C-g, or clicking outside closes the
popup. A quiet summary above the results shows the current filters.

### Performance directions

Place the caret on any manuscript line and press **Ctrl+;** to edit its stage
or performance direction in a floating popup. **Command+Return** saves;
**Escape** or **Ctrl+G** cancels. An empty saved direction removes it.
Directions appear as smaller, muted italic text with single spacing. They are
attached to the line, outside the editable manuscript, so editing and motion
skip them. Existing `[verse: direction]` headings migrate automatically.
Text, Markdown, ChordPro, collection exports and Suno clipboard output include
bracketed directions. Copying complete manuscript lines includes their directions;
copying part of a line keeps the selected text alone. Library backups preserve
the separate metadata and draft history.

### Prose editing and reshaping passages

The writing areas support these additional editing commands (M is Option on macOS):

| Intent | Keys |
| --- | --- |
| Exchange cursor and mark | C-x C-x |
| Select word / line / stanza / all | M-@ / C-x l / M-h / C-x h |
| Transpose characters / words | C-t / M-t |
| Uppercase / lowercase / capitalize following word | M-u / M-l / M-c |
| Uppercase / lowercase selection | C-x C-u / C-x C-l |
| Move current or selected lines up/down | Option-Shift-Up/Down |
| Move stanza up/down | Control-Option-Shift-Up/Down |
| Open a line, retaining the cursor position | C-o |
| Join with previous line | M-^ |
| Normalize / remove horizontal spacing around cursor | M-Space / M-\ |
| Previous / next sentence | M-a / M-e |
| First non-space on line | M-m |
| Page forward / backward with marking | C-v / M-v |
| Recenter cursor row: center, top, bottom | C-l |
| Review literal replacement | M-% |

Line/stanza moves retain exact chord, key, reading and performance-direction
positions, even for identical lines. Native undo/redo restores their annotations.
Stanzas are separated by blank lines or bracketed section headings; separators
stay between passages. Selected line moves include whole logical lines. Sentence
motion uses sentence punctuation followed by whitespace, plus logical line breaks.
Word case conversion uses Unicode casing.

Replacement applies to the selection when one exists, otherwise the focused
manuscript or scratch. Fill Find and Replace, then press Enter to review. During
review use y/Space to replace, n/Backspace to skip, ! for the remaining matches,
and q/Enter/Escape/C-g to close. Replacements are literal and case-sensitive.
Each reviewed replacement is undoable; replacing remaining matches is one edit.
C-/ during review undoes and returns to writing. Closing preserves completed edits.
Our chosen C-h Backspace, C-i Tab, and C-Shift-h / C-Shift-i backward-word deletion
aliases remain. Inspect Line uses Command-Option-I.

### Next word rhyme types and remembered filters

Find Next Word starts with **Vowel echoes · 2 syllables**. The gear popup saves
the chosen rhyme type and syllable filter immediately in the local library's
preferences; both the desk and fuzzy rhyme picker use those saved choices.
Restarting, changing drafts, and closing the popup retain the choices.
In the popup, 1–6 chooses a type and arrow keys adjust syllables.

- **Perfect:** matching pronunciation from the last stressed vowel onward.
- **Slant / near:** conservative suggestions with one sound inserted, removed,
  or substituted in the rhyme ending; exact perfect matches are excluded.
- **Vowel echoes:** matching vowel sequence from the stressed ending onward.
- **Consonance:** matching ending consonants with different vowel sounds.
- **Multisyllabic:** perfect rhyme endings spanning at least two syllables.
- **Pararhyme:** matching whole-word consonant frames with different ending vowels.

All modes use the bundled pronunciation dictionary and pronunciation variants,
not spelling similarity; the syllable filter is applied to a matching reading.
Near rhymes are suggestions to try aloud. Multisyllabic results are dictionary
words, not generated multiword phrases. Rhyme terminology reference:
[Poetry Foundation glossary](https://www.poetryfoundation.org/education/glossary/rhyme).

Rhyme suggestions prioritize familiar vocabulary using a bundled English word
frequency list. Spelled-out initialisms and uncommon/unranked words remain
available farther down. Within familiarity tiers, near rhymes with matching
vowels rank ahead of looser related-vowel alternatives. Slant matching allows
one related vowel/consonant substitution or one added/removed consonant in the
stressed ending; unrelated open-vowel substitutions are rejected. These are
conservative pronunciation heuristics to try aloud, not judgments of poetic value.
