//! Keyboard chord entry locks its lyric-word target while the chord field has focus.
use super::*;

pub(super) struct PendingChord {
    draft_id: String,
    body: String,
    offset: usize,
    return_cursor: usize,
    word: String,
    error: Option<String>,
    selected: usize,
    all_chords: bool,
    current: Option<String>,
    show_key_picker: bool,
    key_root: String,
    key_minor: bool,
    scroll: ScrollHandle,
}
impl Verse {
    pub(super) fn begin_chord_entry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.pending_chord.is_some() && !self.editor.read(cx).focus_handle(cx).is_focused(window)
        {
            self.chord_input.read(cx).focus_handle(cx).focus(window);
            return;
        }
        if !self.editor.read(cx).focus_handle(cx).is_focused(window)
            || !self.can_edit_manuscript()
            || self.welcome
        {
            self.status =
                "Place the writing cursor on a word in an editable song lyric line".into();
            cx.notify();
            return;
        }
        self.capture(cx);
        let draft = &self.drafts[self.active];
        let cursor = self.editor.read(cx).cursor();
        let Some(range) = chord_layer::word_target(&draft.kind, &draft.body, cursor) else {
            self.status =
                "Chords need a word in a song lyric line — not a structure or blank line".into();
            cx.notify();
            return;
        };
        let existing = draft
            .chords
            .iter()
            .find(|c| c.offset == range.start)
            .map(|c| c.symbol.clone())
            .unwrap_or_default();
        let key = song_metadata::at(&draft.keys, range.start);
        self.pending_chord = Some(PendingChord {
            draft_id: draft.id.clone(),
            body: draft.body.clone(),
            offset: range.start,
            return_cursor: cursor,
            word: draft.body[range].to_owned(),
            error: None,
            selected: 0,
            all_chords: key.is_none(),
            current: (!existing.is_empty()).then_some(existing.clone()),
            show_key_picker: false,
            key_root: key
                .as_ref()
                .map(|key| key.root.clone())
                .unwrap_or_else(|| "C".into()),
            key_minor: key.as_ref().is_some_and(|key| key.minor),
            scroll: ScrollHandle::new(),
        });
        // This field has one visible owner: the quick entry, rather than the song desk.
        self.tools_open = false;
        self.chord_input
            .update(cx, |state, cx| state.set_value(existing, window, cx));
        self.chord_input.read(cx).focus_handle(cx).focus(window);
        cx.notify();
    }
    pub(super) fn cancel_chord_entry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.pending_chord = None;
        self.editor.read(cx).focus_handle(cx).focus(window);
        cx.notify();
    }
    pub(super) fn confirm_chord_entry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target) = self.pending_chord.as_ref() else {
            return;
        };
        let current = self.editor.read(cx).value();
        if !self.can_edit_manuscript()
            || self.drafts[self.active].id != target.draft_id
            || current.as_str() != target.body
            || chord_layer::word_target(&self.drafts[self.active].kind, &current, target.offset)
                .is_none()
        {
            self.cancel_chord_entry(window, cx);
            self.status =
                "The lyric target changed — place the cursor on a word and press ⌘K again".into();
            cx.notify();
            return;
        }
        let choices = self.chord_choices(cx);
        let symbol = choices
            .get(target.selected)
            .map(|choice| choice.symbol.clone());
        let Some(symbol) = symbol else {
            self.pending_chord.as_mut().unwrap().error =
                Some("No matching chord. Try another search, or choose All chords.".into());
            cx.notify();
            return;
        };
        if music::Chord::parse(&symbol).is_none() {
            self.pending_chord.as_mut().unwrap().error =
                Some("Enter a chord without brackets, such as Am7, Bb or D/F#.".into());
            cx.notify();
            return;
        }
        let target = self.pending_chord.take().unwrap();
        self.editor.update(cx, |state, cx| {
            let position = state.text().offset_to_position(target.offset);
            state.set_cursor_position(position, window, cx);
        });
        self.insert_chord(&symbol, window, cx);
        self.editor.update(cx, |state, cx| {
            let position = state.text().offset_to_position(target.return_cursor);
            state.set_cursor_position(position, window, cx);
        });
        cx.notify();
    }
    pub(super) fn reset_chord_search(&mut self) {
        if let Some(target) = &mut self.pending_chord {
            target.selected = 0;
            target.error = None;
            target.scroll.scroll_to_item(0);
        }
    }
    fn chord_choices(&self, cx: &App) -> Vec<chord_search::Suggestion> {
        let Some(target) = self.pending_chord.as_ref() else {
            return vec![];
        };
        let key = song_metadata::at(&self.drafts[self.active].keys, target.offset);
        chord_search::suggestions(
            key.as_ref(),
            target.all_chords,
            &self.chord_input.read(cx).value(),
            target.current.as_deref(),
        )
    }
    pub(super) fn step_chord_choice(&mut self, direction: isize, cx: &mut Context<Self>) {
        let count = self.chord_choices(cx).len();
        if let Some(target) = &mut self.pending_chord {
            target.selected = target
                .selected
                .saturating_add_signed(direction)
                .min(count.saturating_sub(1));
            target.scroll.scroll_to_item(target.selected);
        }
        cx.notify();
    }
    fn apply_picker_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_edit_manuscript() {
            return;
        }
        let Some(target) = self.pending_chord.as_ref() else {
            return;
        };
        if target.body != self.editor.read(cx).value().as_str()
            || target.draft_id != self.drafts[self.active].id
        {
            self.cancel_chord_entry(window, cx);
            return;
        }
        let Some(key) = chord_search::Key::parse(&format!(
            "{}{}",
            target.key_root,
            if target.key_minor { "m" } else { "" }
        )) else {
            return;
        };
        let offset = target.offset;
        self.capture(cx);
        self.dirty |= self.drafts[self.active].checkpoint("Before changing the song key");
        song_metadata::set(&mut self.drafts[self.active].keys, offset, &key);
        self.drafts[self.active].updated_at = library::now();
        self.dirty = true;
        let target = self.pending_chord.as_mut().unwrap();
        target.all_chords = false;
        target.show_key_picker = false;
        self.reset_chord_search();
        self.remember_chord_state();
        self.save();
        self.chord_input.read(cx).focus_handle(cx).focus(window);
        cx.notify();
    }
    pub(super) fn chord_entry_popup(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let target = self.pending_chord.as_ref().unwrap();
        let key = song_metadata::at(&self.drafts[self.active].keys, target.offset);
        let choices = self.chord_choices(cx);
        div()
            .id("chord-picker-backdrop")
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, w, cx| this.cancel_chord_entry(w, cx)),
            )
            .child(floating::at(
                self.popup_anchor(target.offset, cx),
                floating::surface()
                    .id("chord-picker")
                    .key_context("ChordEntry")
                    .w(px(340.))
                    .max_h(px(480.))
                    .overflow_y_scroll()
                    .occlude()
                    .p_3()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .font_family(".AppleSystemUIFont")
                                    .text_sm()
                                    .child(format!("Chord above “{}”", target.word)),
                            )
                            .child(floating::chip("close-chord-popup", "×").on_click(
                                cx.listener(|this, _, w, cx| this.cancel_chord_entry(w, cx)),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(
                                floating::chip(
                                    "picker-key",
                                    key.as_ref()
                                        .map(|k| k.label())
                                        .unwrap_or_else(|| "Set song key…".into()),
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        if let Some(target) = &mut this.pending_chord {
                                            target.show_key_picker = !target.show_key_picker;
                                        }
                                        cx.notify();
                                    },
                                )),
                            )
                            .when(key.is_some(), |d| {
                                d.child(
                                    floating::chip(
                                        "picker-key-scope",
                                        if target.all_chords {
                                            "All chords"
                                        } else {
                                            "In key"
                                        },
                                    )
                                    .bg(if !target.all_chords {
                                        rgba(floating::selected())
                                    } else {
                                        rgba(0x00000000)
                                    })
                                    .on_click(cx.listener(
                                        |this, _, _, cx| {
                                            if let Some(target) = &mut this.pending_chord {
                                                target.all_chords = !target.all_chords;
                                            }
                                            this.reset_chord_search();
                                            cx.notify();
                                        },
                                    )),
                                )
                            })
                            .when(key.is_none(), |d| {
                                d.child(label("Choose a key to narrow suggestions"))
                            }),
                    )
                    .when(target.show_key_picker, |d| {
                        d.child(
                            div()
                                .p_3()
                                .rounded_lg()
                                .bg(rgb(theme::palette().recessed))
                                .flex()
                                .flex_col()
                                .gap_2()
                                .child(
                                    div().flex().flex_wrap().gap_1().children(
                                        [
                                            "C", "C#", "Db", "D", "D#", "Eb", "E", "F", "F#", "Gb",
                                            "G", "G#", "Ab", "A", "A#", "Bb", "B",
                                        ]
                                        .into_iter()
                                        .enumerate()
                                        .map(
                                            |(i, root)| {
                                                floating::chip(("picker-tonic", i), root)
                                                    .text_xs()
                                                    .px_2()
                                                    .py_1()
                                                    .bg(if target.key_root == root {
                                                        rgba(floating::selected())
                                                    } else {
                                                        rgba(0x00000000)
                                                    })
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        if let Some(target) =
                                                            &mut this.pending_chord
                                                        {
                                                            target.key_root = root.into();
                                                        }
                                                        cx.notify();
                                                    }))
                                            },
                                        ),
                                    ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .gap_2()
                                        .children(
                                            [(false, "Major"), (true, "Minor")]
                                                .into_iter()
                                                .enumerate()
                                                .map(|(i, (minor, name))| {
                                                    floating::chip(("picker-mode", i), name)
                                                        .text_xs()
                                                        .bg(if target.key_minor == minor {
                                                            rgba(floating::selected())
                                                        } else {
                                                            rgba(0x00000000)
                                                        })
                                                        .on_click(cx.listener(
                                                            move |this, _, _, cx| {
                                                                if let Some(target) =
                                                                    &mut this.pending_chord
                                                                {
                                                                    target.key_minor = minor;
                                                                }
                                                                cx.notify();
                                                            },
                                                        ))
                                                }),
                                        )
                                        .child(
                                            floating::chip("use-picker-key", "Use key")
                                                .text_xs()
                                                .on_click(cx.listener(|this, _, w, cx| {
                                                    this.apply_picker_key(w, cx)
                                                })),
                                        ),
                                ),
                        )
                    })
                    .child(floating::query(&self.chord_input))
                    .when(
                        key.as_ref().is_some_and(|key| key.minor) && !target.all_chords,
                        |d| d.child(label("Natural and harmonic minor choices")),
                    )
                    .child(label(format!(
                        "{} matches · type a name, quality, or inversion",
                        choices.len()
                    )))
                    .child(
                        div()
                            .id("chord-picker-results")
                            .track_scroll(&target.scroll)
                            .min_h(px(44.))
                            .max_h(px(264.))
                            .flex_shrink_0()
                            .overflow_y_scroll()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .when(choices.is_empty(), |d| {
                                d.child(div().p_3().text_sm().child(
                                    "No matches. Try another search or switch to All chords.",
                                ))
                            })
                            .children(choices.iter().enumerate().map(|(i, choice)| {
                                div()
                                    .id(("chord-choice", i))
                                    .h(px(34.))
                                    .flex_shrink_0()
                                    .px_3()
                                    .rounded_md()
                                    .cursor_pointer()
                                    .bg(if i == target.selected {
                                        rgba(floating::selected())
                                    } else {
                                        rgba(0x00000000)
                                    })
                                    .hover(|s| s.bg(rgba(floating::hover())))
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .child(div().text_lg().child(choice.symbol.clone()))
                                    .child(label(choice.detail.clone()))
                                    .on_click(cx.listener(move |this, _, w, cx| {
                                        if let Some(target) = &mut this.pending_chord {
                                            target.selected = i;
                                        }
                                        this.confirm_chord_entry(w, cx);
                                    }))
                            })),
                    )
                    .when_some(target.error.as_ref(), |d, error| {
                        d.child(
                            div()
                                .text_xs()
                                .text_color(rgb(theme::palette().warning))
                                .child(error.clone()),
                        )
                    })
                    .child(label("↑ ↓ choose · Enter places · Esc cancels")),
            ))
    }
}
