//! Emacs editing over gpui-component's native text input and undo history.
use gpui::{Action, App, Entity, EntityId, EntityInputHandler, KeyBinding, Window};
use gpui_component::input::{InputEvent, InputState};
use serde::Deserialize;
use std::{collections::VecDeque, ops::Range};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub enum Command {
    PageForward,
    PageBackward,
    Recenter,
    ExchangeMark,
    MarkAll,
    MarkWord,
    MarkLine,
    MarkStanza,
    TransposeChars,
    TransposeWords,
    UpperWord,
    LowerWord,
    CapitalizeWord,
    UpperRegion,
    LowerRegion,
    MoveLinesUp,
    MoveLinesDown,
    MoveStanzaUp,
    MoveStanzaDown,
    OpenLine,
    OneSpace,
    DeleteSpace,
    JoinLine,
    SentenceForward,
    SentenceBackward,
    IndentationStart,
    UniversalArgument,
    DeleteForward,
    DeleteBackward,
    Undo,
    Redo,
    StanzaForward,
    StanzaBackward,
    SectionForward,
    SectionBackward,
    Forward,
    Backward,
    NextLine,
    PreviousLine,
    LineStart,
    LineEnd,
    WordForward,
    WordBackward,
    BufferStart,
    BufferEnd,
    SetMark,
    Quit,
    KillLine,
    KillWord,
    BackwardKillWord,
    KillRegion,
    CopyRegion,
    Yank,
    YankPop,
}
#[derive(Action, Clone, PartialEq, Deserialize)]
#[action(namespace = verse, no_json)]
pub struct EmacsCommand {
    pub command: Command,
}

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new(
        "ctrl-i",
        gpui_component::input::IndentInline,
        Some("Input"),
    )]);
    use Command::*;
    let bindings = [
        ("ctrl-v", PageForward),
        ("alt-v", PageBackward),
        ("ctrl-l", Recenter),
        ("ctrl-x ctrl-x", ExchangeMark),
        ("ctrl-x h", MarkAll),
        ("alt-@", MarkWord),
        ("ctrl-x l", MarkLine),
        ("alt-h", MarkStanza),
        ("ctrl-t", TransposeChars),
        ("alt-t", TransposeWords),
        ("alt-u", UpperWord),
        ("alt-l", LowerWord),
        ("alt-c", CapitalizeWord),
        ("ctrl-x ctrl-u", UpperRegion),
        ("ctrl-x ctrl-l", LowerRegion),
        ("alt-shift-up", MoveLinesUp),
        ("alt-shift-down", MoveLinesDown),
        ("ctrl-alt-shift-up", MoveStanzaUp),
        ("ctrl-alt-shift-down", MoveStanzaDown),
        ("ctrl-o", OpenLine),
        ("alt-space", OneSpace),
        ("alt-\\", DeleteSpace),
        ("alt-^", JoinLine),
        ("alt-a", SentenceBackward),
        ("alt-e", SentenceForward),
        ("alt-m", IndentationStart),
        ("ctrl-u", UniversalArgument),
        ("ctrl-d", DeleteForward),
        ("ctrl-h", DeleteBackward),
        ("ctrl-shift-h", BackwardKillWord),
        ("ctrl-shift-i", BackwardKillWord),
        ("shift-tab", BackwardKillWord),
        ("delete", DeleteForward),
        ("backspace", DeleteBackward),
        ("ctrl-/", Undo),
        ("ctrl-_", Undo),
        ("ctrl-shift--", Undo),
        ("ctrl-x u", Undo),
        ("ctrl-?", Redo),
        ("ctrl-shift-/", Redo),
        ("ctrl-alt-_", Redo),
        ("ctrl-alt-shift--", Redo),
        ("alt-{", StanzaBackward),
        ("alt-}", StanzaForward),
        ("ctrl-alt-p", SectionBackward),
        ("ctrl-alt-n", SectionForward),
        ("ctrl-f", Forward),
        ("ctrl-b", Backward),
        ("ctrl-n", NextLine),
        ("ctrl-p", PreviousLine),
        ("ctrl-a", LineStart),
        ("ctrl-e", LineEnd),
        ("alt-f", WordForward),
        ("alt-b", WordBackward),
        ("right", Forward),
        ("left", Backward),
        ("down", NextLine),
        ("up", PreviousLine),
        ("home", LineStart),
        ("end", LineEnd),
        ("alt-<", BufferStart),
        ("alt->", BufferEnd),
        ("ctrl-space", SetMark),
        ("ctrl-g", Quit),
        ("ctrl-k", KillLine),
        ("alt-d", KillWord),
        ("alt-backspace", BackwardKillWord),
        ("ctrl-w", KillRegion),
        ("alt-w", CopyRegion),
        ("ctrl-y", Yank),
        ("alt-y", YankPop),
    ];
    cx.bind_keys(
        bindings
            .into_iter()
            .map(|(key, command)| KeyBinding::new(key, EmacsCommand { command }, Some("Input"))),
    );
}

