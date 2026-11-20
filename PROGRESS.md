# Verse — development state

## Objective

Give songwriters and poets a beautiful, friendly, powerful native desktop home,
using Rust, GPUI, gpui-component, TachyonFX, and Emacs editing keys. Reference
products: LyricStudio, Songcraft, MasterWriter. Keep this full objective active;
the initial writing-room prototype is not the finished product.

## Implemented and checked (2026-11-15)

- Native Rust app and macOS development bundle; sage/serif writing room.
- Editable song/poem drafts, creation, library switching, scrolling, local autosave.
- Atomic library replacement; unreadable files are not overwritten.
- Focus mode; native Edit and Quit menus; minimum window size.
- Emacs movement, mark/region, kill-line/word/region, copy-region, session kill
  ring, consecutive kill coalescing, yank and yank-pop; native undo retained.
- Editor search (C-s), explicit library save (C-x C-s), page movement.
- Embedded CMUdict with perfect-rhyme and assonance indexes, syllable filtering,
  paged results, alternate pronunciation counts, dictionary stress, and marked
  estimates for unknown words. CMU license bundled.
- TachyonFX buffer-to-GPUI decorative accent.

- Native imports for UTF-8 text, Markdown, ChordPro, and Verse JSON; text,
  Markdown, and full-library JSON exports through native dialogs.
- Stable draft identities and backward-compatible loading; persisted checkpoints,
  automatic session versions, preview, and restoration that preserves current text.
- Debounced autosave and close-time flush, OS process locking, prior-good backup,
  external-change detection, explicit backup recovery with archived original bytes.
- Refactored rendering into src/ui.rs; models/storage and transfers have separate
  modules. Native File menu and export-format bar.

- Catalog search across titles, manuscript text, and tags; combined song/poem,
  favorites, archive, and tag views; recent-writing and alphabetical sorting.
- Normalized tag metadata, favorites, reversible archiving with read-only archived
  manuscripts, and form changes that checkpoint the prior kind. All metadata is
  backward-compatible, persisted, and retained by JSON backup/import.
- Filter empty states, filter reset for new/imported/restored drafts, and a compact
  sidebar that reserves result space and collapses tag browsing after selection.

## Evidence

- Twenty-seven Rust tests pass. Native development bundle builds successfully.
- Native focus toggle checked in the first app version.
- Native keyboard verification in /tmp/VerseEditTest.app with the disposable
  /tmp/verse-emacs-native.json library: C-a, C-k, C-y, C-space, C-f, C-w, M-y,
  and C-g. A complete kill/region/yank/cycle/cancel round trip restored
  `🎵 river moon\nSilver rain\nAnother morning` byte-for-byte on disk.
- Final native word-desk QA: ocean → motion/lotion/notion; two-syllable
  filtering; vowel echoes; page 37–72 of 1,058 matches; collect motion → C-y
  insertion → native undo; C-s search produced 1/1 for river; C-x C-s saved.
- Compact window QA found a collapsing rhyme area; corrected with a minimum
  results height and a scrollable word desk. Verified results remain visible and
  rhythm/help remain reachable by scrolling. Search control SVG icons are embedded.
- Native app startup resolves component action names. A discovered mismatch
  between exported-but-unused MoveToStartOfLine and the handled MoveHome action
  was fixed, together with the equivalent MoveEnd mapping.
- CUA injected physical keycodes follow the host's active layout. In the native
  check, physical ctrl+n delivered ctrl+k; ctrl+o delivered ctrl+y; ctrl+e delivered
  ctrl+f; ctrl+t delivered ctrl+g. The app binds logical Emacs keys normally.

## Native workflow evidence (2026-11-15)

- Isolated workflow build: /tmp/verse-workflow.RdzFW1/VerseWorkflowTest.app.
  Its library path is compiled in by the workflow-test feature, so app restarts
  stay isolated. The reproducible builder is scripts/native-workflow-test.sh.
- Saved the original song, replaced it with an alternate chorus containing an
  emoji, saved another version, previewed the earlier version, and restored it.
  On-disk checks confirmed the original body and the alternate history body.
- Native Markdown import created a second draft with title, café accent, line
  breaks, and trailing newline intact; the source file remained byte-identical.
- Native text export /tmp/verse-workflow.RdzFW1/poem-export.txt matched the poem
  body exactly. Native full-backup.verse.json matched the entire working library,
  including both drafts and saved versions.
- A separate reader app opened the same library while the writer held its lock.
  It showed a viewing-only banner and blocked text replacement. Both isolated
  apps were quit; the desktop inventory no longer showed them running.
- Early QA used a runtime environment override, which was lost on a desktop
  relaunch. One checkpoint was added to the default sample song without changing
  its text. The test builder now embeds its own library path and uses unique app
  identities; do not use environment-only isolation for desktop workflow QA.

## Native catalog evidence (2026-11-15)

- Isolated app /tmp/verse-workflow.fKmSTD/VerseWorkflowTest.app, embedded library
  /tmp/verse-workflow.fKmSTD/library.json; no real library was used for these checks.
- Starred the song and verified Favorites shows one draft. Entered repeated/mixed
  case tags; sidebar and disk showed exactly Nature and album one.
- Searched body text silver with Songs (one match) and Poems (zero matches plus
  clear-filter empty state). Browsed tag counts, selected tags, and switched sorting
  to Title A–Z; Café windows appeared first.
- Archived the active song, saw it in Archive beside the pre-existing archived
  poem, then restored it. Switched song → poem → song and retained both prior forms
  in history. On disk the original body and catalog-song identity were unchanged,
  favorite/tags survived, and the unrelated older page stayed archived.
- Relaunched the isolated app and confirmed metadata persisted. Compact QA exposed
  an overly small result list; corrected using a minimum list height, scrollable
  sidebar, and automatic tag-picker collapse. Rechecked the compact layout.
- Final Rust tests: 27 passed. Catalog cases exercise search/filter composition,
  Unicode, normalization, metadata defaults, and archive serialization retention.

## Remaining work toward the actual product

1. Extend history with writer-supplied checkpoint names and better comparisons.
   Native recovery/failed-save/close-dialog QA remains beyond the tested model
   cases. Move large library commits off the UI thread if profiling shows pauses;
   commits currently debounce typing but serialize/sync on the main thread.
