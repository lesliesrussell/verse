//! Explicit task → read-only response → scratch comparison.
use super::{Passage, Provider, Reply};
use crate::*;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
#[derive(Default)]
pub(crate) struct Assistant {
    pub open: bool,
    pub busy: bool,
    pub provider: Provider,
    pub passage: Option<Passage>,
    pub reply: Option<Reply>,
    pub error: Option<String>,
    generation: u64,
    cancel: Arc<AtomicBool>,
    task: Option<Task<()>>,
    whole_draft: bool,
    show_passage: bool,
}
impl Assistant {
    pub fn cancel(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
        self.generation += 1;
        self.task = None;
        self.busy = false;
    }
}
impl Verse {
    pub(crate) fn close_assistant(&mut self, w: &mut Window, c: &mut Context<Self>) {
        self.assistant.cancel();
        self.assistant.open = false;
        self.restore_popup_focus(w, c);
        c.notify();
    }
    pub(crate) fn open_assistant(&mut self, w: &mut Window, c: &mut Context<Self>) {
        if self.assistant.open {
            self.close_assistant(w, c);
            return;
        }
        if self.welcome || !self.can_edit_manuscript() {
            return;
        }
        self.capture(c);
        let e = self.editor.read(c);
        let body = e.value().to_string();
        let selected = e.selected_byte_range();
        let range = if selected.is_empty() {
            let Some(line) = manuscript::lines(&body)
                .into_iter()
                .find(|l| l.range.start <= e.cursor() && e.cursor() <= l.range.end)
            else {
                return;
            };
            line.range
        } else {
            selected
        };
        match Passage::new(&self.drafts[self.active], body, range) {
            Ok(p) => {
                self.assistant.passage = Some(p);
                self.assistant.error = None
            }
            Err(e) => {
                self.notice = Some(e.to_string());
                c.notify();
                return;
            }
        }
        self.assistant.open = true;
        self.assistant.reply = None;
        self.assistant.whole_draft = false;
        self.assistant.show_passage = false;
        self.performance_editor = None;
        self.replace_pending = None;
        self.pending_scratch = None;
        self.pending_chord = None;
        self.pending_rhyme = None;
        self.inspector = None;
        self.export_open = false;
        self.word_settings_open = false;
        self.preferences_open = false;
        self.tools_open = false;
        self.history_open = false;
        self.assistant_input.read(c).focus_handle(c).focus(w);
        c.notify();
    }
    fn assistant_current(&self, c: &App) -> bool {
        self.assistant.passage.as_ref().is_some_and(|p| {
            p.still_current(&self.drafts[self.active], &self.editor.read(c).value())
        })
    }
    fn assistant_scope(&mut self, c: &mut Context<Self>) {
        self.assistant.cancel();
        self.assistant.reply = None;
        self.assistant.error = None;
        if !self.assistant_current(c) {
            self.assistant.error = Some(
                "The manuscript changed. Reopen Ask an assistant to choose a fresh passage.".into(),
            );
            c.notify();
            return;
        }
        if let Some(p) = &mut self.assistant.passage {
            if !self.assistant.whole_draft {
                if p.body.len() > 32000 {
                    self.assistant.error = Some("Choose a passage smaller than 32 KB.".into());
                    c.notify();
                    return;
                }
                p.range = 0..p.body.len();
                self.assistant.whole_draft = true;
            } else {
                // Reopening the tool is explicit and restores the original editor selection.
                let selection = self.editor.read(c).selected_byte_range();
                p.range = if selection.is_empty() {
                    manuscript::lines(&p.body)
                        .into_iter()
                        .find(|l| {
                            l.range.start <= self.editor.read(c).cursor()
                                && self.editor.read(c).cursor() <= l.range.end
                        })
                        .map(|l| l.range)
                        .unwrap_or(0..0)
                } else {
                    selection
                };
                self.assistant.whole_draft = false;
            }
        }
        c.notify();
    }
    pub(crate) fn ask_assistant(&mut self, c: &mut Context<Self>) {
        if !self.assistant.open || self.assistant.busy {
            return;
        }
        if !self.assistant_current(c) {
            self.assistant.error = Some(
                "The manuscript changed. Reopen Ask an assistant to choose a fresh passage.".into(),
            );
            c.notify();
            return;
        }
        let p = self.assistant.passage.clone().unwrap();
        let task = self.assistant_input.read(c).value().to_string();
        let prompt = match p.prompt(&task) {
            Ok(v) => v,
            Err(e) => {
                self.assistant.error = Some(e.to_string());
                c.notify();
                return;
            }
        };
        self.assistant.cancel();
        self.assistant.reply = None;
        self.assistant.error = None;
        self.assistant.busy = true;
        let generation = self.assistant.generation;
        let provider = self.assistant.provider;
        let cancel = Arc::new(AtomicBool::new(false));
        self.assistant.cancel = cancel.clone();
        self.assistant.task=Some(c.spawn(async move|this,c|{
   let result=c.background_executor().spawn(async move{super::runner::run(provider,prompt,cancel)}).await;
   let _=this.update(c,|t,c|{if !t.assistant.open||t.assistant.generation!=generation{return}t.assistant.busy=false;match result{Ok(reply)=>{t.assistant.reply=Some(reply);if !t.assistant_current(c){t.assistant.error=Some("The manuscript changed. These proposals cannot be compared against it. Reopen to start a fresh task.".into());}},Err(e)=>t.assistant.error=Some(e.to_string())}c.notify();});
  }));
        c.notify();
    }
    fn assistant_scratch(&mut self, index: usize, w: &mut Window, c: &mut Context<Self>) {
        if !self.can_edit_manuscript() || !self.assistant_current(c) {
            self.assistant.error =
                Some("The manuscript changed. Reopen to start a fresh task.".into());
            c.notify();
            return;
        }
        let Some(p) = self.assistant.passage.clone() else {
            return;
        };
        let Some(a) = self
            .assistant
            .reply
            .as_ref()
            .and_then(|r| r.alternatives.get(index))
            .cloned()
        else {
            return;
        };
        self.capture(c);
        let draft = &mut self.drafts[self.active];
        let Some(mut scratch) =
            scratches::Scratch::new(&p.body, p.range, draft.scratches.len() + 1)
        else {
            return;
        };
        scratch.text = a.text;
        scratch.label = format!("{} · {}", self.assistant.provider.label(), a.label);
        scratch.ready = true;
        let id = scratch.id.clone();
        draft.scratches.push(scratch);
        self.dirty = true;
        // Do not leave the response for comparison if saving failed.
        if !self.save() {
            self.assistant.error = Some(
                "The scratch could not be saved. Check the storage message before continuing."
                    .into(),
            );
            c.notify();
            return;
        }
        self.assistant.cancel();
        self.assistant.open = false;
        self.audition_scratch(&id, w, c);
    }
    pub(crate) fn assistant_popup(&self, c: &mut Context<Self>) -> AnyElement {
        let p = self.assistant.passage.as_ref().unwrap();
        let current = self.assistant_current(c);
        let surface =
            floating::surface()
                .id("assistant-surface")
                .key_context("AssistantTask")
                .track_focus(&self.assistant_focus)
                .on_action(c.listener(|t, _: &CloseAssistant, w, c| t.close_assistant(w, c)))
                .on_action(c.listener(|t, _: &ReturnScratch, _, c| t.ask_assistant(c)))
                .capture_key_down(c.listener(Self::prefix_edit_key))
                .on_action(c.listener(|t, _: &AskAssistant, _, c| t.ask_assistant(c)))
                .on_mouse_down(MouseButton::Left, |_, _, c| c.stop_propagation())
                .w(px(440.))
                .p_3()
                .flex()
                .flex_col()
                .gap_2()
                .text_sm()
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .items_center()
                        .child("Ask an assistant")
                        .child(
                            floating::chip("assistant-close", "×")
                                .on_click(c.listener(|t, _, w, c| t.close_assistant(w, c))),
                        ),
                )
                .child(
                    div().flex().gap_1().children(
                        [Provider::Codex, Provider::Claude]
                            .into_iter()
                            .map(|provider| {
                                floating::chip(
                                    ("assistant-provider", provider as usize),
                                    provider.label(),
                                )
                                .when(provider == self.assistant.provider, |d| {
                                    d.bg(rgba(floating::selected()))
                                })
                                .on_click(c.listener(
                                    move |t, _, _, c| {
                                        t.assistant.cancel();
                                        t.assistant.provider = provider;
                                        t.assistant.reply = None;
                                        t.assistant.error = None;
                                        c.notify()
                                    },
                                ))
                            }),
                    ),
                )
                .child(
                    div()
                        .flex()
                        .gap_1()
                        .child(
                            floating::chip(
                                "assistant-scope",
                                if self.assistant.whole_draft {
                                    "Whole draft"
                                } else {
                                    "Chosen passage"
                                },
                            )
                            .on_click(c.listener(|t, _, _, c| t.assistant_scope(c))),
                        )
                        .child(
                            floating::chip(
                                "assistant-show-passage",
                                format!(
                                    "{} {} · {} characters · {}",
                                    p.text().lines().count(),
                                    if p.text().lines().count() == 1 {
                                        "line"
                                    } else {
                                        "lines"
                                    },
                                    p.text().chars().count(),
                                    if self.assistant.show_passage {
                                        "hide"
                                    } else {
                                        "view"
                                    }
                                ),
                            )
                            .on_click(c.listener(|t, _, _, c| {
                                t.assistant.show_passage = !t.assistant.show_passage;
                                c.notify()
                            })),
                        ),
                )
                .when(self.assistant.show_passage, |d| {
                    d.child(
                        div()
                            .id("assistant-passage")
                            .max_h(px(110.))
                            .overflow_y_scroll()
                            .text_xs()
                            .child(p.text().to_owned()),
                    )
                })
                .child(
                    Input::new(&self.assistant_input)
                        .appearance(false)
                        .h(px(72.)),
                )
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            floating::chip(
                                "assistant-send",
                                if self.assistant.busy {
                                    "Working…"
                                } else {
                                    "Send task · ⌘Return"
                                },
                            )
                            .on_click(c.listener(|t, _, _, c| t.ask_assistant(c))),
                        )
                        .when(self.assistant.busy, |d| {
                            d.child(floating::chip("assistant-cancel", "Cancel task").on_click(
                                c.listener(|t, _, _, c| {
                                    t.assistant.cancel();
                                    t.assistant.error = Some("Task canceled.".into());
                                    c.notify()
                                }),
                            ))
                        }),
                )
                .child(div().text_xs().child(format!(
                    "Sends this passage to {} using your CLI account.",
                    self.assistant.provider.label()
                )))
                .child(
                    div()
                        .id("assistant-results")
                        .max_h(px(260.))
                        .overflow_y_scroll()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .when_some(self.assistant.error.clone(), |d, error| d.child(error))
                        .when_some(self.assistant.reply.as_ref(), |d, r| {
                            d.child(r.commentary.clone()).children(
                                r.alternatives.iter().enumerate().map(|(i, a)| {
                                    div()
                                        .mt_2()
                                        .child(a.label.clone())
                                        .child(
                                            div().text_xs().opacity(0.8).child(
                                                a.text.chars().take(180).collect::<String>(),
                                            ),
                                        )
                                        .when(current, |d| {
                                            d.child(
                                                floating::chip(
                                                    ("assistant-compare", i),
                                                    "Compare as scratch",
                                                )
                                                .on_click(c.listener(move |t, _, w, c| {
                                                    t.assistant_scratch(i, w, c)
                                                })),
                                            )
                                        })
                                }),
                            )
                        }),
                );
        div()
            .absolute()
            .inset_0()
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                c.listener(|t, _, w, c| t.close_assistant(w, c)),
            )
            .child(floating::at(self.popup_anchor(p.range.start, c), surface))
            .into_any_element()
    }
}
