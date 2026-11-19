//! Caret-anchored editing for writer-owned performance metadata.
use super::*;
pub(super) struct PendingPerformance {
    draft_id: String,
    body: String,
    offset: usize,
}
impl Verse {
    pub(super) fn edit_performance(&mut self, w: &mut Window, c: &mut Context<Self>) {
        if self.performance_editor.is_some() {
            self.close_performance(w, c);
            return;
        }
        if self.welcome || self.scratch_view.is_some() {
            self.status = "Return to the manuscript to edit performance directions".into();
            c.notify();
            return;
        }
        self.capture(c);
        let d = &self.drafts[self.active];
        let point = self.editor.read(c).cursor();
        let offset = manuscript::lines(&d.body)
            .iter()
            .find(|l| l.range.start <= point && point <= l.range.end)
            .map(|l| l.range.start)
            .unwrap_or(0);
        let text = d
            .directions
            .iter()
            .find(|n| n.offset == offset)
            .map(|n| n.text.clone())
            .unwrap_or_default();
        self.performance_editor = Some(PendingPerformance {
            draft_id: d.id.clone(),
            body: d.body.clone(),
            offset,
        });
        self.performance_input
            .update(c, |s, c| s.set_value(text, w, c));
        self.pending_chord = None;
        self.pending_rhyme = None;
        self.pending_scratch = None;
        self.inspector = None;
        self.collection_edit = None;
        self.tools_open = false;
        self.preferences_open = false;
        self.history_open = false;
        self.export_open = false;
        self.word_settings_open = false;
        self.performance_input.read(c).focus_handle(c).focus(w);
        c.notify();
    }
    pub(super) fn close_performance(&mut self, w: &mut Window, c: &mut Context<Self>) {
        self.performance_editor = None;
        self.restore_popup_focus(w, c);
        c.notify();
    }
    pub(super) fn save_performance(&mut self, w: &mut Window, c: &mut Context<Self>) {
        if !self.can_edit_manuscript() {
            return;
        }
        self.capture(c);
        let Some(p) = self.performance_editor.as_ref() else {
            return;
        };
        let d = &self.drafts[self.active];
        if p.draft_id != d.id || p.body != d.body {
            self.notice = Some("The manuscript changed. Reopen the direction on its line.".into());
            self.close_performance(w, c);
            return;
        }
        let offset = p.offset;
        let text = self.performance_input.read(c).value().trim().to_owned();
        if text.len() > 8192 {
            self.notice = Some("Keep a performance direction under 8,192 bytes.".into());
            c.notify();
            return;
        }
        let current = d
            .directions
            .iter()
            .find(|n| n.offset == offset)
            .map(|n| n.text.as_str())
            .unwrap_or("");
        if current == text {
            self.close_performance(w, c);
            return;
        }
        let d = &mut self.drafts[self.active];
        d.checkpoint("Before editing performance direction");
        d.directions.retain(|n| n.offset != offset);
        if !text.is_empty() {
            d.directions.push(performance::Direction {
                offset,
                text,
                original: None,
            });
            d.directions.sort_by_key(|n| n.offset);
        }
        d.updated_at = library::now();
        self.remember_chord_state();
        self.dirty = true;
        self.save();
        self.close_performance(w, c);
    }
    pub(super) fn performance_popup(&self, c: &mut Context<Self>) -> Div {
        let p = self.performance_editor.as_ref().unwrap();
        let line = manuscript::lines(&p.body)
            .into_iter()
            .find(|l| l.range.start == p.offset)
            .map(|l| l.text.to_owned())
            .unwrap_or_default();
        div()
            .absolute()
            .inset_0()
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                c.listener(|t, _, w, c| t.close_performance(w, c)),
            )
            .child(floating::at(
                self.popup_anchor(p.offset, c),
                floating::surface()
                    .id("performance-popup")
                    .key_context("PerformancePopup")
                    .capture_key_down(c.listener(Self::prefix_edit_key))
                    .on_action(c.listener(|t, _: &SavePerformance, w, c| t.save_performance(w, c)))
                    .on_action(
                        c.listener(|t, _: &ClosePerformance, w, c| t.close_performance(w, c)),
                    )
                    .on_action(c.listener(Self::edit_command))
                    .track_focus(&self.performance_focus)
                    .w(px(440.))
                    .p_3()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .on_mouse_down(MouseButton::Left, |_, _, c| c.stop_propagation())
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .child(label("PERFORMANCE DIRECTION"))
                            .child(
                                floating::chip("close-performance", "×")
                                    .on_click(c.listener(|t, _, w, c| t.close_performance(w, c))),
                            ),
                    )
                    .child(div().text_sm().truncate().child(if line.is_empty() {
                        "Empty line".to_owned()
                    } else {
                        line
                    }))
                    .child(
                        div().h(px(150.)).child(
                            Input::new(&self.performance_input)
                                .appearance(false)
                                .h_full()
                                .disabled(!self.can_edit_manuscript()),
                        ),
                    )
                    .child(label(
                        "Attached to this line · brackets are added in exported copies",
                    ))
                    .when(self.can_edit_manuscript(), |d| {
                        d.child(
                            div()
                                .flex()
                                .gap_2()
                                .child(
                                    floating::chip("save-performance", "Save · ⌘↵").on_click(
                                        c.listener(|t, _, w, c| t.save_performance(w, c)),
                                    ),
                                )
                                .child(floating::chip("remove-performance", "Remove").on_click(
                                    c.listener(|t, _, w, c| {
                                        t.performance_input.update(c, |s, c| s.set_value("", w, c));
                                        t.save_performance(w, c);
                                    }),
                                )),
                        )
                    }),
            ))
    }
}