2. Ordered collection shelves are implemented. Refine richer collection management. First-run onboarding and a reopenable
   keyboard guide are implemented. Catalog search,
   tags, favorites, archive/restore, sorting, and filter empty states are complete.
   Keyboard result selection and focus shortcuts for catalog navigation are complete.
3. Add melody/recording capture. Song section/chord tools and poetry practice
   guides, persistent personal readings, meter exploration, sound observations, and
   form analysis are implemented; richer musical notation remains future work.
4. Practical Emacs editing is refined: preferred columns for marked/unmarked
   motion, bounded repeat counts, stanza/section navigation, and Unicode-aware
   character editing. Full Emacs emulation is outside the current scope.
5. Add accessible labels and keyboard navigation for app controls. Refactoring
   into view functions is complete; maintain that separation as the UI grows.
6. Refine responsive spacing. Rosewood dark/light/system themes are implemented. Writing typography preferences
   and reduced motion are implemented. Continue with
   app icon/packaging, and verify all supported targets. Current runtime QA is
   macOS only; do not claim Linux/Windows verification.
7. Assess optional AI/collaboration only after core local writing workflows are
   solid; no provider accounts or API integration are currently configured.

## Workspace

No git repository or beads database was present initially. The beads skill says
humans initialize databases, so no database was created. Progress is kept here.
Dependencies are pinned through Cargo.lock. No remote publication was performed.

## Song structure and poetry guides — 2026-11-15

Added manuscript section/stanza outlines, jump navigation, numbered section
insertion, movement/repetition, chord collection/insertion, semitone transposition
with slash basses/key markers and enharmonic spelling, and ChordPro export.
Changes preserve native Undo and prior versions. Custom fingering diagrams block
transposition; unknown chord suffixes remain untouched. Poetry tools offer free,
haiku and sonnet practice with estimated syllable targets, without scoring poems.
Form-guide choice is session UI state. ChordPro metadata is excluded from meter.

Validation: 37 tests pass, formatting passes, normal macOS bundle rebuilt.
Isolated native app at /tmp/verse-workflow.iGPNJ6 verified Am→Bbm, G/B→Ab/C,
key changes, unchanged lyrics, exact native Undo, Verse 2 insertion, section
movement, and 5/7/5 guidance at compact size. Test app shut down afterward.
ChordPro serialization/import is covered by tests; its new native save-menu
entry has not had a separate end-to-end dialog check. Regular bundle uses default
features, with no disposable test library embedded.

## A welcoming entrance — 2026-11-15

Added a first-run welcome page with song/poem creation, sample exploration,
import, and three original optional openings. Openings create separate drafts;
existing manuscripts are preserved. Dismissal commits the seed library so the
welcome page does not recur on subsequent launches. Existing libraries open
straight into the editor. The header ? button and Help menu reopen the guide.
Added native File-menu new song/poem and ⌘N/⌘⇧N shortcuts. The scrollable guide
explains Emacs notation/commands, native Undo/history, offline tools, and export.
Esc returns focus to the manuscript. First-run QA can use the workflow-test
script's --first-run option; it retains the original fixture under another name.

Validation: native isolated app /tmp/verse-workflow.BHC8px verified missing-library
welcome, Escape dismissal, separate prompt draft, new poem via native File menu,
relaunch bypassing welcome with all five drafts retained, correct compact card
wrapping and guide scrolling, and the layout-aware new-poem shortcut (the host
uses Colemak; physical J produces logical N). Both test runs shut down cleanly.
37 model tests and formatting checks pass. Normal bundle rebuilt without test
features or the embedded fixture path. Keyboard focus/VoiceOver for every custom
control still needs work; do not claim full accessibility support.

## Keyboard routes — 2026-11-15

Added ⌘L library search, ↑/↓ highlighted candidates in current filtered order,
Return open/focus manuscript, Esc return without opening, ⌘1 manuscript, and
⌘2 word desk. Candidates retain draft identity and scroll into view; empty
results leave the current writing open. The root routes reveal the needed UI
from welcome/focus mode. Added File-menu equivalents and guide entries.
Fixed existing-library startup with no focused control, which previously left
menu actions disabled until a click. Search-result keys use the more specific
CatalogSearch > Input predicate so native cursor movement does not swallow them.
Emacs movement remains available in the search field.

Validation: 38 tests pass, including displayed-order navigation boundaries.
Isolated native app /tmp/verse-workflow.MBncMk verified shortcut search on launch,
candidate highlight without opening, scrolling to result 18, Return opening
that poem for editing, word query focus, empty-search handling, Escape return,
and ⌘1 return. Saved-file assertions confirm only draft 18 changed with intended
edit markers and all other 17 manuscripts stayed exact. Native host Colemak
requires physical U to send logical L. Test app shut down cleanly. Full Tab/
VoiceOver coverage for custom controls remains unfinished.

## Comfortable writing preferences — 2026-11-15

Added a native-menu/⌘, preferences panel: serif/sans/mono manuscripts, six sizes
from 16–28, three line spacings, live preview, restore defaults, and reduced motion.
Preferences are additive library data with legacy defaults and bounded layout
values; current_library preserves them through edits, backups, and recovery.
Draft import keeps the receiving library's preferences. Changes use existing
atomic/locked saving, preserve draft text/history/timestamps, and are unavailable
in viewing-only libraries. Reduced motion bypasses TachyonFX processing and
its frame scheduling. Opening-accent processing ends after its startup window,
avoiding a partially faded static accent when motion is re-enabled later.

Validation: 41 tests pass, adding legacy/partial-default migration, bounded
preferences, and durable save/reopen with unchanged manuscript/history. Isolated
native app /tmp/verse-workflow.HQRPbU verified ⌘, panel, 28-point mono/open spacing,
compact wrapping, reduced-motion selection, retained typography/selection after
relaunch, preview scrolling, and Restore defaults. File inspection confirmed exact
Unicode text and no added history. Both test runs shut down cleanly. Normal bundle
rebuilt without the embedded test-library path. This does not claim system-wide
reduced-motion detection, a light theme, or full accessibility coverage.

## Right manuscript gutter — 2026-11-15

The user replaced the broad app goal with: “place a gutter to the right of the
song / draft text area and in that gutter for each line put the syllable count
and the rhyme type.” Audio reference work was stopped before any audio edits.

