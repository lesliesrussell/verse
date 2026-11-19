# GPUI Component 0.5.1

The pinned crate is vendored under its Apache-2.0 license (see
`gpui-component/LICENSE-APACHE`). Verse adds read-only `InputState` accessors:
`visible_line_positions`, `overlay_position`, and `selected_byte_range`.
The layout accessors align the rhyme gutter and above-lyric chords to actual
wrapping, glyph positions, and scroll offset. The selection accessor reads
UTF-8 passage ranges for scratches.

`InputState::floating_search(true)` opts manuscript and scratch editors into a
compact translucent search badge in `input/search.rs`. It uses an absolute,
deferred caret anchor and never consumes document layout space. Query changes
select the nearest match from the starting caret, move the editor caret, and
reveal it without editing text. Search actions bubble from the non-searchable
query input to the search panel, so repeated C-s advances; C-r moves backward;
Esc/C-g returns focus to the editor. Native wrapping match highlights remain.
The standard search/replace UI remains available as an explicit opt-out.

`floating.rs` is the single source for translucent surface, border, text, radius,
hover and selection tokens. Verse's search badge and app-owned popup helpers use
its `surface()`; `install()` aligns built-in menu/list/dropdown state colors.
Component popover styles and Select popup chrome use these tokens as well.
Floating search is now the default for newly created InputStates; callers may
explicitly opt out with `floating_search(false)` for the original search/replace UI.
