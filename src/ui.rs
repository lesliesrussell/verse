//! The writing room, word desk, and recoverable draft history.
const GUTTER_PADDING: f32 = 2.;
use super::*;
use chrono::{DateTime, Local};

impl Render for Verse {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.assistant.open
            && (self.welcome
                || self.preferences_open
                || self.tools_open
                || self.history_open
                || self.export_open
                || self.collection_edit.is_some()
                || self.inspector.is_some()
                || self.pending_chord.is_some()
                || self.pending_rhyme.is_some()
                || self.pending_scratch.is_some()
                || self.performance_editor.is_some()
                || self.replace_pending.is_some())
        {
            self.assistant.cancel();
            self.assistant.open = false;
        }
        if self.replace_pending.is_some()
            && (self.welcome
                || self.preferences_open
                || self.tools_open
                || self.history_open
                || self.export_open
                || self.collection_edit.is_some()
                || self.inspector.is_some()
                || self.pending_chord.is_some()
                || self.pending_rhyme.is_some()
                || self.pending_scratch.is_some()
                || self.performance_editor.is_some())
        {
            self.replace_pending = None;
        }
        if self.performance_editor.is_some()
            && (self.welcome
                || self.preferences_open
                || self.tools_open
                || self.history_open
                || self.export_open
                || self.collection_edit.is_some()
                || self.inspector.is_some()
                || self.pending_chord.is_some()
                || self.pending_rhyme.is_some()
                || self.pending_scratch.is_some())
        {
            self.performance_editor = None;
        }
        if self.collection_edit.is_some()
            && (self.welcome
                || self.preferences_open
                || self.tools_open
                || self.history_open
                || self.export_open
                || self.inspector.is_some()
                || self.pending_chord.is_some()
                || self.pending_rhyme.is_some()
                || self.pending_scratch.is_some())
        {
            self.collection_edit = None;
        }
        if self.word_settings_open
            && (self.welcome
                || self.focus
                || self.preferences_open
                || self.tools_open
                || self.history_open
                || self.export_open
                || self.pending_chord.is_some()
                || self.pending_rhyme.is_some()
                || self.pending_scratch.is_some()
                || self.inspector.is_some())
        {
            self.word_settings_open = false;
            if self.word_settings_focus.is_focused(window) {
                self.restore_popup_focus(window, cx);
            }
        }
        if self.inspector.is_some()
            && (self.welcome
                || self.preferences_open
                || self.tools_open
                || self.history_open
                || self.export_open
                || self.pending_chord.is_some()
                || self.pending_rhyme.is_some()
                || self.pending_scratch.is_some())
        {
            self.inspector = None;
            if self.inspector_focus.contains_focused(window, cx) {
                self.restore_popup_focus(window, cx);
            }
        }
        let body = self.editor.read(cx).value().to_string();
        let analysis =
            dictionary().analyze_with_readings(&body, &self.drafts[self.active].poetics.readings);
        let query = words::desk_query(
            &body,
            self.editor.read(cx).cursor(),
            &self.query.read(cx).value(),
        );
        if self
            .rhyme_cache
            .as_ref()
            .is_none_or(|(q, mode, filter, _)| {
                q != &query
                    || *mode != self.preferences.rhyme_mode
                    || *filter != self.preferences.syllable_filter
            })
        {
            self.rhyme_page = 0;
            self.rhyme_cache = Some((
                query.clone(),
                self.preferences.rhyme_mode,
                self.preferences.syllable_filter,
                dictionary().rhymes(
                    &query,
                    self.preferences.rhyme_mode,
                    self.preferences.syllable_filter,
                ),
            ));
        }
        let mut buffer = Buffer::empty(Rect::new(0, 0, 30, 1));
        for x in 0..30 {
            buffer[(x, 0)].set_symbol("━").set_fg(Color::Rgb(
                (theme::palette().accent >> 16) as u8,
                (theme::palette().accent >> 8) as u8,
                theme::palette().accent as u8,
            ));
        }
        if !self.preferences.reduced_motion && self.started.elapsed().as_millis() < 2000 {
            self.effect.process(
                tachyonfx::Duration::from_millis(16),
                &mut buffer,
                Rect::new(0, 0, 30, 1),
            );
        }
        if !self.preferences.reduced_motion && self.started.elapsed().as_millis() < 2000 {
            cx.on_next_frame(window, |_, _, cx| cx.notify());
        }
        let shimmer = div().flex().gap_1().children((0..30).map(|x| {
            let c = match buffer[(x, 0)].fg {
                Color::Rgb(r, g, b) => rgb(((r as u32) << 16) | ((g as u32) << 8) | b as u32),
                _ => rgb(theme::palette().accent),
            };
            div().w(px(5.)).h(px(2.)).bg(c)
        }));
        let results = &self.rhyme_cache.as_ref().unwrap().3;
        div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(theme::palette().background))
            .text_color(rgb(theme::palette().text))
            .font_family(".AppleSystemUIFont")
            .capture_key_down(cx.listener(Self::prefix_edit_key))
            .on_action(cx.listener(|t, _: &CloseAssistant, w, c| t.close_assistant(w, c)))
            .on_action(cx.listener(|t, _: &OpenAssistant, w, c| t.open_assistant(w, c)))
            .on_action(cx.listener(|t, _: &AskAssistant, _, c| t.ask_assistant(c)))
            .on_action(cx.listener(Self::edit_command))
            .on_action(cx.listener(|t, _: &QueryReplace, w, c| t.open_replace(w, c)))
            .on_action(cx.listener(|t, _: &EditPerformance, w, c| t.edit_performance(w, c)))
            .on_action(cx.listener(|t, _: &SavePerformance, w, c| t.save_performance(w, c)))
            .on_action(cx.listener(|t, _: &ClosePerformance, w, c| t.close_performance(w, c)))
            .on_action(cx.listener(|t, _: &CloseCollection, w, c| t.close_collection(w, c)))
            .on_action(cx.listener(|t, _: &SaveCollection, w, c| t.save_collection(w, c)))
            .on_action(cx.listener(|t, _: &InspectLine, w, c| t.begin_line_inspector(None, w, c)))
            .on_action(cx.listener(|t, _: &CloseInspector, w, c| t.close_inspector(w, c)))
            .on_action(
                cx.listener(|t, _: &PreviousInspectorLine, w, c| t.move_inspector_line(-1, w, c)),
            )
            .on_action(cx.listener(|t, _: &NextInspectorLine, w, c| t.move_inspector_line(1, w, c)))
            .on_action(cx.listener(|t, _: &SaveCustomForm, _, c| t.save_custom_form(c)))
            .on_action(cx.listener(|t, _: &CloseExport, w, c| t.close_export(w, c)))
            .on_action(cx.listener(|t, _: &CreateScratch, w, c| t.create_scratch(w, c)))
            .on_action(cx.listener(|t, _: &SaveScratch, _, c| t.save_scratch(c)))
            .on_action(cx.listener(|t, _: &ReturnScratch, w, c| {
                if t.assistant.open {
                    t.ask_assistant(c)
                } else {
                    t.return_scratch(w, c)
                }
            }))
            .on_action(cx.listener(|t, _: &OpenScratchPicker, w, c| t.open_scratch_picker(w, c)))
            .on_action(cx.listener(|t, _: &ConfirmScratch, w, c| t.confirm_scratch(w, c)))
            .on_action(cx.listener(|t, _: &CancelScratch, w, c| t.cancel_scratch_picker(w, c)))
            .on_action(cx.listener(|t, _: &NextScratch, _, c| t.step_scratch(1, c)))
            .on_action(cx.listener(|t, _: &PreviousScratch, _, c| t.step_scratch(-1, c)))
            .on_action(cx.listener(|t, _: &KeepScratch, w, c| t.keep_scratch(w, c)))
            .on_action(
                cx.listener(|this, _: &BeginRhymePicker, w, cx| this.begin_rhyme_picker(w, cx)),
            )
            .on_action(
                cx.listener(|this, _: &ConfirmRhymePicker, w, cx| this.confirm_rhyme_picker(w, cx)),
            )
            .on_action(
                cx.listener(|this, _: &CancelRhymePicker, w, cx| this.cancel_rhyme_picker(w, cx)),
            )
            .on_action(
                cx.listener(|this, _: &NextRhymeChoice, _, cx| this.step_rhyme_choice(1, cx)),
            )
            .on_action(
                cx.listener(|this, _: &PreviousRhymeChoice, _, cx| this.step_rhyme_choice(-1, cx)),
            )
            .on_action(
                cx.listener(|this, _: &NextChordChoice, _, cx| this.step_chord_choice(1, cx)),
            )
            .on_action(
                cx.listener(|this, _: &PreviousChordChoice, _, cx| this.step_chord_choice(-1, cx)),
            )
            .on_action(
                cx.listener(|this, _: &BeginChordEntry, w, cx| this.begin_chord_entry(w, cx)),
            )
            .on_action(
                cx.listener(|this, _: &ConfirmChordEntry, w, cx| this.confirm_chord_entry(w, cx)),
            )
            .on_action(
                cx.listener(|this, _: &CancelChordEntry, w, cx| this.cancel_chord_entry(w, cx)),
            )
            .on_action(cx.listener(|this, _: &OpenPreferences, w, cx| this.open_preferences(w, cx)))
            .on_action(cx.listener(|this, _: &FocusLibrary, w, cx| this.focus_library(w, cx)))
            .on_action(cx.listener(|this, _: &FocusEditor, w, cx| this.focus_editor(w, cx)))
            .on_action(cx.listener(|this, _: &FocusWords, w, cx| this.focus_words(w, cx)))
            .on_action(cx.listener(|this, _: &CatalogNext, _, cx| this.step_catalog(1, cx)))
            .on_action(cx.listener(|this, _: &CatalogPrevious, _, cx| this.step_catalog(-1, cx)))
            .on_action(cx.listener(|this, _: &OpenCatalog, w, cx| this.open_catalog(w, cx)))
            .on_action(cx.listener(|this, _: &ShowWelcome, w, cx| {
                this.pending_chord = None;
                this.pending_rhyme = None;
                this.capture(cx);
                this.save();
                this.welcome = true;
                this.home_focus.focus(w);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &CloseWelcome, w, cx| this.close_welcome(w, cx)))
            .on_action(cx.listener(|this, _: &NewSong, w, cx| this.new_draft("SONG", w, cx)))
            .on_action(cx.listener(|this, _: &NewPoem, w, cx| this.new_draft("POEM", w, cx)))
            .on_action(cx.listener(|this, _: &SaveLibrary, _, cx| {
                if this.store.can_write() {
                    this.capture(cx);
                    this.dirty = true;
                    this.save();
                }
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ImportDrafts, w, cx| this.begin_import(w, cx)))
            .on_action(
                cx.listener(|this, _: &ExportSunoClipboard, _, cx| this.export_suno_clipboard(cx)),
            )
            .on_action(cx.listener(|this, _: &ExportText, w, cx| {
                this.begin_export(ExportFormat::Text, w, cx)
            }))
            .on_action(cx.listener(|this, _: &ExportMarkdown, w, cx| {
                this.begin_export(ExportFormat::Markdown, w, cx)
            }))
            .on_action(cx.listener(|this, _: &ExportLibrary, w, cx| {
                this.begin_export(ExportFormat::Library, w, cx)
            }))
            .on_action(cx.listener(|this, _: &SaveVersion, _, cx| this.checkpoint(cx)))
            .on_action(cx.listener(|this, _: &ToggleHistory, _, cx| this.toggle_history(cx)))
            .on_action(cx.listener(|this, _: &InsertVerse, w, cx| {
                this.insert_structure_line("Verse", w, cx)
            }))
            .on_action(cx.listener(|this, _: &InsertChorus, w, cx| {
                this.insert_structure_line("Chorus", w, cx)
            }))
            .on_action(cx.listener(|this, _: &InsertBridge, w, cx| {
                this.insert_structure_line("Bridge", w, cx)
            }))
            .on_action(cx.listener(|this, _: &InsertPreChorus, w, cx| {
                this.insert_structure_line("Pre-chorus", w, cx)
            }))
            .on_action(cx.listener(|this, _: &InsertIntro, w, cx| {
                this.insert_structure_line("Intro", w, cx)
            }))
            .on_action(cx.listener(|this, _: &InsertOutro, w, cx| {
                this.insert_structure_line("Outro", w, cx)
            }))
            .on_action(cx.listener(|this, _: &ToggleGutter, _, cx| {
                this.preferences.show_gutter = !this.preferences.show_gutter;
                if this.store.can_write() {
                    this.capture(cx);
                    this.dirty = true;
                    this.save();
                }
                this.status = if this.preferences.show_gutter {
                    "Rhyme gutter shown · ⌘⇧G to hide"
                } else {
                    "Rhyme gutter hidden · ⌘⇧G to show"
                }
                .into();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleTools, w, cx| {
                if this.welcome {
                    this.close_welcome(w, cx);
                }
                this.toggle_tools(cx);
            }))
            .when(self.drafts[self.active].kind == "SONG", |d| {
                d.on_action(cx.listener(|this, _: &ExportChordPro, w, cx| {
                    this.begin_export(ExportFormat::ChordPro, w, cx)
                }))
            })
            .child(self.header(cx))
            .when(self.welcome, |d| d.child(self.welcome_page(window, cx)))
            .when(!self.welcome, |d| {
                d.child(
                    div()
                        .flex()
                        .justify_center()
                        .flex_1()
                        .min_h_0()
                        .when(!self.focus, |d| d.child(self.sidebar(shimmer, window, cx)))
                        .child(if self.scratch_view.is_some() {
                            self.scratch_workbench(cx)
                        } else {
                            self.manuscript(cx)
                        })
                        .when(!self.focus, |d| {
                            if self.preferences_open {
                                d.child(self.preferences_panel(cx))
                            } else if self.history_open {
                                d.child(self.history_panel(cx))
                            } else if self.tools_open {
                                d.child(self.writing_panel(&analysis, cx))
                            } else {
                                d.child(self.word_desk(&analysis, results, &query, cx))
                            }
                        }),
                )
            })
            .child(
                div()
                    .h(px(34.))
                    .flex_shrink_0()
                    .px_5()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .border_t_1()
                    .border_color(rgb(theme::palette().border))
                    .child(label(if self.emacs.marked() {
                        "Mark active — move to select, C-w to kill, M-w to copy".into()
                    } else if self.io_busy {
                        "Working with your files…".into()
                    } else {
                        self.status.clone()
                    }))
                    .child(label(format!(
                        "{} words  ·  {} lines  ·  Emacs keys",
                        analysis.words,
                        analysis.lines.len()
                    ))),
            )
            .when(self.store.warning.is_some() || self.notice.is_some(), |d| {
                d.child(
                    div()
                        .absolute()
                        .right(px(20.))
                        .bottom(px(46.))
                        .w(px(400.))
                        .flex()
                        .flex_col()
                        .gap_2()
                        .when(self.store.warning.is_some(), |d| {
                            d.child(self.storage_banner(cx))
                        })
                        .when(self.notice.is_some(), |d| d.child(self.notice_banner(cx))),
                )
            })
            .when(self.assistant.open, |d| d.child(self.assistant_popup(cx)))
            .when(self.export_open, |d| d.child(self.export_popup(cx)))
            .when(self.collection_edit.is_some(), |d| {
                d.child(self.collection_popup(cx))
            })
            .when(self.replace_pending.is_some(), |d| {
                d.child(self.replace_popup(cx))
            })
            .when(self.performance_editor.is_some(), |d| {
                d.child(self.performance_popup(cx))
            })
            .when(self.inspector.is_some(), |d| {
                d.child(self.inspector_popup(cx))
            })
            .when(self.pending_scratch.is_some(), |d| {
                d.child(self.scratch_picker_popup(cx))
            })
            .when(self.pending_chord.is_some(), |d| {
                d.child(self.chord_entry_popup(cx))
            })
            .when(self.pending_rhyme.is_some(), |d| {
                d.child(self.rhyme_picker_popup(cx))
            })
    }
}
impl Verse {
    fn header(&self, cx: &mut Context<Self>) -> Div {
        div()
            .h(px(44.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_between()
            .px_6()
            .border_b_1()
            .border_color(rgb(theme::palette().border))
            .child(
                div()
                    .flex()
                    .gap_3()
                    .items_center()
                    .child(
                        svg()
                            .path("icons/quill.svg")
                            .size(px(24.))
                            .flex_shrink_0()
                            .text_color(rgb(theme::palette().accent)),
                    )
                    .child(
                        div()
                            .text_lg()
                            .child(if cfg!(feature = "assistant-experiment") {
                                "verse · assistant test"
                            } else {
                                "verse"
                            }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        header_icon("start-here", "help-circle", "Help", self.welcome).on_click(
                            cx.listener(|t, _, w, c| {
                                t.welcome = !t.welcome;
                                if t.welcome {
                                    t.capture(c);
                                    t.save();
                                    t.home_focus.focus(w);
                                } else {
                                    t.close_welcome(w, c);
                                }
                                c.notify();
                            }),
                        ),
                    )
                    .child(
                        header_icon(
                            "writing-tools",
                            "writing-tools",
                            if self.tools_open {
                                "Close writing tools · ⌘⇧T"
                            } else {
                                "Writing tools · ⌘⇧T"
                            },
                            self.tools_open,
                        )
                        .on_click(cx.listener(|t, _, w, c| {
                            if t.welcome {
                                t.close_welcome(w, c);
                            }
                            t.toggle_tools(c);
                        })),
                    )
                    .child(
                        header_icon("export", "export", "Export", self.export_open)
                            .on_click(cx.listener(|t, _, w, c| t.toggle_export(w, c))),
                    )
                    .child(
                        header_icon(
                            "focus",
                            if self.focus {
                                "focus-exit"
                            } else {
                                "focus-enter"
                            },
                            if self.focus {
                                "Leave focus mode"
                            } else {
                                "Focus mode"
                            },
                            self.focus,
                        )
                        .on_click(cx.listener(|t, _, w, c| {
                            if t.welcome {
                                t.close_welcome(w, c);
                            }
                            t.focus = !t.focus;
                            c.notify();
                        })),
                    ),
            )
    }
    fn storage_banner(&self, cx: &mut Context<Self>) -> Div {
        floating::surface()
            .p_3()
            .flex()
            .flex_col()
            .gap_2()
            .text_sm()
            .border_color(rgba(theme::tint(theme::palette().warning, 0x77)))
            .child(label("YOUR WRITING · STORAGE"))
            .child(self.store.warning.clone().unwrap_or_default())
            .when(self.store.can_recover, |d| {
                d.child(
                    floating::chip("recover-backup", "Use this backup")
                        .on_click(cx.listener(|this, _, w, cx| this.recover_backup(w, cx))),
                )
            })
    }
    fn notice_banner(&self, cx: &mut Context<Self>) -> Div {
        floating::surface()
            .p_3()
            .flex()
            .items_start()
            .gap_2()
            .text_sm()
            .child(
                div()
                    .id("notice-text")
                    .flex_1()
                    .min_w_0()
                    .max_h(px(140.))
                    .overflow_y_scroll()
                    .child(self.notice.clone().unwrap_or_default()),
            )
            .child(
                floating::chip("dismiss-notice", "×").on_click(cx.listener(|t, _, _, c| {
                    t.notice = None;
                    c.notify();
                })),
            )
    }
    fn export_popup(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id("export-outside")
            .absolute()
            .inset_0()
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|t, _, w, c| t.close_export(w, c)),
            )
            .child(
                floating::surface()
                    .id("export-popup")
                    .key_context("ExportPopup")
                    .track_focus(&self.home_focus)
                    .absolute()
                    .right(px(24.))
                    .top(px(50.))
                    .w(px(248.))
                    .p_3()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .on_mouse_down(MouseButton::Left, |_, _, c| c.stop_propagation())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(label("TAKE YOUR WORDS WITH YOU"))
                            .child(
                                floating::chip("close-export", "×")
                                    .on_click(cx.listener(|t, _, w, c| t.close_export(w, c))),
                            ),
                    )
                    .child(
                        floating::chip("export-suno-clipboard", "Clipboard for Suno").on_click(
                            cx.listener(|t, _, w, c| {
                                t.export_suno_clipboard(c);
                                t.restore_popup_focus(w, c);
                            }),
                        ),
                    )
                    .when(self.selected_collection().is_some(), |d| {
                        d.child(
                            floating::chip("copy-collection", "Collection to clipboard").on_click(
                                cx.listener(|t, _, _, c| {
                                    t.capture(c);
                                    if let Some(s) = t.selected_collection() {
                                        c.write_to_clipboard(ClipboardItem::new_string(
                                            s.text(&t.drafts, false),
                                        ));
                                    }
                                    t.export_open = false;
                                    t.status = "Collection copied in order".into();
                                    c.notify();
                                }),
                            ),
                        )
                        .child(
                            floating::chip("export-collection-text", "Collection as text…")
                                .on_click(cx.listener(|t, _, w, c| {
                                    t.begin_export(ExportFormat::CollectionText, w, c)
                                })),
                        )
                        .child(
                            floating::chip("export-collection-md", "Collection as Markdown…")
                                .on_click(cx.listener(|t, _, w, c| {
                                    t.begin_export(ExportFormat::CollectionMarkdown, w, c)
                                })),
                        )
                    })
                    .child(floating::chip("export-text", "Draft as text…").on_click(
                        cx.listener(|t, _, w, c| t.begin_export(ExportFormat::Text, w, c)),
                    ))
                    .child(
                        floating::chip("export-markdown", "Draft as Markdown…").on_click(
                            cx.listener(|t, _, w, c| t.begin_export(ExportFormat::Markdown, w, c)),
                        ),
                    )
                    .when(self.drafts[self.active].kind == "SONG", |d| {
                        d.child(
                            floating::chip("export-chordpro", "Song as ChordPro…").on_click(
                                cx.listener(|t, _, w, c| {
                                    t.begin_export(ExportFormat::ChordPro, w, c)
                                }),
                            ),
                        )
                    })
                    .child(
                        floating::chip("export-library", "Entire library backup…").on_click(
                            cx.listener(|t, _, w, c| t.begin_export(ExportFormat::Library, w, c)),
                        ),
                    ),
            )
    }
    fn sidebar(&self, shimmer: Div, window: &Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let query = self.library_search.read(cx).value();
        let visible = self.catalog_indices(cx);
        let candidate = self.catalog_candidate_index(&visible);
        let searching = self
            .library_search
            .read(cx)
            .focus_handle(cx)
            .is_focused(window);
        let tags = catalog::tag_counts(&self.drafts, self.catalog_scope);
        div().id("library-sidebar").w(px(240.)).flex_shrink_0().min_h_0().overflow_y_scroll().p_5().flex().flex_col().gap_3().bg(rgb(theme::palette().recessed)).border_r_1().border_color(rgb(theme::palette().border))
            .child(label("YOUR WRITING ROOM"))
            .child(div().flex().items_center().justify_between().child(div().text_2xl().child(self.selected_collection().map(|s|s.title.as_str()).unwrap_or(self.catalog_scope.label()).to_owned())).child(label(visible.len().to_string())))
            .child(div().key_context("CatalogSearch").child(Input::new(&self.library_search)))
            .child(label("↑ ↓ choose · Return open · Esc write"))
            .child(div().flex().flex_wrap().gap_1().children([(Scope::All,"All"),(Scope::Songs,"Songs"),(Scope::Poems,"Poems"),(Scope::Favorites,"★"),(Scope::Archive,"Archive")].into_iter().enumerate().map(|(i,(scope,title))|
                chip(("catalog-scope",i),title).text_xs().px_2().py_1().bg(rgb(if self.catalog_scope==scope{theme::palette().selection}else{theme::palette().raised})).on_click(cx.listener(move|this,_,_,cx|{this.active_collection=None;this.catalog_scope=scope;this.catalog_tag=None;cx.notify();})))))
            .child(self.collection_shelves(cx))
            .when_some(self.selected_collection(),|d,s|d
                .when(!s.description.is_empty(),|d|d.child(label(s.description.clone())))
                .when(s.drafts.is_empty(),|d|d.child(label("An empty shelf. Use … to add your writing."))))
            .child(div().flex().justify_between().gap_1()
                .child(chip("catalog-tags",format!("Tags · {}",tags.len())).text_xs().px_2().py_1().on_click(cx.listener(|this,_,_,cx|{this.show_tags = !this.show_tags;cx.notify();})))
                .child(chip("catalog-sort",if self.active_collection.is_some(){"Collection order"}else{self.catalog_sort.label()}).text_xs().px_2().py_1().on_click(cx.listener(|this,_,_,cx|{this.catalog_sort=if this.catalog_sort==Sort::Recent {Sort::Title} else {Sort::Recent};cx.notify();}))))
            .when_some(self.catalog_tag.as_ref(),|d,tag|d.child(chip("clear-tag",format!("{}  ×",tag)).text_xs().bg(rgb(theme::palette().selection)).on_click(cx.listener(|this,_,_,cx|{this.catalog_tag=None;cx.notify();}))))
            .when(self.show_tags,|d|d.child(div().id("catalog-tag-list").max_h(px(120.)).flex_shrink_0().overflow_y_scroll().flex().flex_wrap().gap_1()
                .when(tags.is_empty(),|d|d.child(label("Add tags in a draft’s Details.")))
                .children(tags.iter().enumerate().map(|(i,(tag,count))|{let tag=tag.clone();chip(("catalog-tag",i),format!("{tag} · {count}")).text_xs().px_2().py_1().on_click(cx.listener(move|this,_,_,cx|{this.catalog_tag=Some(tag.clone());this.show_tags=false;cx.notify();}))}))))
            .child(div().id("draft-list").track_scroll(&self.catalog_scroll).flex_1().min_h(px(120.)).overflow_y_scroll()
                .when(visible.is_empty(),|d|d.child(div().py_4().flex().flex_col().gap_3()
                    .child(label(if !query.trim().is_empty() || self.catalog_tag.is_some() {"No drafts match. Try another word or clear your filters."} else if self.active_collection.is_some() {"Add pieces using the collection’s … menu. Archived pieces remain on the shelf and in exports."} else {match self.catalog_scope {Scope::Archive=>"A safe place for older work. Archived drafts will appear here.",Scope::Favorites=>"Star a draft to keep it close.",Scope::Songs=>"Your next song starts here.",Scope::Poems=>"There is room for your next poem.",Scope::All=>"Every writing room begins with a first page."}}))
                    .when(!query.trim().is_empty() || self.catalog_tag.is_some(),|d|d.child(chip("clear-catalog","Clear filters").on_click(cx.listener(|this,_,w,cx|{this.clear_catalog(w,cx);cx.notify();}))))))
                .children(visible.into_iter().map(|i|{
                    let draft=&self.drafts[i];
                    let title=if draft.title.is_empty(){"Untitled".to_owned()}else{draft.title.clone()};
                    let detail=format!("{} · {}{}",title,if draft.kind=="SONG"{"Song"}else{"Poem"},if draft.tags.is_empty(){String::new()}else{format!(" · {}",draft.tags.join(" · "))});
                    div().id(("draft",i)).border_l_2().border_color(rgb(if searching && candidate==Some(i){theme::palette().accent}else{theme::palette().recessed}))
                        .h(px(36.)).px_2().rounded_md().cursor_pointer().flex().items_center().gap_2().min_w_0()
                        .bg(rgb(if i==self.active{theme::palette().selection}else{theme::palette().recessed})).hover(|s|s.bg(rgb(theme::palette().hover)))
                        .child(svg().path(if draft.kind=="SONG"{"icons/music-note.svg"}else{"icons/quill.svg"}).size(px(16.)).flex_shrink_0().text_color(rgb(theme::palette().accent)))
                        .child(div().flex_1().min_w_0().truncate().text_sm().child(title))
                        .when(draft.favorite,|d|d.child(div().text_xs().flex_shrink_0().text_color(rgb(theme::palette().accent)).child("★")))
                        .tooltip(move|w,cx|gpui_component::tooltip::Tooltip::new(detail.clone()).build(w,cx))
                        .on_click(cx.listener(move|this,_,w,cx|this.select(i,w,cx)))
                })))
            .when(self.store.can_write(),|d|d
                .child(chip("new-song","+  New song").on_click(cx.listener(|this,_,w,cx|this.new_draft("SONG",w,cx))))
                .child(chip("new-poem","+  New poem").on_click(cx.listener(|this,_,w,cx|this.new_draft("POEM",w,cx))))
                .child(chip("import-drafts","Import writing…").on_click(cx.listener(|this,_,w,cx|this.begin_import(w,cx)))))
            .child(shimmer)
    }
    fn manuscript(&self, cx: &mut Context<Self>) -> Div {
        let editor = self.editor.clone();
        let overlay_editor = self.editor.clone();
        let directions = performance::rebase(
            &self.drafts[self.active].directions,
            &self.drafts[self.active].body,
            &self.editor.read(cx).value(),
        );
        let notes: Vec<_> = directions
            .iter()
            .map(|n| gpui_component::input::LineNote {
                offset: n.offset,
                text: n.text.replace('\n', " · "),
                after: manuscript::lines(&self.editor.read(cx).value())
                    .iter()
                    .any(|l| {
                        l.range.start == n.offset && l.kind == manuscript::LineType::Structure
                    }),
            })
            .collect();
        let copy_notes = directions.clone();
        let copy_body = self.editor.read(cx).value().to_string();
        let copy_formatter = std::rc::Rc::new(move |body: &str, range: std::ops::Range<usize>| {
            let notes = performance::rebase(&copy_notes, &copy_body, body);
            performance::copy_range(body, &notes, range)
        });
        let gutter_font = self
            .preferences
            .resolved_family(&self.manuscript_fonts)
            .to_owned();
        let gutter_font_size = px(self.preferences.font_size as f32);
        let cell = self.preferences.font_size as f32 * 0.65;
        let gutter_columns = [
            (5. * cell).max(36.),
            (1.5 * cell).max(18.),
            (1.5 * cell).max(18.),
        ];
        let gutter_width = GUTTER_PADDING * 2. + gutter_columns.iter().sum::<f32>();
        let active_row_color: Hsla = rgba(if theme::palette().surface == theme::LIGHT.surface {
            0x3928240c
        } else {
            0x00000024
        })
        .into();
        let personal_readings = self.drafts[self.active].poetics.readings.clone();
        let anchors = self.drafts[self.active].chords.clone();
        let anchor_body = self.drafts[self.active].body.clone();
        let chord_lane = if anchors.is_empty() {
            0.
        } else {
            24. / self.preferences.font_size as f32
        };
        div()
            .bg(rgb(theme::palette().surface))
            .flex_1()
            .min_w_0()
            .min_h_0()
            .when(self.focus, |d| d.max_w(px(900.)))
            .flex()
            .flex_col()
            .px_10()
            .pt_6()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(label(format!(
                        "{}  /  {}{}",
                        self.drafts[self.active].kind,
                        if self.drafts[self.active].archived {
                            "ARCHIVED"
                        } else {
                            "DRAFT"
                        },
                        song_metadata::at(
                            &self.drafts[self.active].keys,
                            self.editor.read(cx).cursor()
                        )
                        .map(|key| format!("  ·  {}", key.label()))
                        .unwrap_or_default()
                    )))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(
                                chip(
                                    "open-scratches",
                                    format!(
                                        "Scratches · {}",
                                        self.drafts[self.active].scratches.len()
                                    ),
                                )
                                .text_xs()
                                .px_2()
                                .py_1()
                                .on_click(cx.listener(|t, _, w, c| t.open_scratch_picker(w, c))),
                            )
                            .child(
                                chip("draft-details", "Details")
                                    .text_xs()
                                    .px_2()
                                    .py_1()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.show_details = !this.show_details;
                                        cx.notify();
                                    })),
                            )
                            .when(self.store.can_write(), |d| {
                                d.child(
                                    chip(
                                        "favorite",
                                        if self.drafts[self.active].favorite {
                                            "★"
                                        } else {
                                            "☆"
                                        },
                                    )
                                    .text_xs()
                                    .px_2()
                                    .py_1()
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.toggle_favorite(cx)),
                                    ),
                                )
                            })
                            .when(
                                self.store.can_write() && !self.drafts[self.active].archived,
                                |d| {
                                    d.child(
                                        chip("save-version", "Save version")
                                            .text_xs()
                                            .px_2()
                                            .py_1()
                                            .on_click(
                                                cx.listener(|this, _, _, cx| this.checkpoint(cx)),
                                            ),
                                    )
                                },
                            )
                            .child(
                                chip(
                                    "history",
                                    format!("History · {}", self.drafts[self.active].history.len()),
                                )
                                .text_xs()
                                .px_2()
                                .py_1()
                                .on_click(cx.listener(|this, _, _, cx| this.toggle_history(cx))),
                            ),
                    ),
            )
            .child(
                Input::new(&self.title)
                    .appearance(false)
                    .text_3xl()
                    .font_family("Georgia")
                    .disabled(!self.store.can_write() || self.drafts[self.active].archived),
            )
            .when(self.drafts[self.active].archived, |d| {
                d.child(
                    div()
                        .p_3()
                        .rounded_md()
                        .bg(rgb(theme::palette().raised))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(label("Archived, with all your words and versions kept."))
                        .when(self.store.can_write(), |d| {
                            d.child(
                                chip("restore-archived", "Restore draft").on_click(
                                    cx.listener(|this, _, w, cx| this.toggle_archive(w, cx)),
                                ),
                            )
                        }),
                )
            })
            .when(self.show_details, |d| d.child(self.draft_details(cx)))
            .child(
                div()
                    .h(px(1.))
                    .flex_shrink_0()
                    .bg(rgb(theme::palette().border))
                    .mb_2(),
            )
            .when(self.preferences.show_gutter, |d| {
                d.child(
                    div().flex().justify_end().child(
                        div()
                            .w(px(gutter_width))
                            .mr(px(12.))
                            .flex_shrink_0()
                            .flex()
                            .px(px(GUTTER_PADDING))
                            .children(["SY", "RY", "SC"].into_iter().zip(gutter_columns).map(
                                |(name, width)| {
                                    label(name).w(px(width)).flex_shrink_0().text_size(px(9.))
                                },
                            )),
                    ),
                )
            })
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .relative()
                            .key_context("Manuscript")
                            .child(
                                Input::new(&self.editor)
                                    .show_scrollbar(false)
                                    .active_row_color(active_row_color)
                                    .line_notes(notes)
                                    .copy_formatter(copy_formatter)
                                    .appearance(false)
                                    .h_full()
                                    .font_family(
                                        self.preferences
                                            .resolved_family(&self.manuscript_fonts)
                                            .to_owned(),
                                    )
                                    .text_size(px(self.preferences.font_size as f32))
                                    .line_height(relative(
                                        self.preferences.line_height() + chord_lane,
                                    ))
                                    .disabled(
                                        !self.store.can_write()
                                            || self.drafts[self.active].archived,
                                    ),
                            )
                            .child(
                                canvas(
                                    |_, _, _| (),
                                    move |bounds, _, window, cx| {
                                        let state = overlay_editor.read(cx);
                                        let text = state.value();
                                        let anchors =
                                            chord_layer::rebase(&anchors, &anchor_body, &text);
                                        let placed: Vec<_> = anchors
                                            .iter()
                                            .filter_map(|chord| {
                                                state.overlay_position(chord.offset).map(
                                                    |(point, height)| {
                                                        (chord.clone(), point, height)
                                                    },
                                                )
                                            })
                                            .collect();
                                        window.with_content_mask(
                                            Some(ContentMask { bounds }),
                                            |window| {
                                                for (chord, position, height) in &placed {
                                                    if position.y + *height < bounds.top()
                                                        || position.y > bounds.bottom()
                                                    {
                                                        continue;
                                                    }
                                                    let run = TextRun {
                                                        len: chord.symbol.len(),
                                                        font: font(".AppleSystemUIFont"),
                                                        color: rgb(theme::palette().success).into(),
                                                        background_color: None,
                                                        underline: None,
                                                        strikethrough: None,
                                                    };
                                                    let line = window.text_system().shape_line(
                                                        chord.symbol.clone().into(),
                                                        px(12.),
                                                        &[run],
                                                        None,
                                                    );
                                                    _ = line.paint(
                                                        point(position.x, position.y),
                                                        px(14.),
                                                        window,
                                                        cx,
                                                    );
                                                }
                                            },
                                        );
                                    },
                                )
                                .absolute()
                                .top_0()
                                .left_0()
                                .size_full(),
                            ),
                    )
                    .when(self.preferences.show_gutter, |d| {
                        d.child(
                            div()
                                .w(px(gutter_width))
                                .mr(px(12.))
                                .flex_shrink_0()
                                .h_full()
                                .on_scroll_wheel(cx.listener(|t, e, w, c| {
                                    t.editor.update(c, |s, c| s.scroll_editing_surface(e, w, c))
                                }))
                                .border_l_1()
                                .border_color(rgb(theme::palette().border))
                                .overflow_hidden()
                                .child(
                                    canvas(
                                        |_, _, _| (),
                                        move |bounds, _, window, cx| {
                                            let state = editor.read(cx);
                                            let positions = state.visible_line_positions();
                                            if let Some((position, height)) =
                                                state.overlay_position(state.cursor())
                                            {
                                                window.with_content_mask(
                                                    Some(ContentMask { bounds }),
                                                    |window| {
                                                        window.paint_quad(fill(
                                                            Bounds::new(
                                                                point(bounds.left(), position.y),
                                                                size(bounds.size.width, height),
                                                            ),
                                                            active_row_color,
                                                        ));
                                                    },
                                                );
                                            }
                                            let body = state.value().to_string();
                                            let analysis = dictionary()
                                                .analyze_with_readings(&body, &personal_readings);
                                            let annotations = dictionary().gutter_with_readings(
                                                &body,
                                                &analysis,
                                                &personal_readings,
                                            );
                                            window.with_content_mask(
                                                Some(ContentMask { bounds }),
                                                |window| {
                                                    for (row, top, height) in positions {
                                                        let Some(text) = annotations
                                                            .get(row)
                                                            .and_then(Option::as_ref)
                                                        else {
                                                            continue;
                                                        };
                                                        if top + height < bounds.top()
                                                            || top > bounds.bottom()
                                                        {
                                                            continue;
                                                        }
                                                        let mut left =
                                                            bounds.left() + px(GUTTER_PADDING);
                                                        let rhyme = match text.rhyme {
                                                            "perfect" => "=",
                                                            "vowel" => "≈",
                                                            "repeat" => "↺",
                                                            "unknown" => "?",
                                                            _ => "—",
                                                        };
                                                        for (column, width) in [
                                                            text.syllables.as_str(),
                                                            rhyme,
                                                            text.scheme.as_str(),
                                                        ]
                                                        .into_iter()
                                                        .zip(gutter_columns)
                                                        {
                                                            let run = TextRun {
                                                                len: column.len(),
                                                                font: font(gutter_font.clone()),
                                                                color: rgb(theme::palette().focus)
                                                                    .into(),
                                                                background_color: None,
                                                                underline: None,
                                                                strikethrough: None,
                                                            };
                                                            let line =
                                                                window.text_system().shape_line(
                                                                    column.to_owned().into(),
                                                                    gutter_font_size,
                                                                    &[run],
                                                                    None,
                                                                );
                                                            let cell = Bounds::new(
                                                                point(left, top),
                                                                size(px(width), height),
                                                            );
                                                            window.with_content_mask(
                                                                Some(ContentMask {
                                                                    bounds: cell.intersect(&bounds),
                                                                }),
                                                                |window| {
                                                                    _ = line.paint(
                                                                        point(left, top),
                                                                        height,
                                                                        window,
                                                                        cx,
                                                                    );
                                                                },
                                                            );
                                                            left += px(width);
                                                        }
                                                    }
                                                },
                                            );
                                        },
                                    )
                                    .size_full(),
                                ),
                        )
                    })
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .child(self.editor.read(cx).vertical_scrollbar()),
                    ),
            )
    }
    fn draft_details(&self, cx: &mut Context<Self>) -> Div {
        let draft = &self.drafts[self.active];
        div()
            .flex_shrink_0()
            .p_3()
            .rounded_md()
            .bg(rgb(theme::palette().surface))
            .flex()
            .flex_col()
            .gap_2()
            .child(label("TAGS · SEPARATE WITH COMMAS"))
            .child(Input::new(&self.tag_input).disabled(!self.store.can_write() || draft.archived))
            .when(self.store.can_write(), |d| {
                d.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .when(!draft.archived, |d| {
                            d.child(
                                chip(
                                    "change-kind",
                                    if draft.kind == "SONG" {
                                        "Make a poem"
                                    } else {
                                        "Make a song"
                                    },
                                )
                                .text_xs()
                                .on_click(cx.listener(|this, _, _, cx| this.change_kind(cx))),
                            )
                        })
                        .child(
                            chip(
                                "archive-draft",
                                if draft.archived {
                                    "Restore draft"
                                } else {
                                    "Archive draft"
                                },
                            )
                            .text_xs()
                            .on_click(cx.listener(|this, _, w, cx| this.toggle_archive(w, cx))),
                        ),
                )
            })
    }
    fn history_panel(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let draft = &self.drafts[self.active];
        let selected = draft
            .history
            .iter()
            .find(|v| Some(&v.id) == self.selected_version.as_ref());
        div()
            .id("draft-history")
            .w(px(320.))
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
                    .child(label("YOUR WORDS, ALONG THE WAY"))
                    .child(
                        chip("close-history", "×").on_click(cx.listener(|this, _, _, cx| {
                            this.history_open = false;
                            cx.notify();
                        })),
                    ),
            )
            .child(
                div()
                    .text_xl()
                    .font_family("Georgia")
                    .child("Draft history"),
            )
            .child(label("Restoring keeps your current draft, too."))
            .when(draft.history.is_empty(), |d| {
                d.child(div().text_sm().py_4().child(
                    "Every draft starts somewhere. Save a version before trying a new direction.",
                ))
            })
            .child(
                div()
                    .id("version-list")
                    .max_h(px(200.))
                    .flex_shrink_0()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .children(draft.history.iter().rev().map(|version| {
                        let id = version.id.clone();
                        div()
                            .id(SharedString::from(format!("version-{id}")))
                            .p_3()
                            .rounded_md()
                            .cursor_pointer()
                            .bg(rgb(if self.selected_version.as_ref() == Some(&id) {
                                theme::palette().selection
                            } else {
                                theme::palette().surface
                            }))
                            .hover(|s| s.bg(rgb(theme::palette().selection)))
                            .child(div().text_sm().child(version.label.clone()))
                            .child(label(version_time(version.saved_at)))
                            .child(label(
                                version
                                    .body
                                    .lines()
                                    .find(|line| {
                                        !line.trim().is_empty() && !line.trim().starts_with('[')
                                    })
                                    .unwrap_or("Empty draft")
                                    .chars()
                                    .take(64)
                                    .collect::<String>(),
                            ))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.selected_version = Some(id.clone());
                                cx.notify();
                            }))
                    })),
            )
            .when_some(selected, |d, version| {
                let id = version.id.clone();
                d.child(label("SAVED VERSION PREVIEW"))
                    .child(
                        div()
                            .font_family("Georgia")
                            .text_lg()
                            .child(version.title.clone()),
                    )
                    .child(
                        div()
                            .id("version-preview")
                            .min_h(px(160.))
                            .max_h(px(300.))
                            .flex_shrink_0()
                            .overflow_y_scroll()
                            .text_sm()
                            .line_height(relative(1.6))
                            .font_family("Georgia")
                            .child(version.body.clone()),
                    )
                    .when(
                        self.store.can_write() && !self.drafts[self.active].archived,
                        |d| {
                            d.child(
                                chip("restore-version", "Restore this version")
                                    .bg(rgb(theme::palette().selection))
                                    .on_click(cx.listener(move |this, _, w, cx| {
                                        this.restore_version(&id, w, cx)
                                    })),
                            )
                        },
                    )
            })
            .child(
                chip("back-to-words", "Back to the word desk").on_click(cx.listener(
                    |this, _, _, cx| {
                        this.history_open = false;
                        cx.notify();
                    },
                )),
            )
    }
    fn word_desk(
        &self,
        analysis: &words::Document,
        results: &words::RhymeResults,
        query: &str,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        div()
            .id("word-desk")
            .w(px(272.))
            .flex_shrink_0()
            .min_h_0()
            .overflow_y_scroll()
            .border_l_1()
            .border_color(rgb(theme::palette().border))
            .p_5()
            .flex()
            .flex_col()
            .gap_4()
            .child(label(format!(
                "THE WORD DESK · {}k WORDS",
                dictionary().word_count() / 1000
            )))
            .child(
                div()
                    .text_xl()
                    .font_family("Georgia")
                    .child("Find the next word"),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().flex_1().min_w_0().child(Input::new(&self.query)))
                    .child(self.word_settings_gear(cx)),
            )
            .when(self.query.read(cx).value().trim().is_empty(), |d| {
                d.child(label(if query.is_empty() {
                    "Place the writing cursor on a word, or type one.".to_string()
                } else {
                    format!("At cursor: “{query}”")
                }))
            })
            .child(label(format!(
                "{} matches · {} · {}",
                results.words.len(),
                self.preferences.rhyme_mode.label(),
                match self.preferences.syllable_filter {
                    0 => "Any syllables",
                    1 => "1 syllable",
                    2 => "2 syllables",
                    _ => "3+ syllables",
                }
            )))
            .child(
                div()
                    .id("rhyme-results")
                    .min_h(px(120.))
                    .max_h(px(180.))
                    .flex_shrink_0()
                    .overflow_y_scroll()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .children(
                        results
                            .words
                            .iter()
                            .skip(self.rhyme_page * 36)
                            .take(36)
                            .enumerate()
                            .map(|(i, r)| {
                                let word = r.word.to_owned();
                                chip(("rhyme", i), format!("{} · {}", r.word, r.syllables))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        cx.write_to_clipboard(ClipboardItem::new_string(
                                            word.clone(),
                                        ));
                                        this.emacs.collect(word.clone());
                                        this.status = format!("Collected “{word}” — C-y to yank");
                                        cx.notify();
                                    }))
                            }),
                    ),
            )
            .when(results.words.is_empty(), |d| {
                d.child(label(if results.known {
                    "No matches with this syllable filter."
                } else if query.trim().is_empty() {
                    "A word can lead you somewhere new."
                } else {
                    "No pronunciation found. Try another word."
                }))
            })
            .when(results.words.len() > 36, |d| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(chip("previous-rhymes", "‹").on_click(cx.listener(
                            |this, _, _, cx| {
                                this.rhyme_page = this.rhyme_page.saturating_sub(1);
                                cx.notify();
                            },
                        )))
                        .child(label(format!(
                            "{}–{} of {}",
                            self.rhyme_page * 36 + 1,
                            ((self.rhyme_page + 1) * 36).min(results.words.len()),
                            results.words.len()
                        )))
                        .child(
                            chip("next-rhymes", "›").on_click(cx.listener(|this, _, _, cx| {
                                let len = this
                                    .rhyme_cache
                                    .as_ref()
                                    .map(|c| c.3.words.len())
                                    .unwrap_or(0);
                                if (this.rhyme_page + 1) * 36 < len {
                                    this.rhyme_page += 1;
                                }
                                cx.notify();
                            })),
                        ),
                )
            })
            .child(
                div()
                    .mt_4()
                    .border_t_1()
                    .border_color(rgb(theme::palette().border))
                    .pt_5()
                    .child(label("RHYTHM CHECK"))
                    .child(div().mt_2().text_sm().child("Syllables & spoken stress"))
                    .child(
                        floating::chip("inspect-current-line", "Inspect line · ⌘⌥I")
                            .mt_2()
                            .on_click(cx.listener(|t, _, w, c| t.begin_line_inspector(None, w, c))),
                    ),
            )
            .child(label("● stressed · unstressed · ~ estimated"))
            .child(
                div()
                    .id("meter")
                    .flex_1()
                    .min_h(px(64.))
                    .overflow_y_scroll()
                    .children(analysis.lines.iter().map(|line| {
                        let row = line.number - 1;
                        div()
                            .id(("rhythm-line", row))
                            .cursor_pointer()
                            .rounded_md()
                            .hover(|d| d.bg(rgba(floating::hover())))
                            .on_click(cx.listener(move |t, _, w, c| {
                                t.begin_line_inspector(Some(row), w, c)
                            }))
                            .flex()
                            .justify_between()
                            .items_center()
                            .py_1()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(label(format!("Line {}", line.number)))
                                    .child(label(line.stress.clone())),
                            )
                            .child(line.count())
                    })),
            )
    }
}
fn version_time(at: u64) -> String {
    i64::try_from(at)
        .ok()
        .and_then(|at| DateTime::from_timestamp(at, 0))
        .map(|at| {
            at.with_timezone(&Local)
                .format("%b %-d, %-I:%M %p")
                .to_string()
        })
        .unwrap_or_else(|| "Earlier version".into())
}

fn header_icon(
    id: &'static str,
    icon: &str,
    tooltip: &'static str,
    active: bool,
) -> gpui_component::button::Button {
    use gpui_component::{Selectable as _, Sizable as _, button::ButtonVariants as _};
    gpui_component::button::Button::new(id)
        .ghost()
        .small()
        .compact()
        .icon(
            gpui_component::Icon::default()
                .path(format!("icons/{icon}.svg"))
                .size(px(16.)),
        )
        .tooltip(tooltip)
        .selected(active)
        .w(px(28.))
        .h(px(28.))
        .p_0()
}