Implemented a 132px right gutter in the shared song/poem manuscript view. Every
logical line receives a syllable count and end-rhyme classification: perfect,
vowel (assonance), repeat, none, unknown, or — for non-lyric lines. Counts retain
alternate-pronunciation ranges and ~ estimates. Dictionary comparisons span the
current manuscript and exclude chords/section metadata. Soft-wrapped lines get
one label at their first visual row. The sibling canvas reads current editor
text during paint and uses actual input line positions for wrapping/scrolling.
A deferred editor observation invalidates the parent gutter for live updates.

Vendored the pinned gpui-component 0.5.1 under its Apache license, with only a
read-only InputState::visible_line_positions accessor. This avoids estimating
wrap heights or replacing the native editor/undo/keybindings. The extension and
upstream provenance are documented in vendor/README.md.

Validation: 44 tests pass, including logical/trailing/blank/section lines, all
rhyme classifications, alternate pronunciations, ending changes, and real
CMUdict mind→moon regression coverage. Isolated native test
/tmp/verse-workflow.19cNNx verified long-line wrapping, multi-page scrolling,
compact resize, live syllable updates, and immediate vowel→none update after
editing. Fixed a stale captured-annotation refresh found during native QA.
The test app shut down cleanly. Regular desktop bundle rebuilt without the
embedded test-library path. Gutter annotations stay outside manuscript content.

## Cursor-driven word desk — 2026-11-15

Empty/whitespace-only word-desk queries now resolve to the Unicode word under
the manuscript caret. Typed searches retain priority. The field stays empty
while following the cursor and an “At cursor” label identifies the effective
word; whitespace/empty manuscripts show guidance. Removed the initial hardcoded
light search. Effective query changes invalidate the existing rhyme cache and
reset pagination; editor observation supplies cursor-motion updates.

Validation: 45 tests pass, with coverage of Unicode byte offsets, apostrophes,
word boundaries, spaces, out-of-range positions, and explicit-query precedence.
Isolated native app /tmp/verse-workflow.pwLrhp verified light→moon movement,
stone override while moving the manuscript caret, and clear-to-follow behavior.
The two-line manuscript remained unchanged. Test app shut down cleanly.

## Explicit manuscript line types — 2026-11-15

Added shared LineType (Lyric, Structure, Blank, Directive) and ManuscriptLine
(row, exact byte range, original text, derived type) in src/manuscript.rs. Whole
bracket-enclosed lines are Structure regardless of case, arbitrary label, empty
label, or chord-like spelling. Inline chord placements remain Lyric. Typing
reclassifies immediately without changing the manuscript or storage format.

Gutter annotations now use Option entries: Structure, Blank, and Directive rows
have None, so the canvas paints no label while retaining their editor positions.
Syllable/word/stress/rhyme analysis, section headings, chord collection, and
transposition share the line classification. Standalone [Am] is structure per
the user's rule and stays unchanged during transposition; inline [Am]lyrics
continues to transpose normally. Updated earlier chord-only section assumptions.

Validation: 49 tests pass. New coverage includes arbitrary/case-insensitive/
empty/nested bracket labels, inline/malformed bracket cases, Unicode byte ranges,
trailing/blank rows, no structure pronunciation or rhyme contribution, and
structure names protected from chord transposition. Native isolated verification
at /tmp/verse-workflow.pwLrhp showed empty gutters for [verse], [chorus], a custom
label, [Am], blanks, and {key: Am}, while inline-chord lyrics retained aligned
annotations. Live light→[light] conversion removed its gutter entry and changed
the remaining night line from perfect to none immediately. The test app shut
down cleanly. Normal desktop bundle rebuilt without the embedded test path.

## Desktop chord annotation layer — 2026-11-15

Reviewed LyricStudio at an explicitly desktop-sized viewport after the user
corrected the initial mobile view. Its desktop example places chord labels above
lyrics. Replaced Verse's inline insertion workflow with a separate ChordAnchor
layer (UTF-8 offset and symbol) saved with Draft and Snapshot. The native editor
shows plain lyrics; a non-editing canvas paints chord labels above exact native
glyph positions, with reserved vertical space when a chord layer exists.

Legacy songs/ChordPro imports decode recognized inline notation into the layer;
whole bracket-enclosed structure lines remain structure. Chord placement/replacement
at the manuscript caret and per-anchor removal never add lyric text. Transposition,
section movement/repetition, portable ChordPro export, library backups and version
restoration preserve annotations. Ordinary edits rebase anchors; remembered
text/chord states restore their positions during native text Undo. Chord-only
changes use History for restoration. Updated the library schema to 2 (accepting
legacy 1/unversioned), so older builds reject rather than discard chord data.
Added a second read-only vendored editor accessor for exact anchor glyph positions.

Validation: 53 tests pass, covering Unicode extraction/rebasing, cursor mapping,
ChordPro round trips, legacy/saved-version migration, history restoration, and
section reorder/repeat. Native isolated test /tmp/verse-workflow.pwLrhp verified
clean lyrics with six imported overlays, edit tracking and native Undo, adding
Em7 above a word without changing text, wrapped-line positioning at compact
width, seven-chord transposition, and individual removal. Saved-file assertions
verified exact plain lyric text, six transposed anchors, and a retained seven-
chord version. The isolated test app shut down cleanly. Regular app rebuilt.

## Keyboard chord insertion at lyric words — 2026-11-15

Added ⌘K and File → Place chord at word… for an editable song manuscript word.
A focused quick-entry bar locks draft identity, body, word-start anchor, and
original caret while the chord input has focus. Enter validates and places or
replaces the annotation, then restores the caret. Escape cancels. Existing
chords prefill. Confirmation revalidates kind/body/access against stale targets.
Structure/blank/directive rows, word gaps, poems, archive/read-only state, and
non-manuscript focus are guarded. Song tools close to prevent duplicate input
entities. Enter/Escape are scoped to ChordEntry > Input; Control-K is unchanged.

Validation: 54 tests pass, covering Unicode word targets, apostrophes, bounds,
whitespace, punctuation, valid line types, song kind and word-end caret rules.
Native isolated test /tmp/verse-workflow.pwLrhp verified actual ⌘K (host Colemak
physical N), structure guard, river target from its middle, invalid chord error,
Enter placement, prefilled Am7, Escape cancellation, restored ri|ver caret,
native text Undo and poem guard. Saved-file assertions confirm exact original
song/poem text and one Am7 at the UTF-8 river word-start offset. Test app shut
down cleanly. Normal desktop bundle rebuilt without embedded test library.