#[derive(Default)]
struct KillRing {
    entries: VecDeque<String>,
    consecutive: bool,
}
impl KillRing {
    fn push(&mut self, text: String, backward: bool) {
        if text.is_empty() {
            return;
        }
        if self.consecutive && !self.entries.is_empty() {
            if backward {
                self.entries.front_mut().unwrap().insert_str(0, &text);
            } else {
                self.entries.front_mut().unwrap().push_str(&text);
            }
        } else {
            self.entries.push_front(text);
            self.entries.truncate(60);
        }
        self.consecutive = true;
    }
    fn collect(&mut self, text: String) {
        self.consecutive = false;
        self.push(text, false);
        self.consecutive = false;
    }
    fn get(&self, index: usize) -> Option<&str> {
        self.entries.get(index).map(String::as_str)
    }
}
struct YankState {
    range: Range<usize>,
    text: String,
    cursor: usize,
    index: usize,
}
#[derive(Clone, Copy, Debug, Default)]
struct Argument {
    value: i32,
    digits: bool,
    negative: bool,
}
impl Argument {
    fn universal(&mut self) {
        self.value = if self.value == 0 && !self.digits {
            4
        } else {
            self.value.saturating_mul(4).min(10_000)
        };
    }
    fn digit(&mut self, n: u32) {
        self.value = if self.digits {
            self.value
                .saturating_mul(10)
                .saturating_add(n as i32)
                .min(10_000)
        } else {
            n as i32
        };
        self.digits = true;
    }
    fn count(self) -> i32 {
        if self.negative {
            -self.value
        } else {
            self.value
        }
    }
}
#[derive(Default)]
pub struct Emacs {
    field: Option<EntityId>,
    marked: bool,
    ring: KillRing,
    yank: Option<YankState>,
    expected_change: Option<String>,
    kill_context: Option<(String, usize)>,
    argument: Option<Argument>,
    mark_context: Option<(String, usize, Range<usize>)>,
    saved_mark: Option<(EntityId, String, usize)>,
    recenter_cycle: usize,
}
impl Emacs {
    pub fn effective_count(&self) -> i32 {
        self.argument.map(|a| a.count()).unwrap_or(1)
    }
    pub fn marked(&self) -> bool {
        self.marked
    }
    pub fn collect(&mut self, text: String) {
        self.ring.collect(text);
        self.yank = None;
    }
    pub fn reset(&mut self) {
        self.marked = false;
        self.ring.consecutive = false;
        self.yank = None;
        self.expected_change = None;
        self.kill_context = None;
        self.argument = None;
        self.mark_context = None;
    }
    pub fn external_command(&mut self) -> bool {
        self.ring.consecutive = false;
        self.yank = None;
        self.cancel_argument()
    }
    pub fn cancel_argument(&mut self) -> bool {
        self.argument.take().is_some()
    }
    pub fn observe(&mut self, field: EntityId, value: &str, event: &InputEvent) {
        if matches!(event, InputEvent::Focus) && self.field != Some(field) {
            self.reset();
            self.field = Some(field);
        }
        if matches!(event, InputEvent::Blur) && self.field == Some(field) {
            self.reset();
        }
        if matches!(event, InputEvent::Change) && self.field == Some(field) {
            if self.expected_change.as_deref() == Some(value) {
                self.expected_change = None;
            } else {
                self.reset();
            }
        }
    }
    fn remember_mark(&mut self, input: &Entity<InputState>, cx: &App) {
        self.mark_context = self.marked.then(|| {
            (
                input.read(cx).value().to_string(),
                input.read(cx).cursor(),
                input.read(cx).selected_byte_range(),
            )
        });
    }
    /// Only unbound printable keys reach this handler. Commands consume counts in execute.
    pub fn prefix_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        input: &Entity<InputState>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<String> {
        if self.field != Some(input.entity_id()) || self.argument.is_none() {
            return None;
        }
        let key = &event.keystroke;
        if key.modifiers.control || key.modifiers.platform || key.modifiers.alt {
            return None;
        }
        let typed = key.key_char.as_deref().unwrap_or(&key.key);
        if typed.len() == 1 && typed.as_bytes()[0].is_ascii_digit() {
            self.argument
                .as_mut()
                .unwrap()
                .digit((typed.as_bytes()[0] - b'0') as u32);
            return Some(format!("Argument {}", self.argument.unwrap().count()));
        }
        if typed == "-" && !self.argument.unwrap().digits {
            let a = self.argument.as_mut().unwrap();
            a.value = 1;
            a.negative = !a.negative;
            return Some(format!("Argument {}", a.count()));
        }
        if typed.chars().any(char::is_control) || typed.chars().count() != 1 {
            self.cancel_argument();
            return None;
        }
        let count = self.argument.take().unwrap().count();
        self.marked = false;
        self.mark_context = None;
        self.ring.consecutive = false;
        self.yank = None;
        if count > 0 {
            let text = input.read(cx).value().to_string();
            let range = input.read(cx).selected_byte_range();
            self.replace(
                input,
                &text,
                range,
                &typed.repeat(count as usize),
                window,
                cx,
            );
        }
        Some(format!("Inserted {} times", count.max(0)))
    }
    pub fn execute(
        &mut self,
        command: Command,
        input: &Entity<InputState>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<String> {
        use Command::*;
        if self.field != Some(input.entity_id()) {
            self.reset();
            self.field = Some(input.entity_id());
        }
        let text = input.read(cx).value().to_string();
        let cursor = input.read(cx).cursor();
        let selected = input.read(cx).selected_byte_range();
        if self.marked
            && self
                .mark_context
                .as_ref()
                .is_some_and(|v| v != &(text.clone(), cursor, selected.clone()))
        {
            self.marked = false;
            self.mark_context = None;
        }
        if command == UniversalArgument {
            self.argument
                .get_or_insert_with(Argument::default)
                .universal();
            return Some(format!(
                "Argument {} · digits choose a count · C-g cancels",
                self.argument.unwrap().count()
            ));
        }
        let argument = self.argument.take();
        let count = argument.map(|a| a.count()).unwrap_or(1);
        let explicit = argument.is_some();
        if self.ring.consecutive
            && (self
                .kill_context
                .as_ref()
                .is_none_or(|(s, p)| s != &text || *p != cursor)
                || !selected.is_empty())
        {
            self.ring.consecutive = false;
        }
        if command != Recenter {
            self.recenter_cycle = 0;
        }
        match command {
            Recenter => {
                let position = self.recenter_cycle % 3;
                self.recenter_cycle += 1;
                input.update(cx, |s, c| s.recenter_editing_line(position, c));
                return None;
            }
            ExchangeMark => {
                let anchor = if !selected.is_empty() {
                    if cursor == selected.start {
                        selected.end
                    } else {
                        selected.start
                    }
                } else if let Some((field, body, mark)) = &self.saved_mark {
                    if *field == input.entity_id() && *body == text {
                        *mark
                    } else {
                        return Some("Set a mark first".into());
                    }
                } else {
                    return Some("Set a mark first".into());
                };
                self.saved_mark = Some((input.entity_id(), text.clone(), cursor));
                input.update(cx, |s, c| s.set_editing_selection(cursor, anchor, c));
                self.marked = true;
                self.remember_mark(input, cx);
                return None;
            }
            MarkAll | MarkWord | MarkLine | MarkStanza => {
                let r = crate::prose::selection(&text, cursor, command);
                self.saved_mark = Some((input.entity_id(), text.clone(), r.start));
                input.update(cx, |s, c| s.set_editing_selection(r.start, r.end, c));
                self.marked = true;
                self.remember_mark(input, cx);
                return None;
            }
            SetMark => {
                self.ring.consecutive = false;
                self.yank = None;
                self.saved_mark = Some((input.entity_id(), text.clone(), cursor));
                self.marked = !self.marked;
                input.update(cx, |s, c| s.unselect(window, c));
                self.remember_mark(input, cx);
                return Some(
                    if self.marked {
                        "Mark set — move to select a region"
                    } else {
                        "Mark deactivated"
                    }
                    .into(),
                );
            }
            Quit => {
                self.reset();
                input.update(cx, |s, c| s.unselect(window, c));
                return Some("Quit — region and argument cleared".into());
            }
            Undo | Redo => {
                self.reset();
                let redo = (command == Redo) ^ (count < 0);
                input.update(cx, |s, c| {
                    s.editing_undo(count.unsigned_abs() as usize, redo, window, c)
                });
                return explicit.then(|| "Argument applied".into());
            }
            KillLine | KillWord | BackwardKillWord | KillRegion | CopyRegion | DeleteForward
            | DeleteBackward => {
                if count == 0
                    && matches!(
                        command,
                        DeleteForward | DeleteBackward | KillWord | BackwardKillWord
                    )
                {
                    return Some("Argument applied".into());
                }
                let range = match command {
                    KillLine => kill_lines(&text, cursor, count, explicit),
                    KillWord | BackwardKillWord => {
                        let steps = if command == BackwardKillWord {
                            -count
                        } else {
                            count
                        };
                        let end = repeat_word(&text, cursor, steps);
                        cursor.min(end)..cursor.max(end)
                    }
                    DeleteForward | DeleteBackward => {
                        if !selected.is_empty() {
                            selected.clone()
                        } else {
                            let steps = if command == DeleteBackward {
                                -count
                            } else {
                                count
                            };
                            let end = repeat_grapheme(&text, cursor, steps);
                            cursor.min(end)..cursor.max(end)
                        }
                    }
                    _ => selected.clone(),
                };
                if range.is_empty() {
                    self.ring.consecutive = false;
                    self.yank = None;
                    return None;
                }
                let killed = text[range.clone()].to_owned();
                if command == CopyRegion {
                    self.ring.collect(killed.clone());
                    self.marked = false;
                    self.mark_context = None;
                    self.yank = None;
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(killed));
                    input.update(cx, |s, c| s.unselect(window, c));
                    return Some("Region copied to kill ring".into());
                }
                let kill = explicit || !matches!(command, DeleteForward | DeleteBackward);
                if kill {
                    self.ring
                        .push(killed, range.end == cursor && range.start < cursor);
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                        self.ring.get(0).unwrap().to_owned(),
                    ));
                } else {
                    self.ring.consecutive = false;
                }
                self.replace(input, &text, range, "", window, cx);
                self.kill_context =
                    Some((input.read(cx).value().to_string(), input.read(cx).cursor()));
                self.marked = false;
                self.mark_context = None;
                self.yank = None;
                return kill.then(|| "Killed to ring — C-y to yank".into());
            }
            Yank => {
                self.ring.consecutive = false;
                self.marked = false;
                self.mark_context = None;
                let index = if self.ring.entries.is_empty() {
                    0
                } else {
                    (count as isize - 1).rem_euclid(self.ring.entries.len() as isize) as usize
                };
                let insertion = self
                    .ring
                    .get(index)
                    .map(str::to_owned)
                    .or_else(|| cx.read_from_clipboard().and_then(|c| c.text()));
                if let Some(insertion) = insertion {
                    // A clipboard fallback becomes a real ring entry, so M-y stays coherent.
                    if self.ring.entries.is_empty() {
                        self.ring.collect(insertion.clone());
                    }
                    let start = selected.start;
                    self.replace(input, &text, selected, &insertion, window, cx);
                    self.yank = Some(YankState {
                        range: start..start + insertion.len(),
                        text: input.read(cx).value().to_string(),
                        cursor: input.read(cx).cursor(),
                        index,
                    });
                    return Some("Yanked — M-y cycles the kill ring".into());
                }
                return Some("The kill ring is empty".into());
            }
            YankPop => {
                self.ring.consecutive = false;
                let Some(yank) = self
                    .yank
                    .take()
                    .filter(|y| y.text == text && y.cursor == cursor && selected.is_empty())
                else {
                    return Some("M-y follows C-y or another M-y".into());
                };
                if self.ring.entries.is_empty() {
                    return Some("The kill ring is empty".into());
                }
                let index = (yank.index as isize + count as isize)
                    .rem_euclid(self.ring.entries.len() as isize)
                    as usize;
                let insertion = self.ring.get(index).unwrap().to_owned();
                let start = yank.range.start;
                self.replace(input, &text, yank.range, &insertion, window, cx);
                self.yank = Some(YankState {
                    range: start..start + insertion.len(),
                    text: input.read(cx).value().to_string(),
                    cursor: input.read(cx).cursor(),
                    index,
                });
                return Some(format!(
                    "Kill ring {} of {}",
                    index + 1,
                    self.ring.entries.len()
                ));
            }
            _ => {}
        }
        self.ring.consecutive = false;
        self.yank = None;
        if count != 0 {
            if let Some(edit) =
                crate::prose::plan_count(&text, cursor, selected.clone(), command, count)
            {
                self.replace(input, &text, edit.range, &edit.text, window, cx);
                input.update(cx, |s, c| {
                    s.set_editing_selection(edit.anchor, edit.point, c)
                });
                self.marked = edit.anchor != edit.point;
                self.remember_mark(input, cx);
                return None;
            }
        }
        if matches!(
            command,
            MoveLinesUp
                | MoveLinesDown
                | MoveStanzaUp
                | MoveStanzaDown
                | TransposeChars
                | TransposeWords
                | UpperWord
                | LowerWord
                | CapitalizeWord
                | UpperRegion
                | LowerRegion
                | JoinLine
        ) {
            return Some("At the editing boundary".into());
        }
        if count == 0 {
            return Some("Argument applied".into());
        }
        if matches!(command, PageForward | PageBackward) {
            let delta = if command == PageBackward {
                -count
            } else {
                count
            };
            input.update(cx, |s, c| {
                s.move_editing_page(delta as isize, self.marked, window, c)
            });
        } else if matches!(command, NextLine | PreviousLine) {
            let delta = if command == PreviousLine {
                -count
            } else {
                count
            };
            input.update(cx, |s, c| {
                s.move_editing_lines(delta as isize, self.marked, window, c)
            });
        } else {
            let target = motion(&text, cursor, &selected, command, count, self.marked);
            let anchor = if self.marked {
                if cursor == selected.start {
                    selected.end
                } else {
                    selected.start
                }
            } else {
                target
            };
            input.update(cx, |s, c| s.set_editing_selection(anchor, target, c));
        }
        self.remember_mark(input, cx);
        explicit.then(|| "Argument applied".into())
    }
    fn replace(
        &mut self,
        input: &Entity<InputState>,
        text: &str,
        range: Range<usize>,
        replacement: &str,
        window: &mut Window,
        cx: &mut App,
    ) {
        let utf16 = to_utf16(text, range.start)..to_utf16(text, range.end);
        let mut expected = text.to_owned();
        expected.replace_range(range, replacement);
        self.expected_change = Some(expected);
        input.update(cx, |s, c| {
            s.replace_text_in_range(Some(utf16), replacement, window, c)
        });
    }
}
fn to_utf16(text: &str, offset: usize) -> usize {
    text[..offset].encode_utf16().count()
}
#[cfg(test)]
fn from_utf16(text: &str, offset: usize) -> usize {
    let mut units = 0;
    for (byte, c) in text.char_indices() {
        if units >= offset {
            return byte;
        }
        units += c.len_utf16();
    }
    text.len()
}
fn kill_line(text: &str, cursor: usize) -> Range<usize> {
    let end = text[cursor..]
        .find('\n')
        .map(|n| cursor + n)
        .unwrap_or(text.len());
    cursor..if end == cursor && end < text.len() {
        end + 1
    } else {
        end
    }
}
#[cfg(test)]
fn word_forward(text: &str, cursor: usize) -> usize {
    text[cursor..]
        .unicode_word_indices()
        .next()
        .map(|(i, w)| cursor + i + w.len())
        .unwrap_or(text.len())
}
#[cfg(test)]
fn word_backward(text: &str, cursor: usize) -> usize {
    text[..cursor]
        .unicode_word_indices()
        .next_back()
        .map(|(i, _)| i)
        .unwrap_or(0)
}
fn repeat_word(text: &str, point: usize, count: i32) -> usize {
    if count == 0 {
        return point;
    }
    if count < 0 {
        text[..point]
            .unicode_word_indices()
            .rev()
            .nth(count.unsigned_abs() as usize - 1)
            .map(|(i, _)| i)
            .unwrap_or(0)
    } else {
        text[point..]
            .unicode_word_indices()
            .nth(count as usize - 1)
            .map(|(i, w)| point + i + w.len())
            .unwrap_or(text.len())
    }
}
fn repeat_grapheme(text: &str, point: usize, count: i32) -> usize {
    if count == 0 {
        return point;
    }
    if count < 0 {
        text[..point]
            .grapheme_indices(true)
            .rev()
            .nth(count.unsigned_abs() as usize - 1)
            .map(|(i, _)| i)
            .unwrap_or(0)
    } else {
        text[point..]
            .grapheme_indices(true)
            .nth(count as usize)
            .map(|(i, _)| point + i)
            .unwrap_or(text.len())
    }
}
fn line_start(text: &str, point: usize) -> usize {
    text[..point].rfind('\n').map(|i| i + 1).unwrap_or(0)
}
fn line_end(text: &str, point: usize) -> usize {
    text[point..]
        .find('\n')
        .map(|i| point + i)
        .unwrap_or(text.len())
}
fn line_offset(text: &str, point: usize, delta: i32) -> usize {
    let mut p = line_start(text, point);
    for _ in 0..delta.unsigned_abs() {
        let next = if delta < 0 {
            if p == 0 { 0 } else { line_start(text, p - 1) }
        } else {
            let end = line_end(text, p);
            if end < text.len() { end + 1 } else { end }
        };
        if next == p {
            break;
        }
        p = next;
    }
    p
}
fn kill_lines(text: &str, point: usize, count: i32, explicit: bool) -> Range<usize> {
    if !explicit {
        return kill_line(text, point);
    }
    let end = if count > 0 {
        let mut p = point;
        for _ in 0..count {
            let e = line_end(text, p);
            p = if e < text.len() { e + 1 } else { e };
            if p == text.len() {
                break;
            }
        }
        p
    } else {
        line_offset(text, point, count)
    };
    point.min(end)..point.max(end)
}
fn structural_motion(text: &str, point: usize, forward: bool, section: bool) -> usize {
    use crate::manuscript::{LineType, lines};
    let rows = lines(text);
    if section {
        let starts = rows
            .iter()
            .filter(|l| l.kind == LineType::Structure)
            .map(|l| l.range.start);
        return if forward {
            starts.filter(|&p| p > point).next().unwrap_or(text.len())
        } else {
            starts.filter(|&p| p < point).last().unwrap_or(0)
        };
    }
    if forward {
        let Some(i) = rows.iter().position(|l| {
            l.kind == LineType::Lyric
                && l.range.end >= point
                && l.range.start >= line_start(text, point)
        }) else {
            return text.len();
        };
        rows.iter()
            .skip(i + 1)
            .find(|l| l.kind != LineType::Lyric)
            .map(|l| l.range.start)
            .unwrap_or(text.len())
    } else {
        let Some(mut i) = rows
            .iter()
            .rposition(|l| l.kind == LineType::Lyric && l.range.start < point)
        else {
            return 0;
        };
        while i > 0 && rows[i - 1].kind == LineType::Lyric {
            i -= 1;
        }
        rows[i].range.start
    }
}
fn motion(
    text: &str,
    point: usize,
    selected: &Range<usize>,
    command: Command,
    count: i32,
    marked: bool,
) -> usize {
    use Command::*;
    if count == 0 {
        return point;
    }
    let direction = match command {
        Backward | WordBackward | StanzaBackward | SectionBackward => -count,
        _ => count,
    };
    match command {
        Forward | Backward => {
            if !marked && !selected.is_empty() {
                let edge = if direction < 0 {
                    selected.start
                } else {
                    selected.end
                };
                repeat_grapheme(text, edge, direction - direction.signum())
            } else {
                repeat_grapheme(text, point, direction)
            }
        }
        WordForward | WordBackward => repeat_word(text, point, direction),
        LineStart => line_offset(text, point, count - 1),
        LineEnd => line_end(text, line_offset(text, point, count - 1)),
        SentenceForward | SentenceBackward => {
            let mut p = point;
            let forward = (command == SentenceForward) ^ (count < 0);
            for _ in 0..count.unsigned_abs() {
                p = crate::prose::sentence(text, p, forward)
            }
            p
        }
        IndentationStart => {
            let a = line_start(text, point);
            a + text[a..line_end(text, point)]
                .chars()
                .take_while(|c| matches!(c, ' ' | '\t'))
                .map(char::len_utf8)
                .sum::<usize>()
        }
        BufferStart => 0,
        BufferEnd => text.len(),
        StanzaForward | StanzaBackward | SectionForward | SectionBackward => {
            let section = matches!(command, SectionForward | SectionBackward);
            let mut p = point;
            for _ in 0..direction.unsigned_abs() {
                let next = structural_motion(text, p, direction > 0, section);
                if next == p {
                    break;
                }
                p = next;
            }
            p
        }
        _ => point,
    }
}
#[cfg(test)]
mod tests {
    use super::{KillRing, from_utf16, kill_line, to_utf16, word_backward, word_forward};
    #[test]
    fn kills_line_contents_then_newline_without_eating_next_line() {
        let text = "first\nsecond";
        assert_eq!(kill_line(text, 0), 0..5);
        assert_eq!(kill_line(text, 5), 5..6);
        assert_eq!(kill_line(text, text.len()), text.len()..text.len());
    }
    #[test]
    fn consecutive_kills_join_in_reading_order_and_separate_after_movement() {
        let mut r = KillRing::default();
        r.push("river".into(), false);
        r.push("\n".into(), false);
        assert_eq!(r.get(0), Some("river\n"));
        r.consecutive = false;
        r.push("moon".into(), true);
        r.push("silver ".into(), true);
        assert_eq!(r.get(0), Some("silver moon"));
        assert_eq!(r.get(1), Some("river\n"));
    }
    #[test]
    fn unicode_ranges_preserve_emoji_and_combining_marks() {
        let text = "🎵 cafe\u{301} — river";
        let end = word_forward(text, 0);
        assert_eq!(&text[..end], "🎵 cafe\u{301}");
        assert_eq!(word_backward(text, text.len()), "🎵 cafe\u{301} — ".len());
        for (byte, _) in text.char_indices() {
            assert_eq!(from_utf16(text, to_utf16(text, byte)), byte);
        }
    }
    #[test]
    fn ring_is_bounded_and_collected_words_are_separate_entries() {
        let mut r = KillRing::default();
        for n in 0..80 {
            r.collect(n.to_string());
        }
        assert_eq!(r.entries.len(), 60);
        assert_eq!(r.get(0), Some("79"));
        assert_eq!(r.get(59), Some("20"));
    }
}

