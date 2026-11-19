//! Fuzzy selection from the current word-desk rhymes, anchored to the manuscript caret.
use super::*;

pub(super) struct PendingRhyme {
    draft_id: String,
    body: String,
    cursor: usize,
    source: String,
    mode: RhymeMode,
    filter: u8,
    words: Vec<words::Rhyme>,
    selected: usize,
    scroll: ScrollHandle,
}
fn insertion_point(body: &str, cursor: usize) -> bool {
    cursor <= body.len()
        && body.is_char_boundary(cursor)
        && manuscript::lines(body)
            .iter()
            .find(|line| line.range.start <= cursor && cursor <= line.range.end)
            .is_some_and(|line| {
                matches!(
                    line.kind,
                    manuscript::LineType::Lyric | manuscript::LineType::Blank
                )
            })
}
fn insert_word(body: &str, cursor: usize, word: &str) -> Option<(String, usize)> {
    if !insertion_point(body, cursor) {
        return None;
    }
    let mut next = body.to_owned();
    next.insert_str(cursor, word);
    Some((next, cursor + word.len()))
}
pub(super) fn fuzzy_score(query: &str, word: &str) -> Option<usize> {
    if query.is_empty() || query == word {
        return Some(0);
    }
    if word.starts_with(query) {
        return Some(10 + word.len() - query.len());
    }
    if let Some(at) = word.find(query) {
        return Some(100 + at);
    }
    let mut chars = word.char_indices();
    let mut last = 0;
    for wanted in query.chars() {
        last = chars.find(|(_, c)| *c == wanted)?.0;
    }
    let prefix = query
        .chars()
        .zip(word.chars())
        .take_while(|(a, b)| a == b)
        .count();
    Some(1000 + last + word.len() - prefix)
}
fn choices(words: &[words::Rhyme], query: &str) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    let mut matches: Vec<_> = words
        .iter()
        .enumerate()
        .filter_map(|(i, word)| fuzzy_score(&query, word.word).map(|score| (score, i)))
        .collect();
    matches.sort_by_key(|pair| *pair);
    matches.into_iter().map(|(_, i)| i).collect()
}
impl Verse {
    pub(super) fn begin_rhyme_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.pending_rhyme.is_some() {
            self.rhyme_input.read(cx).focus_handle(cx).focus(window);
            return;
        }
        if self.welcome
            || !self.can_edit_manuscript()
            || self.pending_chord.is_some()
            || ![&self.editor, &self.query]
                .iter()
                .any(|input| input.read(cx).focus_handle(cx).is_focused(window))
        {
            self.status = "Place the cursor in your manuscript, then press ⌘R for rhymes".into();
            cx.notify();
            return;
        }
        self.capture(cx);
        let body = self.editor.read(cx).value().to_string();
        let cursor = self.editor.read(cx).cursor();
        if !insertion_point(&body, cursor) {
            self.status = "Place the cursor on a lyric or blank line to insert a rhyme".into();
            cx.notify();
            return;
        }
        let source = words::desk_query(&body, cursor, &self.query.read(cx).value());
        let results = dictionary().rhymes(
            &source,
            self.preferences.rhyme_mode,
            self.preferences.syllable_filter,
        );
        self.pending_rhyme = Some(PendingRhyme {
            draft_id: self.drafts[self.active].id.clone(),
            body,
            cursor,
            source,
            mode: self.preferences.rhyme_mode,
            filter: self.preferences.syllable_filter,
            words: results.words,
            selected: 0,
            scroll: ScrollHandle::new(),
        });
        self.rhyme_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.rhyme_input.read(cx).focus_handle(cx).focus(window);
        cx.notify();
    }
    pub(super) fn reset_rhyme_picker(&mut self) {
        if let Some(target) = &mut self.pending_rhyme {
            target.selected = 0;
            target.scroll.scroll_to_item(0);
        }
    }
    pub(super) fn step_rhyme_choice(&mut self, direction: isize, cx: &mut Context<Self>) {
        if let Some(target) = &mut self.pending_rhyme {
            let count = choices(&target.words, &self.rhyme_input.read(cx).value()).len();
            target.selected = target
                .selected
                .saturating_add_signed(direction)
                .min(count.saturating_sub(1));
            target.scroll.scroll_to_item(target.selected);
        }
        cx.notify();
    }
    pub(super) fn cancel_rhyme_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.pending_rhyme = None;
        self.editor.read(cx).focus_handle(cx).focus(window);
        cx.notify();
    }
    pub(super) fn confirm_rhyme_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target) = &self.pending_rhyme else {
            return;
        };
        if !self.can_edit_manuscript()
            || target.draft_id != self.drafts[self.active].id
            || target.body != self.editor.read(cx).value().as_str()
        {
            self.cancel_rhyme_picker(window, cx);
            self.status = "The manuscript changed — press ⌘R again at your insertion point".into();
            return;
        }
        let matches = choices(&target.words, &self.rhyme_input.read(cx).value());
        let Some(&index) = matches.get(target.selected) else {
            return;
        };
        let word = target.words[index].word;
        let cursor = target.cursor;
        let Some((_, next_cursor)) = insert_word(&target.body, cursor, word) else {
            self.cancel_rhyme_picker(window, cx);
            return;
        };
        let offset_utf16 = target.body[..cursor].encode_utf16().count();
        self.pending_rhyme = None;
        self.emacs.reset();
        self.editor.update(cx, |state, cx| {
            state.replace_text_in_range(Some(offset_utf16..offset_utf16), word, window, cx);
            state.set_cursor_position(state.text().offset_to_position(next_cursor), window, cx);
        });
        self.capture(cx);
        self.save();
        self.editor.read(cx).focus_handle(cx).focus(window);
        self.status = format!("Inserted “{word}” · C-/ undo · C-? redo");
        cx.notify();
    }
    pub(super) fn rhyme_picker_popup(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let target = self.pending_rhyme.as_ref().unwrap();
        let matches = choices(&target.words, &self.rhyme_input.read(cx).value());
        div().id("rhyme-picker-backdrop").absolute().inset_0().occlude()
            .flex().items_center().justify_center()
            .on_mouse_down(MouseButton::Left,cx.listener(|this,_,w,cx|this.cancel_rhyme_picker(w,cx)))
            .child(floating::at(self.popup_anchor(target.cursor,cx),floating::surface().id("rhyme-picker").key_context("RhymePicker").w(px(320.)).max_h(px(440.))
                .overflow_y_scroll().occlude().p_3()
                .flex().flex_col().gap_2()
                .on_mouse_down(MouseButton::Left,|_,_,cx|cx.stop_propagation())
                .child(div().flex().justify_between().items_center().gap_2()
                    .child(div().font_family(".AppleSystemUIFont").text_sm().child(if target.source.is_empty(){"Choose a rhyme".into()}else{format!("Rhymes for “{}”",target.source)}))
                    .child(floating::chip("close-rhyme-picker","×").on_click(cx.listener(|this,_,w,cx|this.cancel_rhyme_picker(w,cx)))))
                .child(label(format!("{} · {} syllables",target.mode.label(),match target.filter{0=>"Any".to_string(),3=>"3+".into(),n=>n.to_string()})))
                .child(floating::query(&self.rhyme_input))
                .child(label(format!("{} matches · fuzzy search",matches.len())))
                .child(div().id("rhyme-picker-results").track_scroll(&target.scroll).max_h(px(240.)).min_h(px(44.)).overflow_y_scroll().flex().flex_col().gap_1()
                    .children(matches.iter().enumerate().map(|(row,&index)| {
                        let word = &target.words[index];
                        div().id(("rhyme-choice",row)).h(px(32.)).flex_shrink_0().px_3().rounded_md()
                            .bg(if row==target.selected { rgba(floating::selected()) } else { rgba(0x00000000) }).cursor_pointer()
                            .flex().items_center().justify_between()
                            .child(word.word.to_owned()).child(label(format!("{} syllable{}",word.syllables,if word.syllables==1{""}else{"s"})))
                            .on_click(cx.listener(move|this,_,w,cx| {
                                if let Some(target)= &mut this.pending_rhyme{target.selected=row;}
                                this.confirm_rhyme_picker(w,cx);
                            }))
                    })))
                .when(matches.is_empty(),|d|d.child(label(if target.source.is_empty(){"Type a source word in the word desk, then open this picker again."}else if target.words.is_empty(){"No available rhymes with these word-desk filters. Try another source or filter."}else{"No matches. Shorten or clear the fuzzy search."})))
                .child(label("↑ ↓ choose · Enter inserts · Esc / C-g cancels"))))
    }
}
#[cfg(test)]
mod tests {
    use super::{choices, insert_word};
    use crate::words::{self, RhymeMode, dictionary};
    #[test]
    fn fuzzy_picker_searches_all_results_and_ranks_matches() {
        let words = vec![
            words::Rhyme {
                word: "silver",
                syllables: 2,
            },
            words::Rhyme {
                word: "sliver",
                syllables: 2,
            },
            words::Rhyme {
                word: "liver",
                syllables: 2,
            },
        ];
        assert_eq!(choices(&words, "SLVR"), vec![1, 0]);
        assert_eq!(choices(&words, "liver"), vec![2, 1]);
        assert_eq!(choices(&words, ""), vec![0, 1, 2]);
        assert!(choices(&words, "xyz").is_empty());
        let results = dictionary().rhymes("light", RhymeMode::Perfect, 0);
        assert!(results.words.len() > 36);
        let last = results.words.last().unwrap().word;
        assert_eq!(results.words[choices(&results.words, last)[0]].word, last);
    }
    #[test]
    fn inserts_exactly_at_unicode_caret_without_replacing_existing_words() {
        let body = "[Verse]\\n🎵 Café  moon".replace("\\n", "\n");
        let cursor = body.find(" moon").unwrap();
        let (next, point) = insert_word(&body, cursor, "light").unwrap();
        assert_eq!(next, "[Verse]\n🎵 Café light moon");
        assert_eq!(&next[point..], " moon");
        assert!(insert_word(&body, body.find('é').unwrap() + 1, "light").is_none());
        assert!(insert_word(&body, 2, "light").is_none());
        assert!(insert_word("{key: C}", 3, "light").is_none());
        assert_eq!(insert_word("", 0, "moon"), Some(("moon".into(), 4)));
        assert!(insert_word(&body, body.len() + 1, "light").is_none());
    }
}