## Floating key-aware chord picker — 2026-11-15

Replaced the chord entry bar with a centered native GPUI popup over the desktop
editor. Fuzzy matching searches chord symbols, quality names and inversions;
arrow keys/Tab select, Enter places and Escape/backdrop click cancel. The song's
key directive narrows suggestions by chord tones, with natural and harmonic
minor support. A key picker updates the directive while preserving the target
word and caret. All chords permits borrowed/custom choices, and existing
out-of-key annotations remain available. Navigation dismisses stale popups.

Validation: formatting and all 59 tests pass. Native isolated desktop testing
verified cmj7 → Cmaj7, placement over river in Unicode lyrics, setting D minor
on an unkeyed song, narrowed A7 suggestions and placement after the new key
directive. Saved-file assertions verify unchanged lyrics and exact chord
anchors (15 and 10 bytes respectively). The isolated app exited. Normal macOS
bundle rebuilt and checked to exclude the isolated library path.

## Help card wrapping — 2026-11-15

Fixed Song/Poem instruction overflow in the Help screen. GPUI's flexible
measurement allowed text to wrap beyond its final card bounds. The two-column
row now gives cards and instruction text definite widths derived from the
current desktop viewport, content cap, padding and gap; text height cannot
shrink into the button. Native before/after verification at wide and minimum
desktop widths confirms complete instructions inside both boxes, including
resizing back to the wide view. Formatting and native bundle build pass.
Used the actual native view as the regression check for this layout-only fix.
Updated Verse is running with Help open.

## Keys belong to song metadata — 2026-11-15

Moved song keys out of the manuscript into a positioned metadata layer. The
key picker no longer edits lyric text or moves the caret. A readable key label
appears beside the song status above the title. Library format 3 migrates
existing key directives (including saved versions) and maps chord positions
through the removed lines. Key changes within a song are retained separately.
Migration uses the existing atomic save and backup path; older builds reject
the new format rather than discard metadata. ChordPro interchange encodes and
extracts directives, while plain text/Markdown remain clean. Transposition,
section operations, version restore and native text Undo retain song keys.

Validation: all 63 tests and formatting pass. Added regression coverage for
Ebm migration with Unicode lyrics/chord offsets/history, metadata-only key
changes, saved-version restoration, modulations, transposition, text editing,
and clean exports. Isolated native app showed E♭ minor above the title and no
key line in the editor; the chord stayed above river. Saved-file assertions
confirmed schema 3, separate key metadata, exact clean lyrics and chord anchor.
Normal desktop bundle rebuilt without the isolated test-library path.

## Fixed gutter columns and rhyme scheme — 2026-11-15

Replaced the combined annotation string with typed syllable/rhyme/scheme fields.
The native gutter and its header share fixed column widths (48/62/42 logical
pixels plus padding); each painted cell clips independently. Added scheme
letters in first-occurrence order across the draft, using exact pronunciation
endings. Repeated endings share letters, vowel-only echoes remain separate,
unknown pronunciations show a dash, and groups beyond Z use AA/AB/etc. Alternate
pronunciations prefer the ending supported by the most other lyric lines.
Structure, blank and directive lines neither receive entries nor influence
comparisons. Existing native layout/scroll positioning remains in use.

Validation: 66 tests pass, covering ABAB with the full dictionary, alternate
pronunciations, repeated words, unknown endings, section exclusion, edits and
letters beyond Z. Formatting and desktop bundle build pass. Native screenshot
verified aligned count/rhyme/scheme columns including a 10–11 count range,
A A B B for chair/hair/rain/again, and no structure-row entries. Updated app
reopened with the user's writing preserved.

## Compact gutter and visibility shortcut — 2026-11-15

Shortened headers to SY / RY / SC and reduced the fixed gutter from 172 to
130 logical pixels. Added ⌘⇧G and File → Toggle rhyme gutter; hidden gutters
remove both header and annotations and return their width to the manuscript.
Visibility saves with writing preferences, defaults to visible in legacy
libraries, and appears in the Help keyboard guide. Read-only libraries may
toggle the view for the session without saving.

Validation: all 66 tests pass, including durable preference save/restore with
gutter visibility disabled. Formatting and native desktop build pass. Native
keyboard testing verified hide and show, reclaimed manuscript space, restored
aligned columns, and the short headers. Updated app remains running with the
gutter visible.

## Rhyme symbols — 2026-11-15

Replaced the RY words with = (perfect), ≈ (vowel echo), ↺ (repeat), ? (unknown)
and — (unmatched), with a legend in Help and README. Per the user's correction,
retained the previous 130px gutter and its column padding rather than the
temporarily tighter 76px layout. Native bundle build/formatting pass; on-screen
verification confirms = and ≈ align with the existing SY and SC values.
Updated desktop app is running.

## Tight symbol gutter — 2026-11-15

Reduced the actual gutter width from 130 to 76 logical pixels (42% narrower),
with fixed 36/18/18 columns and 2px edge padding. Retained rhyme symbols and
SY/RY/SC headers. Formatting/build pass; native screenshot confirms the narrow
gutter, readable 10–11 count range, and aligned symbols/scheme letters. Rebuilt
and reopened the desktop app.

## Structure keyboard flow and Emacs undo/redo — 2026-11-15

Reviewed Final Draft's official element-shortcut workflow and GNU Emacs undo
bindings. Added Command-Option-1 through 6 for Verse, Chorus, Bridge,
Pre-chorus, Intro and Outro, scoped to the editable song manuscript. Commands
replace a blank/structure line or insert above the current lyric line, then
leave the caret below the heading; verse numbering follows existing sections.
Added a Structure menu and Help/README shortcut reference. Existing click
controls still append sections. Poems, archive/read-only drafts, non-editor
focus and open chord pickers are guarded.

Added Control-underscore and C-x u aliases for undo, and Control-question-mark
(Control-Shift-/) plus C-M-_ for redo, using native input history. C-/ and native
Command-Z/Shift-Z remain available; Control-Y remains yank.

Validation: all 68 tests pass, including current-line insertion, Unicode bounds,
blank/structure replacement, all six types, numbering, cursor placement and
chord/key preservation. Native isolated app verified Command-Option-2 insertion,
C-/ undo, C-? redo, C-_ undo and C-M-_ redo. Saved-file assertions confirm exact
lyrics, inserted Chorus, Ebm metadata and the river chord anchor after redo.
Formatting and desktop build pass; normal bundle excludes the test library.
Updated real Verse app reopened with the Structure menu available.

