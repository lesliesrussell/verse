//! A quiet entrance to the writing room, available again from Help.
use super::*;

const OPENINGS: [(&str, &str, &str); 3] = [
    (
        "SONG",
        "A place that remembers",
        "[Verse 1]\nThe house still knows the sound of your name\n\n[Chorus]\n",
    ),
    (
        "POEM",
        "An ordinary object",
        "Inside the pocket of an old coat,\n",
    ),
    (
        "POEM",
        "A small impossible thing",
        "This morning, the moon forgot to leave.\n",
    ),
];

impl Verse {
    pub(super) fn close_welcome(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.welcome = false;
        // Commit the seed library only on an intentional first-run choice.
        // Opening the guide over existing writing never makes a new checkpoint.
        if self.first_run && self.store.can_write() {
            self.capture(cx);
            self.dirty = true;
            if self.save() {
                self.first_run = false;
            }
        }
        self.editor.read(cx).focus_handle(cx).focus(window);
        cx.notify();
    }

    fn use_opening(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if !self.store.can_write() {
            return;
        }
        let Some((kind, title, body)) = OPENINGS.get(index) else {
            return;
        };
        self.capture(cx);
        self.drafts.push(Draft::new(*title, *kind, *body));
        self.clear_catalog(window, cx);
        self.dirty = true;
        self.select(self.drafts.len() - 1, window, cx);
        self.welcome = false;
        self.first_run = false;
        self.save();
        self.editor.read(cx).focus_handle(cx).focus(window);
        self.status = "An opening to make your own — change any word".into();
        cx.notify();
    }

