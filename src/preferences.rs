//! Portable writing-room preferences. Manuscript content and history are independent.
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub font_size: u16,
    #[serde(skip_serializing)]
    pub typeface: u8,
    pub manuscript_font: Option<String>,
    pub spacing: u8,
    pub reduced_motion: bool,
    pub show_gutter: bool,
    pub appearance: crate::theme::Appearance,
    pub rhyme_mode: crate::words::RhymeMode,
    pub syllable_filter: u8,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            font_size: 20,
            typeface: 0,
            manuscript_font: None,
            spacing: 1,
            reduced_motion: false,
            show_gutter: true,
            appearance: Default::default(),
            rhyme_mode: crate::words::RhymeMode::Assonance,
            syllable_filter: 2,
        }
    }
}
impl Preferences {
    pub fn normalize(&mut self) {
        self.font_size = self.font_size.clamp(16, 28);
        self.typeface = self.typeface.min(2);
        self.spacing = self.spacing.min(2);
        self.syllable_filter = self.syllable_filter.min(3);
        self.manuscript_font = self.manuscript_font.take().and_then(|name| {
            let name = name.trim();
            (!name.is_empty() && name.len() <= 200 && !name.chars().any(char::is_control))
                .then(|| name.to_owned())
        });
        if self.manuscript_font.is_none() {
            self.manuscript_font = match self.typeface {
                1 => Some(".AppleSystemUIFont".into()),
                2 => Some("Menlo".into()),
                _ => None,
            };
        }
    }
    pub fn family(&self) -> &str {
        if let Some(name) = &self.manuscript_font {
            return name;
        }
        match self.typeface {
            1 => ".AppleSystemUIFont",
            2 => "Menlo",
            _ => "Courier Prime",
        }
    }
    pub fn resolved_family<'a>(&'a self, available: &[String]) -> &'a str {
        let family = self.family();
        if available.iter().any(|name| name == family) {
            family
        } else {
            "Courier Prime"
        }
    }
    pub fn line_height(&self) -> f32 {
        match self.spacing {
            0 => 1.5,
            2 => 2.1,
            _ => 1.8,
        }
    }
}

