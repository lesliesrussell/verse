//! Literal, scoped query replacement in a compact floating writing tool.
use super::*;
use gpui::EntityInputHandler;
use std::ops::Range;
pub(super) struct PendingReplace {
    target: Entity<InputState>,
    body: String,
    scope: Range<usize>,
    next: usize,
    current: Option<Range<usize>>,
    query: String,
}
impl Verse {
    pub(super) fn open_replace(&mut self, w: &mut Window, c: &mut Context<Self>) {
        let Some(target) = self.editing_input(w, c).filter(|i| {
            i.entity_id() == self.editor.entity_id()
                || i.entity_id() == self.scratch_editor.entity_id()
        }) else {
            return;
        };
        if !self.store.can_write() || self.drafts[self.active].archived {
            return;
        }
        self.capture(c);
        let body = target.read(c).value().to_string();
        let selection = target.read(c).selected_byte_range();
        let scope = if selection.is_empty() {
            0..body.len()
        } else {
            selection
        };
        self.replace_pending = Some(PendingReplace {
            target,
            body,
            scope: scope.clone(),
            next: scope.start,
            current: None,
            query: String::new(),
        });
        self.performance_editor = None;
        self.pending_scratch = None;
        self.collection_edit = None;
        self.tools_open = false;
        self.preferences_open = false;
        self.history_open = false;
        self.export_open = false;
        self.word_settings_open = false;
        self.pending_chord = None;
        self.pending_rhyme = None;
        self.inspector = None;
        self.replace_query.update(c, |s, c| s.set_value("", w, c));
        self.replace_value.update(c, |s, c| s.set_value("", w, c));
        self.replace_query.read(c).focus_handle(c).focus(w);
        c.notify();
    }
    pub(super) fn close_replace(&mut self, w: &mut Window, c: &mut Context<Self>) {
        if let Some(p) = self.replace_pending.take() {
            p.target.read(c).focus_handle(c).focus(w)
        }
        c.notify();
    }
    pub(super) fn review_replace(
        &mut self,
        replace: bool,
        all: bool,
        w: &mut Window,
        c: &mut Context<Self>,
    ) {
        let query = self.replace_query.read(c).value().to_string();
        let value = self.replace_value.read(c).value().to_string();
        if query.is_empty() {
            return;
        }
        let Some(p) = self.replace_pending.as_mut() else {
            return;
        };
        if p.target.read(c).value().as_str() != p.body {
            self.notice =
                Some("The writing changed. Reopen Replace to choose its scope again.".into());
            self.close_replace(w, c);
            return;
        }
        if p.query != query {
            p.query = query.clone();
            p.next = p.scope.start;
            p.current = None;
        }
        let (range, replacement) = if all {
            let range = p.current.as_ref().map_or(p.next, |r| r.start)..p.scope.end;
            let replacement = p.body[range.clone()].replace(&query, &value);
            (range, replacement)
        } else if replace {
            if let Some(r) = p.current.take() {
                (r, value.clone())
            } else {
                self.find_replace_match(w, c);
                return;
            }
        } else {
            self.find_replace_match(w, c);
            return;
        };
        let old_len = range.len();
        let end = range.start + replacement.len();
        let utf16 = p.body[..range.start].encode_utf16().count()
            ..p.body[..range.end].encode_utf16().count();
        p.body.replace_range(range, &replacement);
        p.scope.end = p.scope.end - old_len + replacement.len();
        p.next = end;
        p.current = None;
        p.target.update(c, |s, c| {
            s.replace_text_in_range(Some(utf16), &replacement, w, c)
        });
        self.find_replace_match(w, c);
    }
    fn find_replace_match(&mut self, w: &mut Window, c: &mut Context<Self>) {
        let Some(p) = self.replace_pending.as_mut() else {
            return;
        };
        let query = self.replace_query.read(c).value().to_string();
        if query.is_empty() {
            return;
        }
        if p.query != query {
            p.query = query.clone();
            p.next = p.scope.start;
        }
        p.current = p.body[p.next..p.scope.end].find(&query).map(|i| {
            let a = p.next + i;
            a..a + query.len()
        });
        if let Some(r) = &p.current {
            p.next = r.end;
            p.target
                .update(c, |s, c| s.set_editing_selection(r.start, r.end, c));
            self.status = "Replace: review this match · Replace, Skip, or Remaining".into();
        } else {
            self.status = "No more matches in the chosen scope".into();
        }
        self.replace_focus.focus(w);
        c.notify();
    }
    pub(super) fn replace_popup(&self, c: &mut Context<Self>) -> Div {
        let p = self.replace_pending.as_ref().unwrap();
        let offset = p.target.read(c).cursor();
        let position = p
            .target
            .read(c)
            .overlay_position(offset)
            .map(|(p, h)| p + point(px(0.), h))
            .unwrap_or(point(px(300.), px(200.)));
        div()
            .absolute()
            .inset_0()
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                c.listener(|t, _, w, c| t.close_replace(w, c)),
            )
            .child(floating::at(
                position,
                floating::surface()
                    .id("query-replace")
                    .key_context("QueryReplace")
                    .track_focus(&self.replace_focus)
                    .capture_key_down(c.listener(Self::prefix_edit_key))
                    .w(px(340.))
                    .p_3()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .on_mouse_down(MouseButton::Left, |_, _, c| c.stop_propagation())
                    .capture_key_down(c.listener(|t, e: &KeyDownEvent, w, c| {
                        let key = &e.keystroke;
                        if t.replace_focus.is_focused(w)
                            && !key.modifiers.control
                            && !key.modifiers.platform
                            && !key.modifiers.alt
                        {
                            let handled = match key.key.as_str() {
                                "y" | "space" => {
                                    t.review_replace(true, false, w, c);
                                    true
                                }
                                "n" | "backspace" => {
                                    t.review_replace(false, false, w, c);
                                    true
                                }
                                "!" => {
                                    t.review_replace(true, true, w, c);
                                    true
                                }
                                "q" | "enter" => {
                                    t.close_replace(w, c);
                                    true
                                }
                                _ => false,
                            };
                            if handled {
                                w.prevent_default();
                                c.stop_propagation();
                                return;
                            }
                        }
                        if key.key == "enter" && !t.replace_focus.is_focused(w) {
                            t.review_replace(false, false, w, c);
                            w.prevent_default();
                            c.stop_propagation();
                            return;
                        }
                        if e.keystroke.key == "escape"
                            || (e.keystroke.modifiers.control && e.keystroke.key == "g")
                        {
                            t.close_replace(w, c);
                            w.prevent_default();
                            c.stop_propagation();
                        }
                    }))
                    .on_action(c.listener(|t, a: &EmacsCommand, w, c| {
                        if t.replace_focus.is_focused(w)
                            && matches!(a.command, emacs::Command::Undo | emacs::Command::Redo)
                        {
                            if let Some(p) = &t.replace_pending {
                                let target = p.target.clone();
                                t.emacs.execute(a.command, &target, w, c);
                            }
                            t.close_replace(w, c);
                        } else {
                            t.edit_command(a, w, c)
                        }
                    }))
                    .child(label("REPLACE · literal · selected passage or manuscript"))
                    .child(floating::query(&self.replace_query))
                    .child(Input::new(&self.replace_value).appearance(false))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(floating::chip("replace-find", "Find / Skip").on_click(
                                c.listener(|t, _, w, c| t.review_replace(false, false, w, c)),
                            ))
                            .child(floating::chip("replace-one", "Replace").on_click(
                                c.listener(|t, _, w, c| t.review_replace(true, false, w, c)),
                            ))
                            .child(floating::chip("replace-rest", "Remaining").on_click(
                                c.listener(|t, _, w, c| t.review_replace(true, true, w, c)),
                            )),
                    )
                    .child(label(if p.current.is_some() {
                        "y replace · n skip · ! remaining · q close · C-/ undo"
                    } else {
                        "Find a match to begin · Esc / C-g closes"
                    })),
            ))
    }
}
