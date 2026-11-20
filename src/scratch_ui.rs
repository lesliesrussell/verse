//! Focused passage alternatives; manuscript changes only on explicit adoption.
use super::*;
use std::ops::Range;
#[derive(Clone)]
pub(super) enum ScratchView {
    Edit {
        id: String,
    },
    Audition {
        id: String,
        body: String,
        range: Range<usize>,
    },
    Conflict {
        id: String,
    },
}
impl ScratchView {
    fn id(&self) -> &str {
        match self {
            Self::Edit { id } | Self::Audition { id, .. } | Self::Conflict { id } => id,
        }
    }
}
pub(super) struct ScratchPicker {
    pub selected: usize,
    pub scroll: ScrollHandle,
}
impl Verse {
    pub(super) fn capture_scratch(&mut self, cx: &App) -> bool {
        let Some(ScratchView::Edit { id }) = &self.scratch_view else {
            return false;
        };
        if !self.store.can_write() || self.drafts[self.active].archived {
            return false;
        }
        let text = self.scratch_editor.read(cx).value().to_string();
        let name = self.scratch_name.read(cx).value().to_string();
        let name = if name.trim().is_empty() {
            "Untitled scratch".into()
        } else {
            name
        };
        let Some(s) = self.drafts[self.active]
            .scratches
            .iter_mut()
            .find(|s| s.id == *id)
        else {
            return false;
        };
        if s.text == text && s.label == name {
            return false;
        }
        s.text = text;
        s.label = name;
        s.ready = false;
        s.updated_at = library::now();
        self.dirty = true;
        true
    }
    pub(super) fn create_scratch(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.welcome || !self.can_edit_manuscript() {
            return;
        }
        self.capture(cx);
        let d = &mut self.drafts[self.active];
        let Some(s) = scratches::Scratch::new(
            &d.body,
            self.editor.read(cx).selected_byte_range(),
            d.scratches.len() + 1,
        ) else {
            self.status = "Select a word, line or passage, then press ⌘⇧D".into();
            cx.notify();
            return;
        };
        let id = s.id.clone();
        d.scratches.push(s);
        self.dirty = true;
        self.save();
        self.edit_scratch(&id, w, cx);
    }
    fn edit_scratch(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        self.capture_scratch(cx);
        let Some(s) = self.drafts[self.active]
            .scratches
            .iter()
            .find(|s| s.id == id)
            .cloned()
        else {
            return;
        };
        self.pending_chord = None;
        self.pending_rhyme = None;
        self.pending_scratch = None;
        self.scratch_view = None;
        self.scratch_editor
            .update(cx, |v, c| v.set_value(s.text, w, c));
        self.scratch_name
            .update(cx, |v, c| v.set_value(s.label, w, c));
        self.scratch_view = Some(ScratchView::Edit { id: id.into() });
        self.emacs.reset();
        self.scratch_editor.read(cx).focus_handle(cx).focus(w);
        cx.notify();
    }
    pub(super) fn save_scratch(&mut self, cx: &mut Context<Self>) {
        self.capture(cx);
        if self.store.can_write() && !self.drafts[self.active].archived {
            if let Some(ScratchView::Edit { id }) = &self.scratch_view {
                if let Some(s) = self.drafts[self.active]
                    .scratches
                    .iter_mut()
                    .find(|s| s.id == *id)
                {
                    s.ready = true;
                    self.dirty = true;
                }
            }
        }
        if self.save() {
            self.status = "Saved · manuscript stays current until you Keep an audition".into();
        }
        cx.notify();
    }
    pub(super) fn return_scratch(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.capture_scratch(cx);
        self.save();
        self.scratch_view = None;
        self.pending_scratch = None;
        self.editor.read(cx).focus_handle(cx).focus(w);
        cx.notify();
    }
    fn scratch_choices(&self, cx: &App) -> Vec<usize> {
        let q = self.scratch_search.read(cx).value().trim().to_lowercase();
        let mut choices: Vec<_> = self.drafts[self.active]
            .scratches
            .iter()
            .enumerate()
            .filter_map(|(i, s)| {
                rhyme_picker::fuzzy_score(
                    &q,
                    &format!("{} {} {}", s.label, s.original(), s.text).to_lowercase(),
                )
                .map(|score| (score, i))
            })
            .collect();
        choices.sort_by_key(|v| *v);
        choices.into_iter().map(|(_, i)| i).collect()
    }
    pub(super) fn open_scratch_picker(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.welcome {
            return;
        }
        self.capture(cx);
        self.save();
        self.pending_chord = None;
        self.pending_rhyme = None;
        self.pending_scratch = Some(ScratchPicker {
            selected: 0,
            scroll: ScrollHandle::new(),
        });
        self.scratch_search.update(cx, |s, c| s.set_value("", w, c));
        self.scratch_search.read(cx).focus_handle(cx).focus(w);
        cx.notify();
    }
    pub(super) fn step_scratch(&mut self, delta: isize, cx: &mut Context<Self>) {
        let n = self.scratch_choices(cx).len();
        if let Some(p) = &mut self.pending_scratch {
            p.selected = p
                .selected
                .saturating_add_signed(delta)
                .min(n.saturating_sub(1));
            p.scroll.scroll_to_item(p.selected);
        }
        cx.notify();
    }
    pub(super) fn cancel_scratch_picker(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.pending_scratch = None;
        if matches!(self.scratch_view, Some(ScratchView::Edit { .. })) {
            self.scratch_editor.read(cx).focus_handle(cx).focus(w);
        } else if self.scratch_view.is_some() {
            self.home_focus.focus(w);
        } else {
            self.editor.read(cx).focus_handle(cx).focus(w);
        }
        cx.notify();
    }
    pub(super) fn confirm_scratch(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = &self.pending_scratch else {
            return;
        };
        let Some(&i) = self.scratch_choices(cx).get(p.selected) else {
            return;
        };
        let id = self.drafts[self.active].scratches[i].id.clone();
        self.audition_scratch(&id, w, cx);
    }
    pub(super) fn audition_scratch(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        self.capture(cx);
        self.save();
        self.pending_scratch = None;
        let d = &self.drafts[self.active];
        let Some(s) = d.scratches.iter().find(|s| s.id == id) else {
            return;
        };
        self.scratch_context = false;
        let preview = s.preview(&d.body);
        let body = d.body.clone();
        self.scratch_view = None;
        self.scratch_view = Some(match preview {
            Some((preview, range)) => {
                self.scratch_editor
                    .update(cx, |s, c| s.set_value(preview, w, c));
                ScratchView::Audition {
                    id: id.into(),
                    body,
                    range,
                }
            }
            None => ScratchView::Conflict { id: id.into() },
        });
        self.home_focus.focus(w);
        cx.notify();
    }
    fn retarget_scratch(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if !self.store.can_write() || self.drafts[self.active].archived {
            return;
        }
        let Some(ScratchView::Conflict { id }) = self.scratch_view.clone() else {
            return;
        };
        let range = self.editor.read(cx).selected_byte_range();
        let d = &mut self.drafts[self.active];
        if !scratches::valid_range(&d.body, &range) {
            self.status =
                "Return to current, select the intended passage, then choose this scratch again"
                    .into();
            cx.notify();
            return;
        }
        if let Some(s) = d.scratches.iter_mut().find(|s| s.id == id) {
            s.anchor_body = d.body.clone();
            s.anchor_range = range;
        }
        self.dirty = true;
        self.audition_scratch(&id, w, cx);
    }
    pub(super) fn keep_scratch(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(ScratchView::Audition { id, body, range }) = self.scratch_view.clone() else {
            return;
        };
        if !self.store.can_write() || self.drafts[self.active].archived {
            return;
        }
        self.capture(cx);
        if self.drafts[self.active].body != body {
            self.scratch_view = Some(ScratchView::Conflict { id });
            cx.notify();
            return;
        }
        let Some(s) = self.drafts[self.active]
            .scratches
            .iter()
            .find(|s| s.id == id)
            .cloned()
        else {
            return;
        };
        self.drafts[self.active].checkpoint(&format!("Before adopting {}", s.label));
        let utf16 =
            body[..range.start].encode_utf16().count()..body[..range.end].encode_utf16().count();
        self.scratch_view = None;
        self.emacs.reset();
        self.editor.update(cx, |v, c| {
            v.replace_text_in_range(Some(utf16), &s.text, w, c)
        });
        self.capture(cx);
        let after = self.drafts[self.active].body.clone();
        scratches::adopted(
            &mut self.drafts[self.active].scratches,
            &body,
            &range,
            &after,
            s.text.len(),
        );
        self.remember_chord_state();
        self.dirty = true;
        self.save();
        self.editor.read(cx).focus_handle(cx).focus(w);
        self.status = "Alternative adopted · C-/ undo · original preserved in History".into();
        cx.notify();
    }
    pub(super) fn scratch_workbench(&self, cx: &mut Context<Self>) -> Div {
        let view = self.scratch_view.as_ref().unwrap();
        let id = view.id().to_owned();
        let Some(s) = self.drafts[self.active]
            .scratches
            .iter()
            .find(|s| s.id == id)
        else {
            return div();
        };
        let editing = matches!(view, ScratchView::Edit { .. });
        let conflict = matches!(view, ScratchView::Conflict { .. });
        let context_before = s.base_body[..s.base_range.start]
            .lines()
            .rev()
            .take(2)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n");
        let context_after = s.base_body[s.base_range.end..]
            .lines()
            .take(3)
            .collect::<Vec<_>>()
            .join("\n");
        div().track_focus(&self.home_focus).flex_1().min_w_0().min_h_0().p_5().flex().flex_col().gap_3()
            .child(label(if editing{"SCRATCH · edits autosave · original stays current"}else if conflict{"SOURCE CHANGED · choose a target explicitly"}else{"AUDITION · preview only · manuscript unchanged"}))
            .when(editing,|d|d.child(Input::new(&self.scratch_name).disabled(!self.store.can_write() || self.drafts[self.active].archived)))
            .when(!editing,|d|d.child(div().text_xl().child(s.label.clone())))
            .child(div().flex().flex_wrap().gap_2()
                .child(chip("return-scratch","Return to current ⌘↵").on_click(cx.listener(|t,_,w,c|t.return_scratch(w,c))))
                .when(editing,|d|d.child(chip("save-scratch","Save scratch ⌘S").on_click(cx.listener(|t,_,_,c|t.save_scratch(c)))))
                .when(editing,|d|{let id=id.clone();d.child(chip("audition-scratch","Audition").on_click(cx.listener(move|t,_,w,c|t.audition_scratch(&id,w,c))))})
                .when(!editing && !conflict,|d|d.child(chip("scratch-context",if self.scratch_context {"Compare passages"}else{"Show in context"}).on_click(cx.listener(|t,_,_,c|{t.scratch_context=!t.scratch_context;c.notify()}))))
                .when(!editing && !conflict,|d|d.child(chip("keep-scratch","Keep ⌘⇧↵").on_click(cx.listener(|t,_,w,c|t.keep_scratch(w,c)))))
                .when(!editing,|d|{let id=id.clone();d.child(chip("edit-scratch","Edit scratch").on_click(cx.listener(move|t,_,w,c|t.edit_scratch(&id,w,c))))}))
            .when(editing,|d|d.child(label(if s.ready{"Ready · saved separately"}else{"Working alternative · ⌘S marks ready"})).child(label(context_before)))
            .when(!conflict && (editing || self.scratch_context),|d|d.child(Input::new(&self.scratch_editor).appearance(false).h_full().font_family(self.preferences.resolved_family(&self.manuscript_fonts).to_owned()).text_size(px(self.preferences.font_size as f32)).line_height(relative(self.preferences.line_height())).disabled(!editing || !self.store.can_write() || self.drafts[self.active].archived)))
            .when(!editing && !conflict && !self.scratch_context, |d| {
                let original = if let ScratchView::Audition {body,range,..} = view { body.get(range.clone()).unwrap_or(s.original()) } else { s.original() };
                d.child(self.compare_scratch_passages(original, &s.text))
            })
            .when(editing,|d|d.child(label(context_after)))
            .when(conflict,|d|d.child(label("The original passage changed. Return and select the intended replacement, then reopen this alternative. Nothing will be overwritten automatically."))
                .child(chip("retarget-scratch","Preview over current selection").on_click(cx.listener(|t,_,w,c|t.retarget_scratch(w,c))))
                .child(div().id("scratch-comparison").overflow_y_scroll().flex_1().min_h_0().flex().flex_col().gap_4()
                    .child(label("ORIGINAL PASSAGE")).child(s.original().to_owned())
                    .child(label("ALTERNATIVE")).child(s.text.clone())
                    .child(label("CURRENT MANUSCRIPT")).child(self.drafts[self.active].body.clone())))
    }
    pub(super) fn scratch_picker_popup(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let matches = self.scratch_choices(cx);
        let selected = self.pending_scratch.as_ref().unwrap().selected;
        div()
            .id("scratch-backdrop")
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|t, _, w, c| t.cancel_scratch_picker(w, c)),
            )
            .child(floating::at(
                self.popup_anchor(self.editor.read(cx).cursor(), cx),
                floating::surface()
                    .id("scratch-picker")
                    .key_context("ScratchPicker")
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .w(px(360.))
                    .p_3()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(div().text_sm().child("Passage alternatives"))
                    .child(floating::query(&self.scratch_search))
                    .child(
                        div()
                            .id("scratch-results")
                            .track_scroll(&self.pending_scratch.as_ref().unwrap().scroll)
                            .max_h(px(280.))
                            .overflow_y_scroll()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .children(matches.iter().enumerate().map(|(row, &i)| {
                                let s = &self.drafts[self.active].scratches[i];
                                let id = s.id.clone();
                                div()
                                    .id(("scratch-choice", row))
                                    .p_2()
                                    .flex_shrink_0()
                                    .rounded_md()
                                    .bg(if row == selected {
                                        rgba(floating::selected())
                                    } else {
                                        rgba(0x00000000)
                                    })
                                    .cursor_pointer()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(format!(
                                        "{} · {}",
                                        s.label,
                                        if s.ready { "Ready" } else { "Working" }
                                    ))
                                    .child(label(
                                        s.text
                                            .lines()
                                            .next()
                                            .unwrap_or("(empty alternative)")
                                            .chars()
                                            .take(65)
                                            .collect::<String>(),
                                    ))
                                    .on_click(
                                        cx.listener(move |t, _, w, c| {
                                            t.audition_scratch(&id, w, c)
                                        }),
                                    )
                            })),
                    )
                    .when(matches.is_empty(), |d| {
                        d.child(label(
                            "No alternatives found. Select a passage and press ⌘⇧D to create one.",
                        ))
                    })
                    .child(label("↑ ↓ choose · Enter auditions · Esc / C-g closes"))
                    .child(
                        floating::chip("close-scratches", "Close")
                            .on_click(cx.listener(|t, _, w, c| t.cancel_scratch_picker(w, c))),
                    ),
            ))
    }
}

