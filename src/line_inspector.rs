//! Writer-owned readings, optional pulse comparison, sound observations, and form guidance.
use super::*;
use poetics::{Form, Meter, Poetics, Reading, Token};
use std::ops::Range;
#[derive(Clone, Copy, PartialEq)]
pub(super) enum InspectorTab {
    Reading,
    Meter,
    Sound,
    Form,
}
impl InspectorTab {
    fn label(self) -> &'static str {
        match self {
            Self::Reading => "Reading",
            Self::Meter => "Meter",
            Self::Sound => "Sound",
            Self::Form => "Form",
        }
    }
}
pub(super) struct PendingInspector {
    draft_id: String,
    body: String,
    row: usize,
    scope: Range<usize>,
    word: usize,
    tab: InspectorTab,
    checkpointed: bool,
    error: Option<String>,
}
impl Verse {
    pub(super) fn begin_line_inspector(
        &mut self,
        row: Option<usize>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.welcome || self.scratch_view.is_some() {
            self.status = "Return to the manuscript to inspect a line".into();
            cx.notify();
            return;
        }
        let explicit = row.is_some();
        self.capture(cx);
        let body = self.drafts[self.active].body.clone();
        let lines = manuscript::lines(&body);
        let cursor = self.editor.read(cx).cursor();
        let row = row.or_else(|| {
            lines
                .iter()
                .find(|l| l.range.start <= cursor && cursor <= l.range.end)
                .map(|l| l.row)
        });
        let Some(line) = row
            .and_then(|r| lines.get(r))
            .filter(|l| l.kind == manuscript::LineType::Lyric)
        else {
            self.status = "Put the caret on a lyric or poetry line, then press ⌘⌥I".into();
            cx.notify();
            return;
        };
        let words = poetics::tokens(
            dictionary(),
            &body,
            line.range.clone(),
            &self.drafts[self.active].poetics.readings,
        );
        if words.is_empty() {
            self.status = "This line has no words to inspect yet".into();
            cx.notify();
            return;
        }
        let word = words
            .iter()
            .position(|t| t.range.start <= cursor && cursor <= t.range.end)
            .unwrap_or(0);
        let selection = self.editor.read(cx).selected_byte_range();
        let scope = if !explicit && selection.start < selection.end {
            selection
        } else {
            line.range.clone()
        };
        let row = line.row;
        self.tools_open = false;
        self.preferences_open = false;
        self.history_open = false;
        if explicit {
            let offset = lines[row].range.start;
            self.editor.update(cx, |s, c| {
                s.set_cursor_position(s.text().offset_to_position(offset), w, c)
            });
        }
        self.pending_chord = None;
        self.pending_rhyme = None;
        self.pending_scratch = None;
        self.export_open = false;
        self.word_settings_open = false;
        self.inspector = Some(PendingInspector {
            draft_id: self.drafts[self.active].id.clone(),
            body: body.clone(),
            row,
            scope,
            word,
            tab: InspectorTab::Reading,
            checkpointed: false,
            error: None,
        });
        self.load_custom_form(w, cx);
        self.inspector_focus.focus(w);
        cx.notify();
    }
    fn load_custom_form(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let p = &self.drafts[self.active].poetics;
        let counts = p.custom_counts.clone();
        let rhyme = p.custom_rhyme.clone();
        self.form_counts
            .update(cx, |s, c| s.set_value(counts, w, c));
        self.form_rhyme.update(cx, |s, c| s.set_value(rhyme, w, c));
    }
    pub(super) fn close_inspector(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.inspector = None;
        self.editor.read(cx).focus_handle(cx).focus(w);
        cx.notify();
    }
    pub(super) fn move_inspector_line(
        &mut self,
        delta: isize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(p) = &mut self.inspector else { return };
        let lines = manuscript::lines(&p.body);
        let rows: Vec<_> = lines
            .iter()
            .filter(|l| {
                l.kind == manuscript::LineType::Lyric && l.text.chars().any(char::is_alphabetic)
            })
            .map(|l| l.row)
            .collect();
        let at = rows
            .iter()
            .position(|r| *r == p.row)
            .unwrap_or(0)
            .saturating_add_signed(delta)
            .min(rows.len().saturating_sub(1));
        if let Some(&row) = rows.get(at) {
            p.row = row;
            p.word = 0;
            p.scope = lines[row].range.clone();
            let offset = lines[row].range.start;
            self.editor.update(cx, |s, c| {
                s.set_cursor_position(s.text().offset_to_position(offset), w, c)
            });
        }
        cx.notify();
    }
    fn change_poetics(
        &mut self,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Poetics),
    ) -> bool {
        if !self.can_edit_manuscript() {
            self.status = "This manuscript is viewing only".into();
            cx.notify();
            return false;
        }
        self.capture(cx);
        let d = &self.drafts[self.active];
        if self
            .inspector
            .as_ref()
            .is_some_and(|p| p.draft_id != d.id || p.body != d.body)
        {
            self.status = "The manuscript changed; reopen the line inspector".into();
            cx.notify();
            return false;
        }
        let mut next = d.poetics.clone();
        change(&mut next);
        if next == d.poetics {
            return true;
        }
        if !next.valid(&d.body) {
            self.status = "That reading needs a valid word and at least one syllable".into();
            cx.notify();
            return false;
        }
        if self.inspector.as_ref().is_none_or(|p| !p.checkpointed) {
            self.drafts[self.active].checkpoint("Before changing poetry readings");
        }
        if let Some(p) = &mut self.inspector {
            p.checkpointed = true;
            p.error = None;
        }
        self.drafts[self.active].poetics = next;
        self.drafts[self.active].updated_at = library::now();
        self.dirty = true;
        self.remember_chord_state();
        self.save();
        cx.notify();
        true
    }
    fn set_personal_reading(
        &mut self,
        token: Token,
        pattern: String,
        phonemes: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let phonemes =
            phonemes.filter(|p| p.bytes().filter(u8::is_ascii_digit).count() == pattern.len());
        self.change_poetics(cx, move |p| {
            p.readings.retain(|r| r.offset != token.range.start);
            p.readings.push(Reading {
                offset: token.range.start,
                word: token.word,
                pattern,
                phonemes,
            });
            p.readings.sort_by_key(|r| r.offset);
        });
    }
    pub(super) fn save_custom_form(&mut self, cx: &mut Context<Self>) {
        let counts = self.form_counts.read(cx).value().to_string();
        let rhyme = self.form_rhyme.read(cx).value().to_string();
        if let Err(error) = poetry_forms::custom(&counts, &rhyme) {
            if let Some(p) = &mut self.inspector {
                p.error = Some(error);
            } else {
                self.notice = Some(error);
            }
            cx.notify();
            return;
        }
        self.change_poetics(cx, move |p| {
            p.custom_counts = counts;
            p.custom_rhyme = rhyme;
            p.form = Form::Custom;
        });
    }
    fn jump_form_line(&mut self, row: Option<usize>, w: &mut Window, cx: &mut Context<Self>) {
        let body = self.editor.read(cx).value();
        let offset = row
            .and_then(|r| manuscript::lines(&body).get(r).map(|l| l.range.start))
            .unwrap_or(body.len());
        self.inspector = None;
        self.editor.update(cx, |s, c| {
            s.set_cursor_position(s.text().offset_to_position(offset), w, c)
        });
        self.editor.read(cx).focus_handle(cx).focus(w);
        cx.notify();
    }
    pub(super) fn inspector_popup(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let p = self.inspector.as_ref().unwrap();
        let d = &self.drafts[self.active];
        let lines = manuscript::lines(&p.body);
        let line = &lines[p.row];
        let tokens = poetics::tokens(
            dictionary(),
            &p.body,
            line.range.clone(),
            &d.poetics.readings,
        );
        div()
            .id("line-inspector-outside")
            .absolute()
            .inset_0()
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|t, _, w, c| t.close_inspector(w, c)),
            )
            .child(floating::at(
                self.popup_anchor(line.range.start, cx),
                floating::surface()
                    .id("line-inspector")
                    .key_context("LineInspector")
                    .track_focus(&self.inspector_focus)
                    .w(px(516.))
                    .max_h(px(580.))
                    .p_3()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .on_mouse_down(MouseButton::Left, |_, _, c| c.stop_propagation())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .text_sm()
                                    .child(format!("Line {} · your reading", p.row + 1)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap_1()
                                    .child(floating::chip("inspect-previous-line", "↑").on_click(
                                        cx.listener(|t, _, w, c| t.move_inspector_line(-1, w, c)),
                                    ))
                                    .child(floating::chip("inspect-next-line", "↓").on_click(
                                        cx.listener(|t, _, w, c| t.move_inspector_line(1, w, c)),
                                    ))
                                    .child(floating::chip("close-line-inspector", "×").on_click(
                                        cx.listener(|t, _, w, c| t.close_inspector(w, c)),
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .font_family(
                                self.preferences
                                    .resolved_family(&self.manuscript_fonts)
                                    .to_owned(),
                            )
                            .text_size(px(17.))
                            .child(line.text.to_owned()),
                    )
                    .child(
                        div().flex().gap_1().children(
                            [
                                InspectorTab::Reading,
                                InspectorTab::Meter,
                                InspectorTab::Sound,
                                InspectorTab::Form,
                            ]
                            .into_iter()
                            .enumerate()
                            .map(|(i, tab)| {
                                floating::chip(("inspect-tab", i), tab.label())
                                    .bg(if p.tab == tab {
                                        rgba(floating::selected())
                                    } else {
                                        rgba(0x00000000)
                                    })
                                    .on_click(cx.listener(move |t, _, _, c| {
                                        if let Some(p) = &mut t.inspector {
                                            p.tab = tab;
                                        }
                                        c.notify();
                                    }))
                            }),
                        ),
                    )
                    .child(
                        div()
                            .id("inspector-content")
                            .overflow_y_scroll()
                            .min_h_0()
                            .max_h(px(430.))
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(match p.tab {
                                InspectorTab::Reading => self.reading_panel(&tokens, cx),
                                InspectorTab::Meter => self.meter_panel(&tokens, cx),
                                InspectorTab::Sound => self.sound_panel(cx),
                                InspectorTab::Form => self.poetry_form_tools(
                                    &dictionary()
                                        .analyze_with_readings(&p.body, &d.poetics.readings),
                                    cx,
                                ),
                            }),
                    )
                    .when_some(p.error.as_ref(), |d, e| d.child(label(e.clone())))
                    .child(label(
                        "● stressed · · unstressed · ◐ secondary · ? undecided · Esc / C-g closes",
                    )),
            ))
    }
    fn reading_panel(&self, tokens: &[Token], cx: &mut Context<Self>) -> Div {
        let p = self.inspector.as_ref().unwrap();
        let selected = p.word.min(tokens.len().saturating_sub(1));
        let editable = self.can_edit_manuscript();
        let min: usize = tokens.iter().map(|t| t.min).sum();
        let max: usize = tokens.iter().map(|t| t.max).sum();
        let count = if min == max {
            min.to_string()
        } else {
            format!("{min}–{max}")
        };
        let count = format!(
            "{}{count}",
            if tokens.iter().any(|t| t.estimated) {
                "~"
            } else {
                ""
            }
        );
        div().flex().flex_col().gap_3()
            .child(label(format!("{count} syllables · click a word to explore its reading")))
            .child(div().flex().flex_wrap().gap_1().children(tokens.iter().enumerate().map(|(i,t)|
                floating::chip(("inspect-word",i),format!("{}  {}{}",t.word,poetics::symbols(&t.pattern),if t.personal{" ✧"}else{""}))
                    .bg(if i==selected{rgba(floating::selected())}else{rgba(0x00000000)})
                    .on_click(cx.listener(move|t,_,_,c|{if let Some(p)=&mut t.inspector{p.word=i;}c.notify();})))))
            .when_some(tokens.get(selected),|d,t| {
                let token=t.clone();let down=token.clone();let up=token.clone();let reset=token.clone();
                d.child(label(format!("“{}” · {}{}",t.word,if t.personal{"Personal reading"}else if t.estimated{"Estimated · dictionary has no entry"}else{"Dictionary suggestion"},if t.personal{" · saved only for this occurrence"}else{""})))
                    .child(div().flex().gap_1().items_center()
                        .child(floating::chip("reading-less","− syllable").when(editable&&t.pattern.len()>1,|d|d.on_click(cx.listener(move|v,_,_,c|{let mut pattern=down.pattern.clone();pattern.pop();v.set_personal_reading(down.clone(),pattern,None,c);}))))
                        .child(div().text_sm().child(format!("{}",t.pattern.len())))
                        .child(floating::chip("reading-more","+ syllable").when(editable&&t.pattern.len()<24,|d|d.on_click(cx.listener(move|v,_,_,c|{v.set_personal_reading(up.clone(),format!("{}?",up.pattern),None,c);}))))
                        .child(floating::chip("reading-dictionary","Use dictionary").when(editable&&t.personal,|d|d.on_click(cx.listener(move|v,_,_,c|{v.change_poetics(c,|p|p.readings.retain(|r|r.offset!=reset.range.start));})))))
                    .child(label("Tap each syllable to cycle its stress. Your voice decides."))
                    .child(div().flex().flex_wrap().gap_1().children(t.pattern.chars().enumerate().map(|(i,beat)| {
                        let token=token.clone();
                        floating::chip(("reading-stress",i),format!("{} {}",i+1,poetics::symbols(&beat.to_string())))
                            .bg(rgba(floating::hover())).when(editable,|d|d.on_click(cx.listener(move|v,_,_,c|{
                                let mut bytes=token.pattern.as_bytes().to_vec();bytes[i]=match beat{'?'=>b'0','0'=>b'1','1'=>b'2',_=>b'?'};
                                v.set_personal_reading(token.clone(),String::from_utf8(bytes).unwrap(),token.phonemes.clone(),c);
                            })))
                    })))
                    .when(!t.options.is_empty(),|d|d.child(label("DICTIONARY VARIANTS · US ENGLISH"))
                        .children(t.options.iter().enumerate().map(|(i,option)| {
                            let token=t.clone();let option=option.clone();
                            floating::chip(("reading-option",i),format!("{} · {} syllable{} · {}",poetics::symbols(&option.pattern),option.pattern.len(),if option.pattern.len()==1{""}else{"s"},option.phonemes))
                                .bg(if t.pattern==option.pattern&&t.phonemes.as_ref()==Some(&option.phonemes){rgba(floating::selected())}else{rgba(0x00000000)})
                                .when(editable,|d|d.on_click(cx.listener(move|v,_,_,c|v.set_personal_reading(token.clone(),option.pattern.clone(),Some(option.phonemes.clone()),c))))
                        })))
            })
            .when(!editable,|d|d.child(label("Viewing only · readings cannot be changed here.")))
            .child(label("Alternate pronunciations and sentence stress can change a line. Corrections follow unchanged words; editing a word resets its reading."))
    }
    fn meter_panel(&self, tokens: &[Token], cx: &mut Context<Self>) -> Div {
        let p = &self.drafts[self.active].poetics;
        let view = poetics::meter_view(tokens, p.meter, p.feet);
        let editable = self.can_edit_manuscript();
        let less = p.feet.saturating_sub(1).max(1);
        let more = (p.feet + 1).min(8);
        div().flex().flex_col().gap_3()
            .child(label("A PULSE TO EXPLORE · OPTIONAL"))
            .child(div().flex().flex_wrap().gap_1().children(Meter::ALL.into_iter().enumerate().map(|(i,meter)|
                floating::chip(("meter-choice",i),meter.label()).bg(if p.meter==meter{rgba(floating::selected())}else{rgba(0x00000000)})
                    .when(editable,|d|d.on_click(cx.listener(move|v,_,_,c|{v.change_poetics(c,|p|p.meter=meter);}))))))
            .when(p.meter!=Meter::Open,|d|d.child(div().flex().items_center().gap_2()
                .child(floating::chip("meter-less","−").when(editable,|d|d.on_click(cx.listener(move|v,_,_,c|{v.change_poetics(c,|p|p.feet=less);}))))
                .child(format!("{} feet",p.feet))
                .child(floating::chip("meter-more","+").when(editable,|d|d.on_click(cx.listener(move|v,_,_,c|{v.change_poetics(c,|p|p.feet=more);}))))))
            .child(label("CURRENT READING"))
            .child(div().flex().flex_wrap().gap_1().children(view.actual.chars().enumerate().map(|(i,c)|
                div().px_2().py_1().rounded_md().bg(if view.uncertain.contains(&i){rgba(theme::tint(theme::palette().warning,0x22))}else if view.departures.contains(&i){rgba(theme::tint(theme::palette().accent,0x33))}else{rgba(floating::hover())})
                    .child(format!("{} {}",i+1,poetics::symbols(&c.to_string()))))))
            .when(p.meter!=Meter::Open,|d|d.child(label(format!("Chosen pulse: {}",poetics::symbols(&view.expected))))
                .child(label(format!("{} syllables in this reading · {} in the chosen pulse",view.actual.len(),view.expected.len())))
                .child(label(if view.departures.is_empty(){"No definite stress departures in the compared positions.".into()}else{format!("Explore syllable{} {} against the pulse.",if view.departures.len()==1{""}else{"s"},view.departures.iter().map(|i|(i+1).to_string()).collect::<Vec<_>>().join(", "))})))
            .when(p.meter==Meter::Open,|d|d.child(label("No prescribed meter. Choose a pulse above if you want a comparison.")))
            .child(label("Amber marks undecided stress, dictionary alternatives and automatic single-syllable words. Lavender marks a definite difference from your chosen pulse. Neither is a mistake; read the line aloud."))
    }
    fn sound_panel(&self, _cx: &mut Context<Self>) -> Div {
        let p = self.inspector.as_ref().unwrap();
        let tokens = poetics::tokens(
            dictionary(),
            &p.body,
            p.scope.clone(),
            &self.drafts[self.active].poetics.readings,
        );
        let groups = poetics::sounds(&tokens);
        div().flex().flex_col().gap_3().child(label("SOUND IN THE SELECTED PASSAGE · OR CURRENT LINE"))
            .child(div().flex().flex_wrap().gap_1().children(tokens.iter().enumerate().map(|(i,t)| {
                let marked=groups.iter().any(|g|g.indices.contains(&i));
                div().px_2().py_1().rounded_md().bg(if marked{rgba(floating::selected())}else{rgba(0x00000000)}).child(t.word.clone())
            })))
            .when(groups.is_empty(),|d|d.child(label("No repeated sound groups found in this reading.")))
            .children(groups.iter().take(48).map(|g|div().flex().flex_col().gap_1().child(label(g.kind.label()))
                .child(g.indices.iter().map(|i|tokens[*i].word.as_str()).collect::<Vec<_>>().join(" · "))))
            .child(label("Highlighted words share a sound or repeat. Sound groups use the selected pronunciation (otherwise the first dictionary variant); unknown pronunciations are left open. Select several lines before opening to explore across a passage."))
    }
    pub(super) fn poetry_form_tools(
        &self,
        analysis: &words::Document,
        cx: &mut Context<Self>,
    ) -> Div {
        let d = &self.drafts[self.active];
        let editable = self.can_edit_manuscript();
        let report = poetry_forms::report(dictionary(), &d.body, analysis, &d.poetics);
        div().flex().flex_col().gap_3()
            .child(label("A FORM TO EXPLORE"))
            .child(div().flex().flex_wrap().gap_1().children(Form::ALL.into_iter().enumerate().map(|(i,form)|
                floating::chip(("poetry-form",i),form.label()).bg(if d.poetics.form==form{rgba(floating::selected())}else{rgba(0x00000000)})
                    .when(editable,|d|d.on_click(cx.listener(move|v,_,_,c|{v.change_poetics(c,|p|p.form=form);}))))))
            .child(label(report.summary))
            .when(d.poetics.form==Form::Custom,|d|d.child(div().key_context("CustomForm").flex().flex_col().gap_2()
                .child(label("Syllables per line · / separates stanzas (e.g. 8 6 / 8 6)"))
                .child(Input::new(&self.form_counts).appearance(false).focus_bordered(false).disabled(!editable))
                .child(label("Rhyme letters · one per line, or leave blank (e.g. ABAB)"))
                .child(Input::new(&self.form_rhyme).appearance(false).focus_bordered(false).disabled(!editable))
                .child(floating::chip("save-custom-form","Apply custom form").when(editable,|d|d.on_click(cx.listener(|v,_,_,c|v.save_custom_form(c)))))))
            .child(div().id("poetry-form-checks").max_h(px(260.)).overflow_y_scroll().flex().flex_col().gap_1()
                .children(report.checks.into_iter().enumerate().map(|(i,check)| {
                    let row=check.row;
                    div().id(("poetry-form-check",i)).p_2().rounded_md().cursor_pointer().hover(|d|d.bg(rgba(floating::hover())))
                        .child(div().text_sm().child(format!("{}{}",match check.aligned{Some(true)=>"· ",Some(false)=>"↗ ",None=>"… "},check.label)))
                        .child(label(check.detail)).on_click(cx.listener(move|v,_,w,c|v.jump_form_line(row,w,c)))
                })))
            .child(label("Templates are invitations. ↗ marks something to explore, not an error. Click a row to visit its line; unwritten lines take you to the end."))
    }
}