use super::*;
impl Verse {
    pub(super) fn open_preferences(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.pending_chord = None;
        self.pending_rhyme = None;
        if self.welcome {
            self.close_welcome(window, cx);
        }
        self.preferences_open = !self.preferences_open;
        self.focus = false;
        self.history_open = false;
        self.tools_open = false;
        cx.notify();
    }
    pub(super) fn set_preferences(
        &mut self,
        mut value: Preferences,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.store.can_write() {
            return;
        }
        value.normalize();
        if self.preferences == value {
            return;
        }
        self.capture(cx);
        self.preferences = value;
        self.rhyme_page = 0;
        self.syllable_slider.update(cx, |s, c| {
            s.set_value(self.preferences.syllable_filter as f32, window, c)
        });
        theme::apply(self.preferences.appearance, window, cx);
        let selected = self
            .preferences
            .resolved_family(&self.manuscript_fonts)
            .to_owned();
        let fonts = self.manuscript_fonts.clone();
        self.font_picker.update(cx, |picker, cx| {
            picker.set_items(
                gpui_component::select::SearchableVec::new(fonts),
                window,
                cx,
            );
            picker.set_selected_value(&selected, window, cx);
        });
        self.dirty = true;
        if self.save() {
            self.status = "Writing preferences saved — your words stay as written".into();
        }
        cx.notify();
    }
    pub(super) fn preferences_panel(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let editable = self.store.can_write();
        div().id("preferences-panel").w(px(304.)).flex_shrink_0().min_h_0().overflow_y_scroll()
            .p_5().border_l_1().border_color(rgb(theme::palette().border)).flex().flex_col().gap_4()
            .child(div().flex().items_center().justify_between().gap_2()
                .child(label("YOUR WRITING ROOM"))
                .child(chip("close-preferences", "×").on_click(cx.listener(|this, _, w, cx| {
                    this.preferences_open = false; this.focus_editor(w, cx);
                }))))
            .child(div().font_family("Georgia").text_2xl().child("Settle into the page"))
            .child(label("Choose a comfortable manuscript. These choices apply to every draft and save with your library."))
            .child(label("ROSEWOOD APPEARANCE"))
            .child(div().flex().gap_2().children([(theme::Appearance::Dark,"Ember"),(theme::Appearance::Light,"Porcelain"),(theme::Appearance::System,"System")].into_iter().enumerate().map(|(i,(appearance,name))| {
                let mut value=self.preferences.clone();value.appearance=appearance;
                chip(("appearance",i),name).bg(rgb(if self.preferences.appearance==appearance{theme::palette().selection}else{theme::palette().raised}))
                    .when(editable,|d|d.on_click(cx.listener(move|t,_,w,c|t.set_preferences(value.clone(),w,c))))
            })))
            .child(label("Ember is dark; Porcelain is light. System follows your Mac’s appearance."))
            .child(label("MANUSCRIPT FONT"))
            .child(gpui_component::select::Select::new(&self.font_picker).w_full().menu_width(px(290.)).search_placeholder("Search installed fonts…").disabled(!editable))
            .child(label("Courier Prime is the fixed-width default. Choose any installed font for your manuscript."))
            .when(self.preferences.family() != self.preferences.resolved_family(&self.manuscript_fonts), |d| d.child(label(format!("{} is unavailable on this Mac. Using Courier Prime.",self.preferences.family()))))
            .child(div().flex().flex_wrap().gap_2().children(["Courier Prime", "Menlo", "Courier New"].into_iter().filter(|name|self.manuscript_fonts.iter().any(|font|font==name)).enumerate().map(|(i,name)| {
                let mut value = self.preferences.clone(); value.typeface = 0; value.manuscript_font = Some(name.into());
                chip(("manuscript-font-preset",i),name).bg(rgb(if self.preferences.resolved_family(&self.manuscript_fonts)==name{theme::palette().selection}else{theme::palette().raised}))
                    .when(editable, |d|d.on_click(cx.listener(move|this,_,w,cx|this.set_preferences(value.clone(),w,cx))))
            })))
            .child(label("MANUSCRIPT SIZE"))
            .child(div().flex().flex_wrap().gap_2().children([16u16,18,20,22,24,28].into_iter().map(|size| {
                let mut value = self.preferences.clone(); value.font_size = size;
                chip(("type-size", size as usize), size.to_string()).bg(rgb(if self.preferences.font_size == size {theme::palette().selection} else {theme::palette().raised}))
                    .when(editable, |d| d.on_click(cx.listener(move |this, _, w, cx| this.set_preferences(value.clone(), w, cx))))
            })))
            .child(label("LINE SPACING"))
            .child(div().flex().flex_wrap().gap_2().children(["Close", "Airy", "Open"].into_iter().enumerate().map(|(i, name)| {
                let mut value = self.preferences.clone(); value.spacing = i as u8;
                chip(("line-spacing", i), name).bg(rgb(if self.preferences.spacing == i as u8 {theme::palette().selection} else {theme::palette().raised}))
                    .when(editable, |d| d.on_click(cx.listener(move |this, _, w, cx| this.set_preferences(value.clone(), w, cx))))
            })))
            .child(div().h(px(1.)).bg(rgb(theme::palette().border)))
            .child(label("MOTION"))
            .child(chip("reduced-motion", if self.preferences.reduced_motion {"Reduced motion · On"} else {"Reduced motion · Off"})
                .bg(rgb(if self.preferences.reduced_motion {theme::palette().selection} else {theme::palette().raised}))
                .when(editable, |d| d.on_click(cx.listener(|this, _, w, cx| {
                    let mut value = this.preferences.clone(); value.reduced_motion = !value.reduced_motion;
                    this.set_preferences(value, w, cx);
                }))))
            .child(label("Reduced motion keeps the opening accent still. The writing page stays quiet while you work."))
            .child(div().p_3().rounded_lg().bg(rgb(theme::palette().surface)).flex().flex_col().gap_2()
                .child(label("A LITTLE PREVIEW"))
                .child(div().w(px(238.)).font_family(self.preferences.resolved_family(&self.manuscript_fonts).to_owned()).text_size(px(self.preferences.font_size as f32)).line_height(relative(self.preferences.line_height())).child("A line can leave\na little room\nfor another.")))
            .when(editable, |d| d.child(chip("reset-preferences", "Restore defaults").on_click(cx.listener(|this, _, w, cx| this.set_preferences(Preferences::default(), w, cx)))))
            .when(!editable, |d| d.child(label("This library is viewing only. Reopen it with write access to save preferences.")))
            .child(label("⌘, opens this panel · ⌘⌥1 returns to your manuscript"))
    }
}