impl Verse {
    fn compare_scratch_passages(&self, original: &str, alternative: &str) -> Div {
        let dictionary = dictionary();
        let left = dictionary.analyze(original);
        let right = dictionary.analyze(alternative);
        // Analyze both passages together so A means the same sound on both sides.
        let combined = format!("{original}\n\n{alternative}");
        let annotations =
            dictionary.gutter_with_readings(&combined, &dictionary.analyze(&combined), &[]);
        let offset = original.split('\n').count() + 1;
        let totals = |document: &words::Document| {
            let min: usize = document.lines.iter().map(|l| l.min).sum();
            let max: usize = document.lines.iter().map(|l| l.max).sum();
            let estimated = document.lines.iter().any(|l| l.estimated > 0);
            let count = if min == max {
                min.to_string()
            } else {
                format!("{min}–{max}")
            };
            format!(
                "{} words · {}{count} syllables",
                document.words,
                if estimated { "~" } else { "" }
            )
        };
        let a: Vec<_> = original.split('\n').collect();
        let b: Vec<_> = alternative.split('\n').collect();
        let rows = scratch_compare::rows(original, alternative);
        let column = |text: Option<&str>,
                      changes: &[Range<usize>],
                      annotation: Option<&words::GutterAnnotation>| {
            let highlights = changes
                .iter()
                .cloned()
                .map(|range| {
                    (
                        range,
                        HighlightStyle {
                            background_color: Some(rgb(theme::palette().selection).into()),
                            color: Some(rgb(theme::palette().focus).into()),
                            font_weight: Some(FontWeight::BOLD),
                            ..Default::default()
                        },
                    )
                })
                .collect::<Vec<_>>();
            div()
                .flex_1()
                .min_w_0()
                .p_3()
                .flex()
                .flex_col()
                .gap_1()
                .when(text.is_none(), |d| d.bg(rgb(theme::palette().recessed)))
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(theme::palette().accent))
                        .child(
                            annotation
                                .map(|v| format!("SY {} · SC {}", v.syllables, v.scheme))
                                .unwrap_or_default(),
                        ),
                )
                .child(
                    div()
                        .font_family(
                            self.preferences
                                .resolved_family(&self.manuscript_fonts)
                                .to_owned(),
                        )
                        .text_size(px(self.preferences.font_size as f32))
                        .line_height(relative(1.5))
                        .child(
                            StyledText::new(text.unwrap_or("").to_owned())
                                .with_highlights(highlights),
                        ),
                )
        };
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(label("CURRENT PASSAGE"))
                            .child(label(totals(&left))),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(label("ALTERNATIVE"))
                            .child(label(totals(&right))),
                    ),
            )
            .child(label(
                "Dictionary estimates · SY syllables · SC shared end-rhyme groups · ~ uncertain",
            ))
            .when(original == alternative, |d| {
                d.child(label("These passages are identical."))
            })
            .child(
                div()
                    .id("scratch-side-by-side")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .children(rows.iter().enumerate().map(|(i, row)| {
                        div()
                            .id(("scratch-compare-row", i))
                            .flex()
                            .border_b_1()
                            .border_color(rgb(theme::palette().border))
                            .child(column(
                                row.left.map(|n| a[n]),
                                &row.removed,
                                row.left
                                    .and_then(|n| annotations.get(n))
                                    .and_then(Option::as_ref),
                            ))
                            .child(column(
                                row.right.map(|n| b[n]),
                                &row.added,
                                row.right
                                    .and_then(|n| annotations.get(offset + n))
                                    .and_then(Option::as_ref),
                            ))
                    })),
            )
    }
}