## Direct Command-number structure bindings — 2026-11-15

Per user correction, Command-1 through Command-6 now insert structure lines.
Moved manuscript/word-desk navigation to Command-Option-1/2. Updated Help and
README. Checked the binding table for conflicts, formatting passes, desktop
bundle rebuilt and the updated real app reopened.

## Keyboard fuzzy rhyme picker — 2026-11-15

Added Command-R and File → Insert rhyme at cursor… for songs and poems. A
floating popup snapshots the word desk's source, rhyme mode, syllable filter
and complete result list (including later pages). Independent fuzzy input
ranks exact/prefix/substring/subsequence matches. Arrows or Tab/Shift-Tab select;
Enter inserts at the saved manuscript caret. Escape, Control-G and backdrop
click cancel. Insertion is a native editor edit supporting undo/redo, without
replacing surrounding text or adding spaces. Draft/body/access validation and
navigation dismissal protect stale targets. Structure/directive rows are guarded.
Added Help and README guidance.

Validation: all 70 tests pass, including fuzzy ranking, later-page results,
case folding, empty/unmatched queries, Unicode insertion and invalid targets.
Native isolated verification opened the 311-result light rhyme list, filtered
nght, selected knight using Down and inserted with Enter at a saved caret after
emoji/Café while the desk search had focus. Native undo/redo and unmatched
Enter/Escape were exercised. Saved-file assertions confirm exact inserted text,
unchanged Ebm key metadata and rebased carries chord anchor. Formatting and
normal desktop bundle build pass, with no embedded test-library path.
Updated real Verse app is running.

## Suno clipboard export — 2026-11-15

Added Export… → Clipboard for Suno and File → Export to clipboard for Suno.
Copies the current manuscript as plain text for Suno's Lyrics field: bracketed
section labels/custom cues and lyrics, with section/stanza breaks. Converts
imported ChordPro section directives to bracketed cues. Omits the title,
key/tempo/artist/other metadata and chord annotations; no editor gutter data is
included. Does not mutate/truncate the manuscript. Empty output leaves the
clipboard unchanged. Available for poems and read-only/archived drafts too.
Updated Help and README. Reviewed Suno's official structure-label guidance.

Validation: all 73 tests pass, covering custom/standard cues, metadata/chord
exclusion, ChordPro section conversion, Unicode, poems, line endings, empty
output and unchanged source data. Native isolated clipboard round-trip copied
the fixture and pasted into an empty manuscript. Screenshot and saved-file
assertions confirm exact lyrics/cues/blank lines with no metadata/chords/title;
source lyrics, Ebm key and chord annotation remain unchanged. Formatting and
normal desktop bundle build pass without an embedded test-library path.

## Manuscript typeface and installed-font picker — 2026-11-15

Bundled unmodified Courier Prime Regular (SIL OFL 1.1, official Google Fonts
source) as the new fixed-width manuscript default. Embedded font registration
makes it available offline without installation; included license in the macOS
bundle and source/checksum attribution in assets/README.md. App/title/sidebar
typography remains independent.

Replaced serif/sans/mono switches with a searchable installed-font selector,
quick Courier Prime/Menlo/Courier New choices, immediate manuscript/preview
updates, saved family names and Courier Prime fallback for unavailable fonts.
Legacy explicit sans/mono choices migrate to stored names; the previous default
serif now resolves to Courier Prime. Restore defaults returns to Courier Prime.
Updated README and corrected the preferences return-to-manuscript shortcut.

Validation: all 74 tests pass, covering default/legacy migration, custom names,
normalization, missing-font fallback and durable preference save without draft
or history changes. Native isolated check verified fixed-width Courier Prime,
searching installed fonts, Enter applying Menlo, chord/gutter alignment and
Menlo surviving restart. Saved-file assertions confirm unchanged manuscript,
Ebm key, river chord anchor and empty history. Formatting and normal desktop
build pass; bundle contains the font license and excludes the test-library path.

## 2026-11-15 — passage scratches

Implemented selected-passage alternatives with independent autosave and an explicit ready state.
⌘⇧D creates; ⌘S saves/marks ready; ⌘Return returns; ⌘⇧P opens fuzzy picker;
Enter auditions full manuscript without mutating the canonical editor; ⌘⇧Return keeps.
Focused scratch editor uses manuscript font and existing Emacs/native undo bindings, with nearby
source context. Names are editable. Scratch menu, manuscript button and Help document the workflow.
Conservative UTF-8 anchors rebase only outside edits; overlapping changes show a comparison and
require explicit selection retargeting. Adoption creates a history checkpoint, uses native UTF-16
replacement, rebases chord/key metadata, and reanchors sibling alternatives. Undo returns the original.
Schema 4 persists scratches outside version snapshots, so restoring history does not erase alternatives;
full library backups/imports carry them. Invalid persisted anchors and duplicate scratch IDs are rejected.

Validation: 78 tests passed offline (Unicode selection, pure previews, outside edits, ambiguous/changed
sources, reuse after adoption/undo, restore survival, round trip and invalid persistence included).
Native isolated library test exercised selected “river” after “Café”, creation/editing, ⌘S ready,
fuzzy “slvmn” → “silver moon”, full manuscript preview, return/cancel, explicit Keep, C-/ undo,
changed “ocean” conflict comparison and explicit retarget preview. Saved JSON verified scratch-ready
state, original history, unchanged audition source and Ebm metadata. Found removed-picker focus issue;
preview/conflict now track/focus a surviving view handle; picker scrolling tracks keyboard selection.

Normal bundle rebuilt and safely restarted. Verified schema 4 migration leaves all real-library draft IDs, titles, manuscript text, chord/key metadata and histories unchanged.

## 2026-11-15 — floating incremental manuscript search

Replaced the full-width search row with an opt-in, 22px-high translucent search
badge alongside the caret for manuscript and scratch editors. Absolute/deferred
anchoring avoids all reflow; the badge follows the current match and contains a
search icon, compact query and match count. Typing finds from the starting caret;
C-s repeats forward and wraps, C-r backward, Enter/Shift-Enter also navigate,
Escape/C-g hides highlights and returns to editing at the match.