#[cfg(test)]
mod tests {
    use super::Preferences;
    use crate::library::{Draft, Library, Store};
    #[test]
    fn legacy_and_partial_preferences_keep_comfortable_defaults() {
        let legacy = Library::parse(br#"{"drafts":[]}"#).unwrap();
        assert_eq!(legacy.preferences, Preferences::default());
        let partial =
            Library::parse(br#"{"drafts":[],"preferences":{"reduced_motion":true}}"#).unwrap();
        assert!(partial.preferences.reduced_motion);
        assert_eq!(partial.preferences.font_size, 20);
        assert_eq!(partial.preferences.line_height(), 1.8);
    }
    #[test]
    fn next_word_defaults_and_all_saved_filters_survive_reopening() {
        use crate::words::RhymeMode;
        let legacy = Library::parse(br#"{"drafts":[],"preferences":{"font_size":22}}"#).unwrap();
        assert_eq!(legacy.preferences.rhyme_mode, RhymeMode::Assonance);
        assert_eq!(legacy.preferences.syllable_filter, 2);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("library.json");
        let draft = Draft::new("Kept words", "POEM", "Keep every word.");
        for mode in RhymeMode::ALL {
            for filter in 0..=3 {
                let mut opened = Store::open(path.clone(), || Library::new(vec![draft.clone()]));
                opened.library.preferences.rhyme_mode = mode;
                opened.library.preferences.syllable_filter = filter;
                opened.store.save(&opened.library).unwrap();
                drop(opened);
                let reopened =
                    Store::open(path.clone(), || panic!("must reload saved preferences"));
                assert_eq!(reopened.library.preferences.rhyme_mode, mode);
                assert_eq!(reopened.library.preferences.syllable_filter, filter);
                assert_eq!(reopened.library.drafts, vec![draft.clone()]);
            }
        }
        let invalid =
            Library::parse(br#"{"drafts":[],"preferences":{"syllable_filter":255}}"#).unwrap();
        assert_eq!(invalid.preferences.syllable_filter, 3);
    }
    #[test]
    fn manuscript_font_defaults_migrate_legacy_choices_and_fall_back_safely() {
        assert_eq!(Preferences::default().family(), "Courier Prime");
        for (legacy, family) in [
            (0, "Courier Prime"),
            (1, ".AppleSystemUIFont"),
            (2, "Menlo"),
        ] {
            let raw = format!(r#"{{"drafts":[],"preferences":{{"typeface":{legacy}}}}}"#);
            let library = Library::parse(raw.as_bytes()).unwrap();
            assert_eq!(library.preferences.family(), family);
            let saved = serde_json::to_vec(&library).unwrap();
            assert_eq!(Library::parse(&saved).unwrap().preferences.family(), family);
        }
        let mut prefs = Preferences {
            manuscript_font: Some("  My Writing Font  ".into()),
            ..Preferences::default()
        };
        prefs.normalize();
        assert_eq!(prefs.family(), "My Writing Font");
        assert_eq!(
            prefs.resolved_family(&["Courier Prime".into()]),
            "Courier Prime"
        );
        assert_eq!(prefs.family(), "My Writing Font");
        assert_eq!(
            prefs.resolved_family(&["My Writing Font".into()]),
            "My Writing Font"
        );
        prefs.manuscript_font = Some("Bad\nFont".into());
        prefs.normalize();
        assert_eq!(prefs.family(), "Courier Prime");
    }
    #[test]
    fn imported_values_are_bounded_before_layout() {
        let library = Library::parse(
            br#"{"drafts":[],"preferences":{"font_size":65535,"typeface":255,"spacing":255}}"#,
        )
        .unwrap();
        assert_eq!(library.preferences.font_size, 28);
        assert_eq!(library.preferences.family(), "Menlo");
        assert_eq!(library.preferences.line_height(), 2.1);
    }
    #[test]
    fn preferences_survive_durable_save_without_changing_drafts_or_history() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("library.json");
        let mut draft = Draft::new("Café moon", "POEM", "🎵 a little room\nfor another.");
        draft.checkpoint("First words");
        let mut opened = Store::open(path.clone(), || Library::new(vec![draft.clone()]));
        opened.library.preferences = Preferences {
            font_size: 24,
            typeface: 0,
            manuscript_font: Some("Courier New".into()),
            spacing: 2,
            reduced_motion: true,
            show_gutter: false,
            appearance: crate::theme::Appearance::Light,
            rhyme_mode: crate::words::RhymeMode::Perfect,
            syllable_filter: 3,
        };
        opened.store.save(&opened.library).unwrap();
        let expected = opened.library.preferences.clone();
        drop(opened);
        let reopened = Store::open(path, || panic!("saved library must exist"));
        assert_eq!(reopened.library.preferences, expected);
        assert_eq!(reopened.library.drafts, vec![draft]);
    }
}