    pub(super) fn welcome_page(&self, window: &Window, cx: &mut Context<Self>) -> Stateful<Div> {
        // Match the page padding, content cap and column gap. Give text a definite
        // inner width so GPUI measures wrapping consistently while resizing.
        let card_width = ((f32::from(window.viewport_size().width) - 64.).min(1000.) - 16.) / 2.;
        div().id("welcome-page").key_context("Welcome").track_focus(&self.home_focus)
            .flex_1().min_h_0().overflow_y_scroll().px_8().py_6()
            .child(div().max_w(px(1000.)).mx_auto().flex().flex_col().gap_5()
                .child(label("A LITTLE ROOM FOR YOUR WORDS"))
                .child(div().font_family("Georgia").text_3xl().child("Every good line begins somewhere."))
                .child(div().text_sm().text_color(rgb(theme::palette().secondary)).max_w(px(710.)).child(
                    "A song, a poem, a thought you don't want to lose. Let the first version be a beginning. Your drafts save on this Mac as you write."))
                .child(div().grid().grid_cols(2).gap_4()
                    .child(self.start_card("SONG", "Make room for a melody", "Begin with a verse and chorus. Shape sections and collect chords as your song finds its voice.", card_width, cx))
                    .child(self.start_card("POEM", "Follow a line", "Start with an open page. Explore stanza shapes, word sounds, and gentle syllable guides.", card_width, cx)))
                .child(div().flex().items_center().gap_3()
                    .child(chip("welcome-continue", if self.first_run { "Explore the sample writing →" } else { "Back to your writing →" })
                        .on_click(cx.listener(|this, _, w, cx| this.close_welcome(w, cx))))
                    .child(chip("welcome-import", "Import writing…").on_click(cx.listener(|this, _, w, cx| {
                        this.close_welcome(w, cx); this.begin_import(w, cx);
                    })))
                    .child(label("Esc returns to your page")))
                .child(div().h(px(1.)).bg(rgb(theme::palette().border)))
                .child(div().flex().gap_6()
                    .child(div().flex_1().min_w_0().flex().flex_col().gap_3()
                        .child(div().font_family("Georgia").text_xl().child("Borrow a beginning"))
                        .child(label("Original opening lines to rewrite, continue, or leave behind."))
                        .children(OPENINGS.iter().enumerate().map(|(i, (kind, title, body))| {
                            div().p_3().rounded_lg().bg(rgb(theme::palette().surface)).flex().flex_col().gap_2()
                                .child(label(format!("{kind}  ·  {title}")))
                                .child(div().font_family("Georgia").text_sm().child(body.lines().find(|line| !line.starts_with('[')).unwrap_or("").to_string()))
                                .when(self.store.can_write(), |d| d.child(chip(("use-opening", i), "Use this opening →")
                                    .on_click(cx.listener(move |this, _, w, cx| this.use_opening(i, w, cx)))))
                        })))
                    .child(div().flex_1().min_w_0().flex().flex_col().gap_3()
                        .child(div().font_family("Georgia").text_xl().child("A few keys to feel at home"))
                        .child(label("C means Control · M means Option · ⌘ means Command"))
                        .children([
                            ("C-x C-x", "Exchange cursor and mark"),
                            ("C-x h", "Select whole writing area"),
                            ("M-@ / C-x l", "Select word / line"),
                            ("M-h", "Select stanza"),
                            ("C-t / M-t", "Transpose characters / words"),
                            ("M-u / l / c", "Uppercase / lowercase / capitalize word"),
                            ("C-x C-u / l", "Uppercase / lowercase selection"),
                            ("M-⇧↑ / ↓", "Move selected lines up / down"),
                            ("C-M-⇧↑ / ↓", "Move stanza up / down"),
                            ("C-o / M-^", "Open line / join previous line"),
                            ("M-SPC / M-\\", "One space / remove horizontal space"),
                            ("M-a / M-e", "Previous / next sentence"),
                            ("M-m", "First non-space character on line"),
                            ("C-v / M-v", "Page forward / backward"),
                            ("C-l", "Recenter: center, top, bottom"),
                            ("M-%", "Review and replace literal text"),
                            ("C-h", "Backspace"),
                            ("C-i", "Tab / indent"),
                            ("C-⇧h / C-⇧i", "Delete backward by word · includes tab spacing"),
                            ("C-f / C-b", "Forward / backward"),
                            ("C-n / C-p", "Next / previous line"),
                            ("C-a / C-e", "Start / end of line"),
                            ("M-f / M-b", "Move by word"),
                            ("M-{ / M-}", "Previous / next stanza boundary"),
                            ("C-M-p / n", "Previous / next section heading"),
                            ("C-u · digits", "Repeat editing / motion; C-g cancels"),
                            ("C-space · C-g", "Set mark · cancel mark"),
                            ("C-w / M-w", "Kill / copy region"),
                            ("C-k · M-d", "Kill line · kill word"),
                            ("C-y / M-y", "Yank · cycle kill ring"),
                            ("C-/ · C-_", "Undo"),
                            ("C-x u", "Undo: Control-X, then U"),
                            ("C-?", "Redo: Control-Shift-/"),
                            ("C-M-_", "Redo: Control-Option-underscore"),
                            ("C-s", "Floating search · repeat for next match"),
                            ("C-r", "Previous match while searching"),
                            ("Esc / C-g", "Close search and resume editing"),
                            ("C-x C-s", "Save now"),
                            ("⌘⇧T", "Song / poetry tools"),
                            ("⌘⇧G", "Show / hide rhyme gutter"),
                            ("⌘⌥I", "Inspect line: reading, meter, sound, form"),
                            ("C-;", "Edit line performance direction · ⌘↵ saves"),
                            ("Esc / C-g", "Cancel performance direction popup"),
                            ("⌘K", "Place chord above lyric word"),
                            ("⌘R", "Fuzzy rhyme picker · Enter inserts"),
                            ("⌘⇧D", "Create scratch from selected passage"),
                            ("⌘S", "Save scratch and mark ready"),
                            ("⌘↵", "Return to current manuscript"),
                            ("⌘⇧P", "Search scratches · Enter compares passages"),
                            ("⌘⌥J", "Ask Codex or Claude Code about a chosen passage"),
                            ("Comparison", "Highlighted words changed · Show in context previews full draft"),
                            ("⌘⇧↵", "Keep audition · C-/ can undo"),
                            ("⌘1 / 2 / 3", "Verse / Chorus / Bridge line"),
                            ("⌘4 / 5 / 6", "Pre-chorus / Intro / Outro line"),
                            ("⌘N / ⌘⇧N", "New song / poem"),
                            ("⌘L", "Find a draft"),
                            ("↑ / ↓ · Return", "Choose / open a search result"),
                            ("⌘⌥1 / ⌘⌥2", "Manuscript / word desk"),
                            ("⌘,", "Writing preferences"),
                        ].into_iter().map(|(key, description)| div().flex().gap_4()
                            .child(div().w(px(112.)).flex_shrink_0().text_sm().text_color(rgb(theme::palette().secondary)).child(key))
                            .child(div().text_sm().child(description))))
                        .child(label("Gutter: SY syllables · RY = perfect / ≈ vowel / ↺ repeat / ? unknown / — unmatched · SC rhyme scheme"))
                        .child(label("Collections are ordered shelves for albums, books, and sets. Use + to create one and … to add or arrange writing. Drafts are shared across shelves. Select a shelf for collection export; All returns to your complete library. ⌘Return saves the collection name and description; Esc/C-g closes its editor."))
                        .child(label("Native selection, clipboard, and Undo also work. Save version preserves an alternate draft; History brings it back."))))
                .child(div().p_4().rounded_lg().bg(rgb(theme::palette().surface)).flex().flex_col().gap_2()
                    .child(div().text_sm().child("Let the word desk be a companion."))
                    .child(label("Find rhymes and vowel echoes without an account or network connection. The gear beside the word field holds rhyme mode and the syllable slider. Syllable and stress readings are suggestions; your voice has the last word. Inspect a line with ⌘⌥I: choose a pronunciation or tap syllables to shape stress, explore meter, sound echoes, and forms. Personal readings belong to that word occurrence; form and meter choices save with the draft. Select a passage before opening to explore its sound. Export a copy or your full library from Export… Clipboard for Suno copies lyrics and section cues ready for its Lyrics field.")))
            )
    }

    fn start_card(
        &self,
        kind: &'static str,
        title: &'static str,
        description: &'static str,
        width: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        div()
            .w(px(width))
            .min_w_0()
            .p_5()
            .rounded_lg()
            .border_1()
            .border_color(rgb(theme::palette().hover))
            .bg(rgb(theme::palette().raised))
            .flex()
            .flex_col()
            .gap_3()
            .child(label(kind))
            .child(div().font_family("Georgia").text_xl().child(title))
            .child(
                div()
                    .w(px((width - 42.).max(0.))) // Two 20px paddings and 1px borders.
                    .flex_shrink_0()
                    .text_sm()
                    .text_color(rgb(theme::palette().secondary))
                    .child(description),
            )
            .when(self.store.can_write(), |d| {
                d.child(
                    chip(
                        if kind == "SONG" {
                            "welcome-song"
                        } else {
                            "welcome-poem"
                        },
                        if kind == "SONG" {
                            "New song  ⌘N"
                        } else {
                            "New poem  ⌘⇧N"
                        },
                    )
                    .on_click(cx.listener(move |this, _, w, cx| this.new_draft(kind, w, cx))),
                )
            })
    }
}