Cause of swallowed repeat: the query is itself a non-searchable InputState whose
Search action returned without propagation. It now propagates to a Search handler
on the panel; repeating Search while editor-focused defers advancement to avoid
nested entity borrowing. Native isolated test confirmed 1/3 → 2/3 → 3/3 → 1/3 via
C-s, 1/3 → 3/3 via C-r, C-g exit, reopening, Unicode Café → 1/1, no match → 0/0,
and unchanged manuscript/gutter positions throughout. No edits or new history
were created. The application suite passes 78 tests. The vendored component is a
patched dependency rather than a workspace member, so its own dev tests cannot
be invoked with root `cargo test -p`; native testing covers the real dispatch seam.
Help, README, and vendor change notes updated.

Normal bundle rebuilt and safely restarted with floating search. Verified the complete real library JSON is unchanged after restart.

## 2026-11-15 — consistent floating interface

Introduced one shared `gpui_component::floating` surface/palette and `src/floating.rs`
helpers for anchoring, compact query inputs, quiet controls and focus restoration.
Search uses the shared surface. Newly created search fields default to floating search.
Chord/rhyme/scratch pickers are compact translucent caret-anchored overlays with
soft borders and quiet selection rows, without centered modal dimming. Popovers snap
inside the window. Export is now a trigger-adjacent vertical menu; notices and storage
messages stack above the page, preserving manuscript layout. Storage/recovery messages
remain persistent/actionable. Component popovers, dropdowns and menu/list state colors
use the same tokens. Escape/C-g and outside-click close export and restore writing focus.
Writing picker keyboard behavior and editing operations remain unchanged.

Recorded future UI requirements in AGENTS.md and README: all app-owned transient UI
must use the shared floating surfaces, not layout-changing bars or black search boxes.
Native OS dialogs remain platform-owned. Temporary workflow-test panic instrumentation
was removed after verifying there was no app panic (stale computer-use app handles were
refreshed by bundle ID). Native checks verified rhyme filtering/Escape, chord picker,
scratch picker/outside dismiss, export menu/Escape/focus return, searchable font dropdown,
and an isolated external-library-change warning plus notice. No manuscript/history/metadata
changes were persisted by the checks. Final offline suite: 78 passed; normal bundle built.

Updated normal Verse safely restarted. Complete real-library JSON verified unchanged.

## 2026-11-16 — compact draft rows

Replaced the library's kind/title/tag blocks with 36px single-line rows. Songs
show an embedded musical-note SVG; poems show a matching quill SVG. Titles
truncate with ellipsis, favorite stars remain inline, and full title/form/tags
appear on hover. Existing selection, keyboard candidate highlighting, sorting,
filters and click handlers are preserved. Normal macOS bundle builds offline.
This is a reversible presentation-only change; no new tests added.

Native screenshot verified compact song/note and poem/quill rows after safe restart. Complete real library remains unchanged.

## 2026-11-16 — next word settings popup

Moved Perfect/Vowel echoes and the Any/1/2/3+ filter controls out of the word desk
into a compact gear-triggered popover beside its query field. Uses the shared
translucent floating component styling and a bundled monochrome gear icon.
Syllables use a native GPUI Component slider with four snapped integer stops;
slider events and keyboard arrows/Home/End update the existing dictionary filter
and reset pagination immediately. A small read-only summary shows active filters.
Esc, C-g, close button and outside click dismiss; switching panels closes the
popup and keeps focus valid. Values remain selected when reopening during the
session, matching the previous filter lifetime. Help and README updated.

Native isolated verification: Perfect/Any moon query had 129 matches; clicking
stop 2 gave two-syllable results; Right moved to 3+, Vowel echoes updated results;
C-g closed, reopening retained mode, Home/Right selected 1 and showed one-syllable
results. Cmd-, panel switching dismissed the popup and restored manuscript focus.
Test library manuscript/metadata/history unchanged. Existing suite: 78 passed.

Normal bundle safely restarted; gear visible and old inline controls removed. Complete real-library JSON unchanged.


## Poetry line inspector — 2026-11-16

Delivered ⌘⇧I: shared translucent caret popup with Reading, Meter, Sound, and
Form tabs. Word-occurrence pronunciation/stress choices update the gutter and
save with drafts/history (schema 5). UTF-8 anchoring follows unchanged words and
unique moved lines, drops changed words, and restores readings with native undo.
Optional foot/length exploration marks uncertainty; phonetic observations cover
internal rhyme, initial consonants, stressed vowels, and repeated words across
a line or selection. Free, 5/7/5 practice, English sonnet, villanelle, sestina,
and validated custom guides provide clickable observations without grading.

Validation: 90 offline tests pass, including metadata migration/validation,
Unicode rebasing, repeated-word safety, selected pronunciation rhyme behavior,
form/refrain/end-word checks, and phonetic groups. Isolated native QA confirmed
per-occurrence pronunciation and changed gutter counts, meter selection,
alliteration/vowel groups, custom form saving, reopen persistence, and changing
a word then Emacs undo restoring its personal reading. Help and README updated.

Normal macOS bundle rebuilt and opened. Real-library comparison confirmed all
preexisting writing and metadata unchanged after loading the updated app.


## Ordered collections — 2026-11-16

Added named, described sidebar shelves with shared draft references, mixed
song/poem contents, explicit membership controls and up/down arrangement.
Collection browsing and keyboard catalog navigation follow saved order. The
floating editor uses the shared surface and window snapping, Escape/C-g,
⌘Return saving, and restores writing focus. Text/Markdown/clipboard exports
include collection title, description, and pieces in order. Schema 6 adds safe
empty defaults to older libraries; backup imports remap both shelves and draft
identities while preserving shared membership. Removing membership never
removes a draft. Archived members remain in shelves and export.

Validation: 93 offline tests pass, including ordered export, shared draft edits,
legacy migration, invalid references/repeated membership rejection, and backup
import identity remapping. Isolated native QA verified shelf creation, description,
adding a song and poem, reordering the sidebar, Escape dismissal, and collection
clipboard/export controls. Help and README describe the workflow.

Final normal bundle opened with the new shelf popup ready. Schema 6 migration
verified against a pre-restart copy: all drafts, history, annotations, and
preferences unchanged; new collections default empty.


## Rosewood / Ember and Porcelain — 2026-11-16

Applied the supplied sixteen-role dark and light palettes through shared semantic
colors, including application/recessed/manuscript/raised surfaces, foregrounds,
borders, focus, selection, and status colors. Removed hardcoded green styling
from app views, manuscript annotations, custom canvas gutter paint, opening
accent, controls and floating surfaces. Vendored floating components now accept
a live host palette, including font menus and the small search badge.

