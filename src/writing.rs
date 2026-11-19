//! Writing commands keep the manuscript as the source of truth and retain native undo.
use super::*;
impl Verse {
    pub(super) fn toggle_tools(&mut self, cx: &mut Context<Self>) {
        self.pending_chord = None;
        self.pending_rhyme = None;
        self.tools_open = !self.tools_open;
        if self.tools_open {
            self.preferences_open = false;
            self.history_open = false;
            self.focus = false;
        }
        cx.notify();
    }
    pub(super) fn can_edit_manuscript(&self) -> bool {
        self.scratch_view.is_none() && self.store.can_write() && !self.drafts[self.active].archived
    }
    fn jump_to_line(&mut self, line: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.emacs.reset();
        self.editor.update(cx, |s, cx| {
            s.set_cursor_position(
                gpui_component::input::Position::new(line as u32, 0),
                window,
                cx,
            )
        });
        cx.notify();
    }
    fn chord_source(&self, cx: &App) -> String {
        song_metadata::encode(
            &self.editor.read(cx).value(),
            &self.drafts[self.active].chords,
            &self.drafts[self.active].keys,
        )
    }
    pub(super) fn remember_chord_state(&mut self) {
        let draft = &self.drafts[self.active];
        self.chord_text_states.retain(|(body, token, _, _, _, _)| {
            body != &draft.body || *token != self.annotation_revision
        });
        self.chord_text_states.push((
            draft.body.clone(),
            self.annotation_revision,
            draft.chords.clone(),
            draft.keys.clone(),
            draft.poetics.readings.clone(),
            draft.directions.clone(),
        ));
    }
    fn apply_manuscript(
        &mut self,
        body: String,
        cursor: usize,
        label: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.can_edit_manuscript() {
            return false;
        }
        let old = self.editor.read(cx).value().to_string();
        let extracted = song_metadata::extract(&body);
        let cursor = extracted.map_cursor(cursor);
        let decoded = chord_layer::decode(&extracted.body);
        let keys = extracted
            .keys
            .into_iter()
            .map(|mut k| {
                k.offset = decoded.map_cursor(k.offset);
                k
            })
            .collect::<Vec<_>>();
        let cursor = decoded.map_cursor(cursor);
        let body = decoded.body;
        let chords = decoded.chords;
        if old == body
            && self.drafts[self.active].chords == chords
            && self.drafts[self.active].keys == keys
        {
            return false;
        }
        self.capture(cx);
        self.dirty |= self.drafts[self.active].checkpoint(label);
        self.emacs.reset();
        self.editor.update(cx, |s, cx| {
            s.replace_text_in_range(Some(0..old.encode_utf16().count()), &body, window, cx);
            let mut point = cursor.min(body.len());
            while !body.is_char_boundary(point) {
                point -= 1;
            }
            let position = s.text().offset_to_position(point);
            s.set_cursor_position(position, window, cx);
        });
        self.capture(cx);
        self.drafts[self.active].chords = chords;
        self.drafts[self.active].keys = keys;
        self.remember_chord_state();
        self.dirty = true;
        let saved = self.save();
        cx.notify();
        saved
    }
    pub(super) fn insert_structure_line(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.can_edit_manuscript()
            || self.drafts[self.active].kind != "SONG"
            || self.welcome
            || self.pending_chord.is_some()
            || !self.editor.read(cx).focus_handle(cx).is_focused(window)
        {
            self.status = "Place the cursor in an editable song to insert a structure line".into();
            cx.notify();
            return;
        }
        let body = self.chord_source(cx);
        let cursor = song_metadata::source_cursor(
            self.editor.read(cx).cursor(),
            &self.drafts[self.active].chords,
            &self.drafts[self.active].keys,
        );
        if let Some((body, cursor)) = music::insert_section(&body, cursor, name) {
            if self.apply_manuscript(
                body,
                cursor,
                "Before inserting a structure line",
                window,
                cx,
            ) {
                self.status = format!("{name} line inserted — ready for lyrics");
            }
        }
        self.editor.read(cx).focus_handle(cx).focus(window);
        cx.notify();
    }
    fn add_section(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.drafts[self.active].kind != "SONG" {
            return;
        }
        let body = self.chord_source(cx);
        let (body, cursor) = music::append_section(&body, name);
        if self.apply_manuscript(body, cursor, "Before adding a section", window, cx) {
            self.status = format!("{name} added — ready for your next lines");
        }
        cx.notify();
    }
    fn add_stanza(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_edit_manuscript() {
            return;
        }
        let body = self.chord_source(cx);
        let (body, cursor) = music::append_stanza(&body);
        self.apply_manuscript(body.clone(), cursor, "Before adding a stanza", window, cx);
        self.editor.update(cx, |s, cx| {
            let position = s.text().offset_to_position(body.len());
            s.set_cursor_position(position, window, cx);
        });
        cx.notify();
    }
    fn rearrange_section(
        &mut self,
        index: usize,
        direction: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let body = self.chord_source(cx);
        if let Some((body, cursor)) = music::move_section(&body, index, direction) {
            if self.apply_manuscript(body, cursor, "Before moving sections", window, cx) {
                self.status = "Section moved — the earlier arrangement is in History".into();
            }
        }
        cx.notify();
    }
    fn duplicate_section(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let body = self.chord_source(cx);
        if let Some((body, cursor)) = music::duplicate_section(&body, index) {
            if self.apply_manuscript(body, cursor, "Before repeating a section", window, cx) {
                self.status = "Section repeated — keep it familiar or try a variation".into();
            }
        }
        cx.notify();
    }
    pub(super) fn insert_chord(
        &mut self,
        symbol: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.can_edit_manuscript() {
            return;
        }
        let symbol = symbol.trim();
        if music::Chord::parse(symbol).is_none() {
            self.notice =
                Some("Use a chord name without brackets, such as Am7, Bb or D/F#.".into());
            cx.notify();
            return;
        }
        self.capture(cx);
        let point = self.editor.read(cx).cursor();
        let body = &self.drafts[self.active].body;
        let row = manuscript::lines(body)
            .into_iter()
            .find(|line| line.range.start <= point && point <= line.range.end);
        if !row.is_some_and(|line| line.kind == manuscript::LineType::Lyric) {
            self.status = "Place the writing cursor on a lyric line to add a chord above it".into();
            cx.notify();
            return;
        }
        self.dirty |= self.drafts[self.active].checkpoint("Before changing chords");
        let anchors = &mut self.drafts[self.active].chords;
        if let Some(chord) = anchors.iter_mut().find(|c| c.offset == point) {
            chord.symbol = symbol.into();
        } else {
            anchors.push(chord_layer::ChordAnchor {
                offset: point,
                symbol: symbol.into(),
            });
        }
        anchors.sort_by_key(|c| c.offset);
        self.remember_chord_state();
        self.dirty = true;
        if self.save() {
            self.status =
                format!("{symbol} placed above the lyric — earlier chords kept in History");
        }
        self.editor.read(cx).focus_handle(cx).focus(window);
        cx.notify();
    }
    fn shift_chords(&mut self, steps: i8, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_edit_manuscript() || self.drafts[self.active].kind != "SONG" {
            return;
        }
        let body = self.chord_source(cx);
        let point = self.editor.read(cx).cursor();
        let cursor = song_metadata::source_cursor(
            point,
            &self.drafts[self.active].chords,
            &self.drafts[self.active].keys,
        );
        match music::transpose(&body, steps, self.chord_spelling) {
            Ok(transposed) => {
                if transposed.chord_count + transposed.key_count == 0 {
                    self.status = "Add chords above the lyrics to transpose them".into();
                } else {
                    let cursor = transposed.map_cursor(cursor);
                    let count = transposed.chord_count;
                    let keys = transposed.key_count;
                    if self.apply_manuscript(
                        transposed.body,
                        cursor,
                        "Before transposing chords",
                        window,
                        cx,
                    ) {
                        self.status = format!(
                            "Shifted {count} chord labels and {keys} keys {} — earlier version kept",
                            if steps > 0 { "up" } else { "down" }
                        );
                    }
                }
            }
            Err(e) => self.notice = Some(e.to_string()),
        }
        cx.notify();
    }
    pub(super) fn writing_panel(
        &self,
        analysis: &words::Document,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let song = self.drafts[self.active].kind == "SONG";
        let body = self.chord_source(cx);
        let outline = if song {
            music::sections(&body)
        } else {
            music::stanzas(&body)
        };
        let current_line = body[..song_metadata::source_cursor(
            self.editor.read(cx).cursor(),
            &self.drafts[self.active].chords,
            &self.drafts[self.active].keys,
        )
        .min(body.len())]
            .bytes()
            .filter(|b| *b == b'\n')
            .count();
        let current = outline
            .iter()
            .rposition(|s| s.line <= current_line)
            .unwrap_or(0);
        div()
            .id("writing-tools")
            .w(px(304.))
            .flex_shrink_0()
            .min_h_0()
            .overflow_y_scroll()
            .border_l_1()
            .border_color(rgb(theme::palette().border))
            .p_5()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(label(if song {
                        "THE SONG DESK"
                    } else {
                        "SHAPE THE PAGE"
                    }))
                    .child(chip("close-writing-tools", "×").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.tools_open = false;
                            cx.notify();
                        },
                    ))),
            )
            .child(div().text_xl().font_family("Georgia").child(if song {
                "A shape for your song"
            } else {
                "Room for each stanza"
            }))
            .child(label(if song {
                "Sections follow your manuscript markers. Click one to go there."
            } else {
                "Blank lines separate stanzas. Click one to go there."
            }))
            .child(
                div()
                    .id("section-outline")
                    .min_h(px(64.))
                    .max_h(px(180.))
                    .flex_shrink_0()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .when(outline.is_empty(), |d| {
                        d.child(label(if song {
                            "Start with a section below, or type [Verse 1]."
                        } else {
                            "Your first stanza begins when you write."
                        }))
                    })
                    .children(outline.iter().enumerate().map(|(i, section)| {
                        let line = section.line;
                        div()
                            .id(("section", i))
                            .p_2()
                            .rounded_md()
                            .cursor_pointer()
                            .bg(rgb(if i == current {
                                theme::palette().selection
                            } else {
                                theme::palette().surface
                            }))
                            .hover(|s| s.bg(rgb(theme::palette().selection)))
                            .child(div().text_sm().child(section.title.clone()))
                            .child(label(format!(
                                "Line {} · {} lyric lines",
                                line + 1,
                                section.lines
                            )))
                            .on_click(
                                cx.listener(move |this, _, w, cx| this.jump_to_line(line, w, cx)),
                            )
                    })),
            )
            .when(
                song && self.can_edit_manuscript() && !outline.is_empty(),
                |d| {
                    d.child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .when(current > 0, |d| {
                                d.child(chip("section-up", "↑ Move").text_xs().on_click(
                                    cx.listener(move |this, _, w, cx| {
                                        this.rearrange_section(current, -1, w, cx)
                                    }),
                                ))
                            })
                            .when(current + 1 < outline.len(), |d| {
                                d.child(chip("section-down", "↓ Move").text_xs().on_click(
                                    cx.listener(move |this, _, w, cx| {
                                        this.rearrange_section(current, 1, w, cx)
                                    }),
                                ))
                            })
                            .child(chip("repeat-section", "Repeat section").text_xs().on_click(
                                cx.listener(move |this, _, w, cx| {
                                    this.duplicate_section(current, w, cx)
                                }),
                            )),
                    )
                },
            )
            .when(self.can_edit_manuscript(), |d| {
                if song {
                    d.child(
                        div().flex().flex_wrap().gap_2().children(
                            ["Verse", "Chorus", "Bridge", "Pre-chorus", "Intro", "Outro"]
                                .into_iter()
                                .enumerate()
                                .map(|(i, name)| {
                                    chip(("add-section", i), format!("+ {name}"))
                                        .text_xs()
                                        .on_click(cx.listener(move |this, _, w, cx| {
                                            this.add_section(name, w, cx)
                                        }))
                                }),
                        ),
                    )
                } else {
                    d.child(
                        chip("add-stanza", "+ New stanza")
                            .on_click(cx.listener(|this, _, w, cx| this.add_stanza(w, cx))),
                    )
                }
            })
            .when(song, |d| d.child(self.chord_tools(cx)))
            .when(!song, |d| d.child(self.poetry_tools(analysis, cx)))
            .child(
                chip("writing-back-to-words", "Back to the word desk").on_click(cx.listener(
                    |this, _, _, cx| {
                        this.tools_open = false;
                        cx.notify();
                    },
                )),
            )
    }
    fn chord_tools(&self, cx: &mut Context<Self>) -> Div {
        let chords = chord_layer::palette(&self.drafts[self.active].chords);
        div()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap_3()
            .border_t_1()
            .border_color(rgb(theme::palette().border))
            .pt_4()
            .child(label("CHORDS IN THIS SONG"))
            .child(label(
                "Press ⌘K on a lyric word, or place the cursor and choose a chord below.",
            ))
            .child(
                div()
                    .id("chord-palette")
                    .max_h(px(140.))
                    .flex_shrink_0()
                    .overflow_y_scroll()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .when(chords.is_empty(), |d| {
                        d.child(label("Add a chord below. Chords live above your lyrics."))
                    })
                    .children(chords.into_iter().enumerate().map(|(i, (chord, count))| {
                        let symbol = chord.clone();
                        chip(("chord", i), format!("{chord} · {count}"))
                            .text_sm()
                            .when(self.can_edit_manuscript(), |d| {
                                d.on_click(cx.listener(move |this, _, w, cx| {
                                    this.insert_chord(&symbol, w, cx)
                                }))
                            })
                    })),
            )
            .when(self.can_edit_manuscript(), |d| {
                d.child(Input::new(&self.chord_input))
                    .child(
                        chip("insert-chord", "Place chord above lyrics").on_click(cx.listener(
                            |this, _, w, cx| {
                                let chord = this.chord_input.read(cx).value();
                                this.insert_chord(&chord, w, cx);
                            },
                        )),
                    )
                    .child(
                        div()
                            .id("placed-chords")
                            .max_h(px(150.))
                            .overflow_y_scroll()
                            .children(self.drafts[self.active].chords.iter().enumerate().map(
                                |(i, c)| {
                                    let row = self.drafts[self.active].body[..c.offset]
                                        .bytes()
                                        .filter(|b| *b == b'\n')
                                        .count()
                                        + 1;
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap_2()
                                        .child(label(format!("{} · line {row}", c.symbol)))
                                        .child(
                                            chip(("remove-placed-chord", i), "Remove")
                                                .text_xs()
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    if !this.can_edit_manuscript() {
                                                        return;
                                                    }
                                                    this.capture(cx);
                                                    this.dirty |= this.drafts[this.active]
                                                        .checkpoint("Before removing a chord");
                                                    if i < this.drafts[this.active].chords.len() {
                                                        this.drafts[this.active].chords.remove(i);
                                                    }
                                                    this.remember_chord_state();
                                                    this.dirty = true;
                                                    this.save();
                                                    cx.notify();
                                                })),
                                        )
                                },
                            )),
                    )
                    .child(label("TRANSPOSE · ONE SEMITONE"))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(chip("transpose-down", "− Down").on_click(
                                cx.listener(|this, _, w, cx| this.shift_chords(-1, w, cx)),
                            ))
                            .child(chip("transpose-up", "+ Up").on_click(
                                cx.listener(|this, _, w, cx| this.shift_chords(1, w, cx)),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(
                                chip("sharp-spelling", "♯ Sharps")
                                    .text_xs()
                                    .bg(rgb(if self.chord_spelling == music::Spelling::Sharps {
                                        theme::palette().selection
                                    } else {
                                        theme::palette().raised
                                    }))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.chord_spelling = music::Spelling::Sharps;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                chip("flat-spelling", "♭ Flats")
                                    .text_xs()
                                    .bg(rgb(if self.chord_spelling == music::Spelling::Flats {
                                        theme::palette().selection
                                    } else {
                                        theme::palette().raised
                                    }))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.chord_spelling = music::Spelling::Flats;
                                        cx.notify();
                                    })),
                            ),
                    )
            })
            .child(label(
                "Chord labels and song keys move together. Earlier versions stay in History.",
            ))
            .child(chip("export-chordpro", "Export ChordPro…").on_click(
                cx.listener(|this, _, w, cx| this.begin_export(ExportFormat::ChordPro, w, cx)),
            ))
    }
    fn poetry_tools(&self, analysis: &words::Document, cx: &mut Context<Self>) -> Div {
        self.poetry_form_tools(analysis, cx)
    }
}
