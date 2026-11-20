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
    setup: super::setup::Setup,
    settings_open: bool,
    testing: bool,
    picking: bool,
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
        self.testing = false;
        self.picking = false;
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
        if body
            .get(range.clone())
            .is_some_and(|text| text.trim().is_empty())
        {
            self.assistant.passage = None;
            self.assistant.error = None;
        } else {
            match Passage::new(&self.drafts[self.active], body, range) {
                Ok(p) => {
                    self.assistant.passage = Some(p);
                    self.assistant.error = None;
                }
                Err(e) => {
                    self.notice = Some(e.to_string());
                    c.notify();
                    return;
                }
            }
        }
        self.assistant.setup.refresh();
        self.assistant.provider = self.assistant.setup.config.preferred;
        if self.assistant.setup.detected[self.assistant.provider as usize]
            .path()
            .is_none()
            && self
                .assistant
                .setup
                .config
                .custom(self.assistant.provider)
                .is_none()
        {
            let other = if self.assistant.provider == Provider::Codex {
                Provider::Claude
            } else {
                Provider::Codex
            };
            if self.assistant.setup.detected[other as usize]
                .path()
                .is_some()
            {
                self.assistant.provider = other;
            }
        }
        self.assistant.settings_open = self.assistant.passage.is_none()
            || self.assistant.setup.detected[self.assistant.provider as usize]
                .path()
                .is_none();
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
            self.assistant.error = Some(if self.assistant.passage.is_none() {
                "Select a nonempty passage, then reopen Ask an assistant to send a writing task."
                    .into()
            } else {
                "The manuscript changed. Reopen Ask an assistant to choose a fresh passage.".into()
            });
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
            self.assistant.error = Some(if self.assistant.passage.is_none() {
                "Select a nonempty passage, then reopen Ask an assistant to send a writing task."
                    .into()
            } else {
                "The manuscript changed. Reopen Ask an assistant to choose a fresh passage.".into()
            });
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
        let program = match self.assistant.setup.detected[self.assistant.provider as usize].path() {
            Some(path) => path.to_owned(),
            None => {
                self.assistant.settings_open = true;
                self.assistant.error =
                    Some("Choose a program or use Detect again in connection settings.".into());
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
            let result=c.background_executor().spawn(async move{super::runner::run_with_program(provider,&program,prompt,cancel)}).await;
            let _=this.update(c,|t,c|{
                if !t.assistant.open || t.assistant.generation!=generation{return}
                t.assistant.busy=false;
                match result{
                    Ok(reply)=>{
                        t.assistant.setup.checks[provider as usize]=Some(Ok(()));
                        t.assistant.reply=Some(reply);
                        if !t.assistant_current(c){t.assistant.error=Some("The manuscript changed. These proposals cannot be compared against it. Reopen to start a fresh task.".into());}
                    }
                    Err(e)=>{
                        let message=e.to_string();
                        t.assistant.setup.checks[provider as usize]=Some(Err(message.clone()));
                        t.assistant.error=Some(message);
                    }
                }
                c.notify();
            });
        }));
        c.notify();
    }
    fn assistant_test_connection(&mut self, c: &mut Context<Self>) {
        if self.assistant.busy || self.assistant.picking {
            return;
        }
        let provider = self.assistant.provider;
        let Some(program) = self.assistant.setup.detected[provider as usize]
            .path()
            .map(std::path::Path::to_path_buf)
        else {
            self.assistant.error =
                Some("Choose the CLI program or install it, then use Detect again.".into());
            c.notify();
            return;
        };
        self.assistant.cancel();
        self.assistant.error = None;
        self.assistant.testing = true;
        self.assistant.busy = true;
        self.assistant.setup.checks[provider as usize] = None;
        let generation = self.assistant.generation;
        let cancel = Arc::new(AtomicBool::new(false));
        self.assistant.cancel = cancel.clone();
        self.assistant.task = Some(c.spawn(async move |this, c| {
            let result = c
                .background_executor()
                .spawn(async move { super::runner::test_connection(provider, &program, cancel) })
                .await;
            let _ = this.update(c, |t, c| {
                if !t.assistant.open || t.assistant.generation != generation {
                    return;
                }
                t.assistant.busy = false;
                t.assistant.testing = false;
                t.assistant.setup.checks[provider as usize] =
                    Some(result.map_err(|e| e.to_string()));
                c.notify();
            });
        }));
        c.notify();
    }
    fn assistant_choose_program(&mut self, w: &mut Window, c: &mut Context<Self>) {
        if self.assistant.picking {
            return;
        }
        self.assistant.cancel();
        self.assistant.error = None;
        self.assistant.picking = true;
        let provider = self.assistant.provider;
        let generation = self.assistant.generation;
        let paths = c.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(format!("Choose the {} CLI executable", provider.label()).into()),
        });
        c.spawn_in(w, async move |this, c| {
            let result = paths.await;
            let _ = this.update_in(c, |t, w, c| {
                if !t.assistant.open
                    || t.assistant.provider != provider
                    || t.assistant.generation != generation
                {
                    return;
                }
                t.assistant.picking = false;
                match result {
                    Ok(Ok(Some(paths))) => {
                        if let Some(path) = paths.into_iter().next() {
                            match super::setup::validate_program(&path) {
                                Ok(()) => {
                                    t.assistant.setup.config.set_custom(provider, Some(path));
                                    t.assistant.setup.config.preferred = provider;
                                    t.assistant.setup.save();
                                    t.assistant.setup.refresh();
                                    t.assistant.reply = None;
                                }
                                Err(e) => t.assistant.error = Some(e.to_string()),
                            }
                        }
                    }
                    Ok(Ok(None)) => {}
                    _ => {
                        t.assistant.error =
                            Some("The program picker could not open. Try again.".into())
                    }
                }
                t.assistant_focus.focus(w);
                c.notify();
            });
        })
        .detach();
        c.notify();
    }
    fn assistant_setup(&self, c: &mut Context<Self>) -> AnyElement {
        let provider = self.assistant.provider;
        let i = provider as usize;
        let detected = &self.assistant.setup.detected[i];
        let status = if self.assistant.testing && self.assistant.busy {
            "Testing connection…".to_owned()
        } else {
            match &self.assistant.setup.checks[i] {
                Some(Ok(())) => "Connected · writing response verified".into(),
                Some(Err(error)) => error.clone(),
                None => {
                    if detected.path().is_some() {
                        "Detected · connection not tested".into()
                    } else {
                        "Not detected".into()
                    }
                }
            }
        };
        div()
            .id("assistant-connection-settings")
            .max_h(px(190.))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().text_xs().child("CONNECTION"))
            .child(status)
            .child(div().text_xs().child(match detected {
                super::setup::Detection::Found { path, custom } => format!(
                    "{} · {}",
                    if *custom {
                        "Custom program"
                    } else {
                        "Automatically found"
                    },
                    path.display()
                ),
                super::setup::Detection::Missing(message) => message.clone(),
            }))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_1()
                    .child(
                        floating::chip(
                            "assistant-test-connection",
                            if self.assistant.testing {
                                "Testing…"
                            } else {
                                "Test connection"
                            },
                        )
                        .on_click(c.listener(|t, _, _, c| t.assistant_test_connection(c))),
                    )
                    .child(
                        floating::chip("assistant-choose-program", "Choose program…")
                            .on_click(c.listener(|t, _, w, c| t.assistant_choose_program(w, c))),
                    )
                    .child(
                        floating::chip("assistant-detect-again", "Detect again").on_click(
                            c.listener(|t, _, _, c| {
                                t.assistant.cancel();
                                t.assistant.setup.refresh();
                                t.assistant.setup.checks = [None, None];
                                t.assistant.error = None;
                                c.notify()
                            }),
                        ),
                    )
                    .when(
                        self.assistant.setup.config.custom(provider).is_some(),
                        |d| {
                            d.child(
                                floating::chip("assistant-use-auto", "Use automatic detection")
                                    .on_click(c.listener(|t, _, _, c| {
                                        t.assistant.cancel();
                                        let provider = t.assistant.provider;
                                        t.assistant.setup.config.set_custom(provider, None);
                                        t.assistant.setup.save();
                                        t.assistant.setup.refresh();
                                        t.assistant.reply = None;
                                        t.assistant.error = None;
                                        c.notify()
                                    })),
                            )
                        },
                    ),
            )
            .child(div().text_xs().child(
                "Test sends a synthetic message using your CLI account; no manuscript is sent.",
            ))
            .when_some(self.assistant.setup.warning.clone(), |d, message| {
                d.child(message)
            })
            .into_any_element()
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
        let p = self.assistant.passage.as_ref();
        let text = p.map(Passage::text).unwrap_or("");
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
                            floating::chip("assistant-settings", "⚙").on_click(c.listener(
                                |t, _, _, c| {
                                    t.assistant.settings_open = !t.assistant.settings_open;
                                    c.notify()
                                },
                            )),
                        )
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
                                        t.assistant.setup.config.preferred = provider;
                                        t.assistant.setup.save();
                                        t.assistant.reply = None;
                                        t.assistant.error = None;
                                        c.notify()
                                    },
                                ))
                            }),
                    ),
                )
                .when(self.assistant.settings_open, |d| {
                    d.child(self.assistant_setup(c))
                })
                .when(p.is_some(), |d| d.child(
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
                                    text.lines().count(),
                                    if text.lines().count() == 1 {
                                        "line"
                                    } else {
                                        "lines"
                                    },
                                    text.chars().count(),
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
                ))
                .when(self.assistant.show_passage, |d| {
                    d.child(
                        div()
                            .id("assistant-passage")
                            .max_h(px(110.))
                            .overflow_y_scroll()
                            .text_xs()
                            .child(text.to_owned()),
                    )
                })
                .when(p.is_none(),|d|d.child(div().text_xs().child("Connection setup works without a manuscript. Select a passage before sending a writing task.")))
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
                            d.child(floating::chip("assistant-cancel", if self.assistant.testing {"Cancel test"}else{"Cancel task"}).on_click(
                                c.listener(|t, _, _, c| {
                                    let testing=t.assistant.testing;
                                    t.assistant.cancel();
                                    t.assistant.error = Some(if testing {"Connection test canceled."} else {"Task canceled."}.into());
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
            .child(floating::at(
                self.popup_anchor(p.map_or(self.editor.read(c).cursor(), |p| p.range.start), c),
                surface,
            ))
            .into_any_element()
    }
}