#[cfg(test)]
mod editing_tests {
    use super::*;
    #[test]
    fn universal_arguments_accept_digits_sign_zero_and_stay_bounded() {
        let mut a = Argument::default();
        a.universal();
        assert_eq!(a.count(), 4);
        a.universal();
        assert_eq!(a.count(), 16);
        a.digit(3);
        a.digit(2);
        assert_eq!(a.count(), 32);
        a.negative = true;
        assert_eq!(a.count(), -32);
        a.digit(0);
        for _ in 0..20 {
            a.digit(9);
        }
        assert_eq!(a.count(), -10_000);
        let mut zero = Argument::default();
        zero.universal();
        zero.digit(0);
        assert_eq!(zero.count(), 0);
    }
    #[test]
    fn repeated_character_motion_keeps_combined_and_emoji_graphemes_whole() {
        let text = "a\u{301}👩‍🎤月z";
        let p = repeat_grapheme(text, 0, 2);
        assert_eq!(&text[..p], "a\u{301}👩‍🎤");
        assert_eq!(repeat_grapheme(text, p, -2), 0);
        assert_eq!(repeat_grapheme(text, 0, 10_000), text.len());
        assert_eq!(repeat_grapheme(text, text.len(), -10_000), 0);
    }
    #[test]
    fn counted_kill_lines_include_newlines_and_allow_backwards_and_zero() {
        let text = "one\ntwo\nthree";
        assert_eq!(&text[kill_lines(text, 1, 2, true)], "ne\ntwo\n");
        assert_eq!(&text[kill_lines(text, 6, 0, true)], "tw");
        assert_eq!(&text[kill_lines(text, 10, -1, true)], "two\nth");
        assert_eq!(&text[kill_lines(text, 1, 1, false)], "ne");
        assert_eq!(&text[kill_lines(text, 1, 1, true)], "ne\n");
    }
    #[test]
    fn stanza_motion_respects_blank_structure_and_directive_lines() {
        let text = "[Verse]\nCafé moon\nsecond line\n\n  \nOther stanza\n[Chorus]\nSing\n{comment: cue}\nAgain";
        let first = text.find("Café").unwrap();
        let blank = text.find("\n\n").unwrap() + 1;
        assert_eq!(structural_motion(text, first, true, false), blank);
        let next = structural_motion(text, blank, true, false);
        assert_eq!(next, text.find("[Chorus]").unwrap());
        assert_eq!(
            structural_motion(text, next, false, false),
            text.find("Other").unwrap()
        );
        assert_eq!(structural_motion(text, first + 2, false, false), first);
        assert_eq!(
            structural_motion(text, text.find("Sing").unwrap(), true, false),
            text.find("{comment").unwrap()
        );
    }
    #[test]
    fn section_motion_accepts_arbitrary_labels_and_stops_at_buffer_edges() {
        let text = "[Verse 1]\nA\n[Chorus]\nB\n [A custom bridge] \nC";
        let chorus = text.find("[Chorus]").unwrap();
        let bridge = text.find(" [A custom").unwrap();
        assert_eq!(structural_motion(text, 0, true, true), chorus);
        assert_eq!(structural_motion(text, chorus, true, true), bridge);
        assert_eq!(structural_motion(text, bridge, false, true), chorus);
        assert_eq!(
            structural_motion(text, text.find("\nB").unwrap() + 2, false, true),
            chorus
        );
        assert_eq!(structural_motion(text, text.len(), true, true), text.len());
        assert_eq!(structural_motion(text, 0, false, true), 0);
    }
    #[test]
    fn negative_motion_reverses_and_selected_char_motion_collapses_once() {
        assert_eq!(motion("abcd", 3, &(3..3), Command::Forward, -2, false), 1);
        assert_eq!(motion("abcd", 3, &(1..3), Command::Forward, 1, false), 3);
        assert_eq!(motion("abcd", 3, &(1..3), Command::Backward, 2, false), 0);
        assert_eq!(motion("abcd", 3, &(1..3), Command::Backward, 1, true), 2);
        assert_eq!(motion("abcd", 3, &(3..3), Command::Forward, 0, false), 3);
    }
}

#[cfg(test)]
mod backtab_regression {
    use gpui_component::input::backtab_range;
    #[test]
    fn backtab_reverses_inline_tab_without_deleting_lyrics() {
        for original in ["word", "écho", "one\ntwo", ""] {
            let mut text = format!("{original}  ");
            let range = backtab_range(&text, text.len(), 2);
            text.replace_range(range, "");
            assert_eq!(text, original);
        }
        assert_eq!(backtab_range("word", 4, 2), 0..0);
        assert_eq!(backtab_range("one\ntwo", 4, 2), 4..4);
        assert_eq!(backtab_range("word\t", 5, 2), 4..5);
        assert_eq!(backtab_range(" word", 5, 2), 0..1);
        assert_eq!(backtab_range("  word", 6, 2), 0..2);
    }
}

#[cfg(test)]
mod backward_word_shortcut_tests {
    #[test]
    fn backward_word_handles_words_tabs_and_spaces() {
        for (text, expected) in [
            ("one two", "one "),
            ("one\ttwo", "one\t"),
            ("two\t", ""),
            ("one  two  ", "one  "),
            ("écho", ""),
        ] {
            let start = super::word_backward(text, text.len());
            assert_eq!(&text[..start], expected);
        }
    }
}