Preferences offer Ember, Porcelain, and System. The selection persists without
changing manuscripts/history, defaults to dark for older libraries, and System
observes native appearance changes. Native isolated QA visually checked both
palettes, immediate switching, system-dark resolution, light font dropdown and
export popup. All 93 offline tests pass; durable preference round-trip coverage
now includes Light appearance.

Reopened the isolated app and visually verified saved Porcelain startup.
Normal bundle rebuilt and opened on Ember with appearance controls visible.
Real library comparison confirmed manuscripts, versions, collections, and
previous preferences unchanged.


## Practical Emacs editing and passage motion — 2026-11-16

Kept scope to editing and motion. Marked/unmarked C-n/C-p share the same visual
row/column goal; native Shift-Up/Down now uses it too. Added C-u numeric/negative
counts for existing movement, deletion, kills, typing and undo/redo. Counts
consume once, cancel with C-g or unrelated controls/focus changes, and cap at
10,000. Repeated text and kills use a single native replacement/history edit.
Character operations retain combined accents and joined emoji. Copy-region
clears the mark; clipboard fallback enters the ring; yank-pop stays restricted
to the immediate preceding yank. Standard deletion/undo remain available in
component-owned input fields such as the font picker.

M-{ / M-} moves by stanza boundaries; C-M-p / C-M-n visits bracketed section
headings, including verse, chorus and custom labels. These motions use derived
line types and support marked selections and counts. Help/README updated.

Validation: 99 offline tests pass. Native isolated manuscript checks verified
column 7 across long/short/long lines with and without a mark; region kill kept
the correct anchor; C-u 3 typing and C-g cancellation; previous/next stanza;
previous/next section; counted two-line kill and exact yank restoration;
yank-pop replacing only its insertion; and native Emacs undo restoration.
Item 6 (accessibility/release polish) remains separate.

Final normal bundle opened. Native font-picker backspace also verified after
editing-action routing changes. Real library comparison: all writing, history,
annotations, collections and preferences unchanged.


## Attached performance directions — 2026-11-18

Added schema-7 line metadata for stage/performance directions, including automatic
migration of colon-delimited bracket headings in drafts and saved versions.
Ctrl+; opens a caret-anchored shared floating editor; Command+Return saves and
Escape/C-g dismiss. Deferred popup surfaces own their keyboard listeners.
Directions render as smaller muted italic noneditable annotations with independent
single spacing, preserving manuscript leading, lyric gutter alignment and motion.
Text/Markdown/ChordPro/Suno and collection output restore bracketed directions;
complete-line clipboard selections include directions, partial selections stay literal.
Bundled Courier Prime Italic under the existing OFL license.

Validation: 107 offline tests pass, covering migration, UTF-8 anchors, repeated
section moves, line edits/deletion, persistence/history, copy ranges and exports.
Native layout verified single-spaced directions and aligned lyric gutter.
Installed build verified Ctrl+; opening and Command+Return closing the popup.
Updated /Applications/Verse.app and reopened it. Before subsequent user edits,
all six real drafts and saved versions reconstructed byte-for-byte from migrated
metadata; collections and preferences were unchanged. Pre-migration copy retained
at /tmp/verse-before-performance.json in addition to the normal store backup.


## Manuscript gutter and caret row — 2026-11-18

Gutter values now use the selected manuscript family and point size, with the
theme focus/accent-emphasis foreground. Fixed columns scale with font size to
keep syllable ranges such as 10–11 readable. A subtle darker visual-row band
paints behind the manuscript and gutter using the native caret layout; it also
works when the gutter is hidden. Stage directions retain independent spacing.
Validation: offline cargo check and normal bundle build pass; installed native
app visually verified matching typography, untruncated ranges, and a continuous
band following a clicked lyric row. Updated and reopened /Applications/Verse.app.


## Backtab correction — 2026-11-18

Added Ctrl+Shift+I alongside Ctrl+Shift+H and Shift+Tab. Reproduced the failure:
Tab inserts spaces at the caret, but native unselected outdent only removed
leading line indentation. Backtab now removes up to one tab of immediately
preceding spaces or a literal tab, with conventional leading outdent as fallback.
It never crosses a newline or deletes lyric characters. Selected block behavior
is preserved. Added a regression test for inline tabs, Unicode, line boundaries,
hard tabs and partial/full leading indentation. Native installed check produced
wordXY from word + Tab + Ctrl+Shift+H + X + Tab + Ctrl+Shift+I + Y; discarded
all temporary popup text. Normal build succeeds; installed and reopened Verse.


## Backtab meaning clarified — 2026-11-18

User clarified Backtab means backward deletion by word (including tab spacing),
not just indentation removal. Ctrl+Shift+I, Ctrl+Shift+H and Shift+Tab now invoke
the existing Emacs BackwardKillWord command, retaining kill-ring/yank and undo.
Ctrl+H remains character backspace; Ctrl+I remains Tab. Inspect Line moved from
Command+Shift+I to Command+Option+I, including help and on-screen labels.
Regression coverage checks word boundaries, tabs, trailing spaces and Unicode.
Native installed verification: one two → Ctrl+Shift+I → one → three →
Ctrl+Shift+H → one, then typed OK; popup test discarded without saving.
Installed /Applications/Verse.app reopened writable; leftover QA window closed.


## Writing-focused Emacs expansion — 2026-11-19

Added exchange point/mark, select word/line/stanza/all; grapheme-safe character
and word transposition; Unicode word/region casing; selected line/stanza movement;
open/join lines; horizontal whitespace cleanup; sentence and indentation-start
motion; marked/counted page movement and center/top/bottom recentering.
Existing writer-selected backspace/Tab/backward-word aliases remain.
Added caret-anchored literal query replacement, scoped to the selection or focused
manuscript/scratch, with keyboard review (y/n/!/q), cancellation, and native undo.
Help and README document the effective keys and sentence/stanza boundaries.

Passage permutations carry exact chord/key/reading/direction offsets. Annotation
undo snapshots now include native history-state identity, so moving identical
lines with different directions is still undoable. Correction operations map
word annotations explicitly; line directions remain on their logical line.

