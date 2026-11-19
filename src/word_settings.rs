//! Compact, live word-desk filters, anchored to the gear beside the query.
use super::*;
use gpui_component::{
    Sizable as _,
    button::{Button, ButtonVariants as _},
    popover::{Popover, PopoverState},
    slider::Slider,
};
impl Verse {
    pub(super) fn set_word_filters(
        &mut self,
        mode: RhymeMode,
        value: u8,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let value = value.min(3);
        if !self.store.can_write() {
            self.syllable_slider.update(cx, |s, c| {
                s.set_value(self.preferences.syllable_filter as f32, w, c)
            });
            return;
        }
        if self.preferences.rhyme_mode == mode && self.preferences.syllable_filter == value {
            return;
        }
        self.capture(cx);
        self.preferences.rhyme_mode = mode;
        self.preferences.syllable_filter = value;
        self.rhyme_page = 0;
        self.syllable_slider
            .update(cx, |s, c| s.set_value(value as f32, w, c));
        self.dirty = true;
        if self.save() {
            self.status = "Next word settings saved".into();
        }
        cx.notify();
    }
    fn set_word_syllables(&mut self, value: u8, w: &mut Window, cx: &mut Context<Self>) {
        self.set_word_filters(self.preferences.rhyme_mode, value, w, cx);
    }
    pub(super) fn word_settings_gear(&self, cx: &mut Context<Self>) -> Popover {
        let view = cx.entity().downgrade();
        let on_change = view.clone();
        Popover::new("next-word-settings")
            .anchor(Corner::TopRight)
            .open(self.word_settings_open)
            .track_focus(&self.word_settings_focus)
            .trigger(
                Button::new("next-word-gear")
                    .ghost()
                    .compact()
                    .small()
                    .icon(gpui_component::IconName::Settings)
                    .tooltip("Next word settings"),
            )
            .on_open_change(move |open, w, c| {
                _ = on_change.update(c, |t, c| {
                    t.word_settings_open = *open;
                    if *open {
                        t.pending_rhyme = None;
                        t.pending_chord = None;
                        t.pending_scratch = None;
                        t.export_open = false;
                    } else {
                        t.query.read(c).focus_handle(c).focus(w);
                    }
                    c.notify();
                });
            })
            .content(move |_, _, c| {
                let popup = c.entity();
                view.update(c, |t, c| t.word_settings_panel(popup, c))
                    .unwrap_or_else(|_| div())
            })
    }
    fn word_settings_panel(&self, popup: Entity<PopoverState>, cx: &mut Context<Self>) -> Div {
        let close = popup.clone();
        let cancel = popup.clone();
        div()
            .w(px(270.))
            .flex()
            .flex_col()
            .gap_3()
            .key_context("WordSettings")
            .track_focus(&self.word_settings_focus)
            .on_action(move |_: &CloseWordSettings, w, c| cancel.update(c, |s, c| s.dismiss(w, c)))
            .on_key_down(cx.listener(|t, e: &KeyDownEvent, w, c| {
                if let Ok(number) = e.keystroke.key.parse::<usize>() {
                    if (1..=RhymeMode::ALL.len()).contains(&number) {
                        t.set_word_filters(
                            RhymeMode::ALL[number - 1],
                            t.preferences.syllable_filter,
                            w,
                            c,
                        );
                        c.stop_propagation();
                        return;
                    }
                }
                let value = match e.keystroke.key.as_str() {
                    "left" | "down" => Some(t.preferences.syllable_filter.saturating_sub(1)),
                    "right" | "up" => Some((t.preferences.syllable_filter + 1).min(3)),
                    "home" => Some(0),
                    "end" => Some(3),
                    _ => None,
                };
                if let Some(value) = value {
                    t.set_word_syllables(value, w, c);
                    c.stop_propagation();
                }
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().text_sm().child("Next word settings"))
                    .child(
                        floating::chip("close-word-settings", "×")
                            .on_click(move |_, w, c| close.update(c, |s, c| s.dismiss(w, c))),
                    ),
            )
            .child(label("RHYME"))
            .child(
                div().flex().flex_col().gap_1().children(
                    RhymeMode::ALL
                        .into_iter()
                        .map(|mode| (mode, mode.label()))
                        .enumerate()
                        .map(|(i, (mode, name))| {
                            floating::chip(("word-rhyme-mode", i), format!("{} · {}", i + 1, name))
                                .bg(if self.preferences.rhyme_mode == mode {
                                    rgba(floating::selected())
                                } else {
                                    rgba(0x00000000)
                                })
                                .on_click(cx.listener(move |t, _, w, c| {
                                    t.set_word_filters(mode, t.preferences.syllable_filter, w, c);
                                }))
                        }),
                ),
            )
            .child(label(self.preferences.rhyme_mode.description()))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(label("SYLLABLES"))
                    .child(
                        div()
                            .text_sm()
                            .child(match self.preferences.syllable_filter {
                                0 => "Any",
                                1 => "1 syllable",
                                2 => "2 syllables",
                                _ => "3+ syllables",
                            }),
                    ),
            )
            .child(
                div().h(px(24.)).flex().items_center().px_2().child(
                    Slider::new(&self.syllable_slider)
                        .disabled(!self.store.can_write())
                        .bg(rgb(theme::palette().accent))
                        .text_color(rgb(theme::palette().focus)),
                ),
            )
            .child(
                div().flex().justify_between().px_1().children(
                    ["Any", "1", "2", "3+"]
                        .into_iter()
                        .enumerate()
                        .map(|(i, text)| {
                            div()
                                .w(px(24.))
                                .text_center()
                                .text_xs()
                                .text_color(rgb(
                                    if i == self.preferences.syllable_filter as usize {
                                        theme::palette().text
                                    } else {
                                        theme::palette().muted
                                    },
                                ))
                                .child(text)
                        }),
                ),
            )
            .child(label("1–6 rhyme type · ← → syllables · Esc closes"))
    }
}