Validation: 115 offline tests pass; normal bundle builds. Native isolated checks
verified stanza movement with chord/direction layers, undo, stanza selection,
point/mark exchange, character transposition, literal match review, one/remaining
replacement and undo, plus identical-line annotation movement and undo.
Installed /Applications/Verse.app reopened writable; final replacement popup
verified and dismissed. Compared the real library before/after: writing, history,
annotations, collections and preferences are exactly unchanged.


## Persistent next-word settings and rhyme families — 2026-11-19

Fixed the reset: rhyme mode and syllable filter now live in durable Preferences,
not duplicate window-only fields. Both controls save immediately; startup slider,
word desk and fuzzy rhyme picker read the saved preferences. Legacy/fresh defaults
are Vowel echoes / 2 syllables as requested. Writing preferences update/reset also
synchronizes the slider; viewing-only controls cannot persist changes.

Added pronunciation-indexed Slant/near, Consonance, Multisyllabic perfect rhymes,
and Pararhyme alongside Perfect and Vowel echoes. Near rhyme uses a conservative
one-phoneme ending edit; consonance compares ending consonants with distinct vowels;
pararhyme compares whole consonant frames; multisyllabic requires matching stressed
endings spanning at least two vowels. Alternate readings and syllable filtering
remain coupled to the matching pronunciation. The shared mode catalog supplies
settings choices/descriptions, desk summaries and fuzzy-picker labels. Popup keys
1–6 choose type; arrows adjust syllables. README documents rules and limitations.

Validation: 117 offline tests pass, including distinct phonetic-family fixtures,
query exclusion, syllable filtering, legacy defaults and durable reopen coverage
for all six modes × four syllable settings. Installed native check confirmed all
six choices, saved Slant/3+, quit/restart restoring it, then restored and durably
saved Vowel echoes/2 via popup keys. Normal bundle built and installed at
/Applications/Verse.app. Real draft/history/collections unchanged; all other
preferences preserved.


## Useful rhyme ranking — 2026-11-19

Reproduced the user's first-page issue for cursor word sow with Slant/near / 3+:
the length-first sort led with aaa, aba, abc and other spelled abbreviations.
Added the unmodified Hermit Dave FrequencyWords English 2018 50k dataset, with
CC BY-SA 4.0 license, attribution and original data shipped independently in
Resources. Results sort by spelled-initialism penalty, frequency tier, phonetic
closeness and frequency rank; uncommon words remain available farther down.
Pronunciation matching and syllable filtering remain tied to the same reading.
Near matching now restricts substitutions to related sound pairs and insertion/
deletion to consonants; unrelated open-vowel substitutions no longer flood results.

Validation: 118 offline tests pass, including the actual sow/Slant/3+ first-page
regression, acronym phonetics, familiar perfect rhymes and unrelated-vowel rejection.
Normal bundle built, installed and reopened. Native comparison under unchanged
settings: 2104 → 655 suggestions; first visible results telephone, episode,
envelope, antidote, microphone, telescope and studios. Verified the same first
page with an empty search field and the manuscript cursor on sow. Restored writing
focus; full real library compares exactly unchanged, including saved settings.


## Scrollbar outside the rhyme gutter — 2026-11-19

Moved the manuscript scrollbar from the input's right edge (before the gutter)
to a shared outer overlay after the gutter, retaining the input's scroll handle
and content size. Reserved a narrow outer scrollbar lane and aligned SY/RY/SC
headers. Gutter wheel input forwards to the same manuscript viewport; other
inputs retain their default scrollbars.
Normal offline bundle builds. Installed native checks verified gutter wheel
scrolling and visible thumb dragging on the outer right, with text/chords/gutter
aligned. Updated and reopened /Applications/Verse.app. Manuscript bodies,
annotations and preferences unchanged; previous versions preserved. The app's
normal Writing session snapshot was added on reopening.

## 2026-11-20 — scratch passage comparison

Scratch auditions now open a read-only side-by-side comparison of the resolved
current passage and its alternative. Line alignment preserves inserted/deleted
rows; Unicode word/punctuation changes are highlighted. Dictionary syllable
estimates and passage totals appear on both sides. End-rhyme groups are computed
jointly so letters refer to the same sound across both passages. These are local
passage estimates rather than the full manuscript's rhyme scheme or custom
pronunciation overrides. Show in context retains the previous full-draft preview.
Keep, conflict handling, history and undo retain the existing adoption path.

122 offline tests pass, including Unicode highlights, repeated-line alignment,
insertions/deletions and bounded large comparisons. An isolated native library
verified visual alignment, word highlights, shared rhyme letters, full-context
preview and adoption followed by undo to the unchanged original. No rehearsal or
recording features added.

## 2026-11-20 — assistant bridge experiment (separate branch)

All existing app changes were committed before branching. Master checkpoint
f42d0ef includes the scratch comparison work; ignored macOS .DS_Store housekeeping.
Created experiment/assistant-bridge and kept the stable installed Verse intact.

Added an explicit task interface for installed Codex and Claude Code CLIs. The
writer chooses a passage/line or whole draft and reviews optional wording in the
existing scratch comparison. No automatic edits or background assistant calls.
Subprocesses run in temporary workspaces with structured output, restricted
provider options, bounded pipes, process-group cancellation, deadlines and stale
snapshot guards. Errors do not print private command logs. A separate Verse
Assistant Test app uses a synthetic-only isolated library. See
ASSISTANT-EXPERIMENT.md for scope, usage and provider limitations.

130 offline tests pass and both synthetic live provider tests passed. Native
checks covered both providers, explicit scope, keyboard send/dismissal and
response-to-scratch comparison while preserving the original text. No merge.

## 2026-11-20 — assistant discovery and connection setup

Added automatic executable discovery, a native custom-program picker, and a
synthetic Test connection handshake for Codex and Claude Code. Setup is available
under the assistant gear, including from an empty draft. Device-local program
paths and provider choice are stored separately from library exports. Invalid
custom paths do not silently select a different executable. Clear, redacted
messages distinguish sign-in, account-limit, compatibility and network problems.

133 offline tests pass. A live synthetic nonce check passed for both installed
CLIs. Native checks cover detection and selecting a custom executable; settings
are saved independently of manuscript data. The experiment remains on
experiment/assistant-bridge; stable master and installed stable Verse are intact.
The native executable-picker selection and custom path survived relaunch. A live
custom-path check returned Connected; restoring automatic detection and checking
again also returned Connected. The test app is open with automatic detection.
