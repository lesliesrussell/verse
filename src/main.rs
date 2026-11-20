mod catalog;
mod chord_entry;
mod chord_layer;
mod chord_search;
mod collection_ui;
mod collections;
mod floating;
mod home;
mod line_inspector;
mod manuscript;
mod music;
mod navigation;
mod performance;
mod performance_ui;
mod poetics;
mod poetry_forms;
mod preferences;
mod prose;
mod replace_ui;
mod rhyme_picker;
mod scratch_compare;
mod scratch_ui;
mod scratches;
mod song_metadata;
mod theme;
use preferences::Preferences;
mod writing;
use catalog::{Scope, Sort};
mod library;
mod transfer;
mod ui;
use library::{Draft, Library, Store, library_path};
use transfer::ExportFormat;
mod assets;
mod assistant;
mod word_settings;
mod words;
use words::{RhymeMode, dictionary};
mod emacs;
use emacs::{Emacs, EmacsCommand};
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_component::input::InputEvent;
use gpui_component::{Root, Theme, ThemeMode, input::*};
use ratatui_core::{buffer::Buffer, layout::Rect, style::Color};
use std::time::{Duration, Instant};
use tachyonfx::{Effect, Interpolation, fx};

fn initial() -> Vec<Draft> {
    vec![
        Draft::new(
            "Where the light goes",
            "SONG",
            "[Verse 1]\nThe morning leaves its coat upon the chair\nA little gold still tangled in your hair\nWe leave the windows open to the rain\nAnd let the quiet call us home again\n\n[Chorus]\nI'll meet you where the light goes\nWhere the river learns to slow\nWith the things we never said\nAnd the seeds we never sow",
        ),
        Draft::new(
            "Small, ordinary things",
            "POEM",
            "A cup of tea.\nThe turning of a key.\nThe way the house\nremembers me.",
        ),
        Draft::new(
            "The blue hour",
            "POEM",
            "Between the day\nand what comes after,\na window holds\nthe last of our laughter.",
        ),
    ]
}
struct Verse {
    assistant: assistant::ui::Assistant,
    assistant_input: Entity<InputState>,
    assistant_focus: FocusHandle,
    preferences: Preferences,
    manuscript_fonts: Vec<String>,
    font_picker:
        Entity<gpui_component::select::SelectState<gpui_component::select::SearchableVec<String>>>,
    preferences_open: bool,
    welcome: bool,
    first_run: bool,
    home_focus: FocusHandle,
    annotation_revision: usize,
    chord_text_states: Vec<(
        String,
        usize,
        Vec<chord_layer::ChordAnchor>,
        Vec<song_metadata::KeyChange>,
        Vec<poetics::Reading>,
        Vec<performance::Direction>,
    )>,
    collections: Vec<collections::Collection>,
    active_collection: Option<String>,
    collection_edit: Option<String>,
    collection_name: Entity<InputState>,
    collection_description: Entity<InputState>,
    collection_focus: FocusHandle,
    drafts: Vec<Draft>,
    active: usize,
    editor: Entity<InputState>,
    scratch_editor: Entity<InputState>,
    scratch_name: Entity<InputState>,
    scratch_search: Entity<InputState>,
    scratch_view: Option<scratch_ui::ScratchView>,
    scratch_context: bool,
    pending_scratch: Option<scratch_ui::ScratchPicker>,
    title: Entity<InputState>,
    query: Entity<InputState>,
    chord_input: Entity<InputState>,
    pending_chord: Option<chord_entry::PendingChord>,
    rhyme_input: Entity<InputState>,
    pending_rhyme: Option<rhyme_picker::PendingRhyme>,
    tools_open: bool,
    chord_spelling: music::Spelling,
    performance_editor: Option<performance_ui::PendingPerformance>,
    performance_input: Entity<InputState>,
    performance_focus: FocusHandle,
    replace_pending: Option<replace_ui::PendingReplace>,
    replace_query: Entity<InputState>,
    replace_focus: FocusHandle,
    replace_value: Entity<InputState>,
    inspector: Option<line_inspector::PendingInspector>,
    inspector_focus: FocusHandle,
    form_counts: Entity<InputState>,
    form_rhyme: Entity<InputState>,
    library_search: Entity<InputState>,
    tag_input: Entity<InputState>,
    catalog_candidate: Option<String>,
    catalog_scroll: ScrollHandle,
    catalog_scope: Scope,
    catalog_sort: Sort,
    catalog_tag: Option<String>,
    show_tags: bool,
    show_details: bool,
    rhyme_page: usize,
    syllable_slider: Entity<gpui_component::slider::SliderState>,
    word_settings_focus: FocusHandle,
    word_settings_open: bool,
    rhyme_cache: Option<(String, RhymeMode, u8, words::RhymeResults)>,
    subscriptions: Vec<Subscription>,
    emacs: Emacs,
    status: String,
    focus: bool,
    store: Store,
    dirty: bool,
    save_task: Option<Task<()>>,
    history_open: bool,
    selected_version: Option<String>,
    export_open: bool,
    io_busy: bool,
    notice: Option<String>,
    effect: Effect,
    started: Instant,
}
impl Verse {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let path = library_path();
        let first_run = !path.exists();
        let opened = Store::open(path, || Library::new(initial()));
        let welcome = first_run && opened.store.can_write();
        let needs_migration = opened.store.needs_migration && opened.store.can_write();
        let preferences = opened.library.preferences.clone();
        theme::apply(preferences.appearance, window, cx);
        let mut manuscript_fonts: Vec<_> = cx
            .text_system()
            .all_font_names()
            .into_iter()
            .filter(|name| !name.starts_with('.'))
            .collect();
        manuscript_fonts.push("Courier Prime".into());
        if cfg!(target_os = "macos") {
            manuscript_fonts.push(".AppleSystemUIFont".into());
        }
        manuscript_fonts.sort_by_key(|name| name.to_lowercase());
        manuscript_fonts.dedup();
        let selected_font = preferences.resolved_family(&manuscript_fonts);
        let selected = manuscript_fonts
            .iter()
            .position(|name| name == selected_font)
            .map(gpui_component::IndexPath::new);
        let font_picker = cx.new(|cx| {
            gpui_component::select::SelectState::new(
                gpui_component::select::SearchableVec::new(manuscript_fonts.clone()),
                selected,
                window,
                cx,
            )
            .searchable(true)
        });
        let mut drafts = opened.library.drafts;
        if drafts.is_empty() {
            drafts.push(Draft::new("Untitled poem", "POEM", ""));
        }
        let status = if opened.store.can_write() {
            "Ready to write"
        } else {
            "Viewing only"
        }
        .into();
        let editor = cx.new(|cx| {
            InputState::new(window, cx)
                .multi_line(true)
                .searchable(true)
                .floating_search(true)
        });
        let scratch_editor = cx.new(|cx| {
            InputState::new(window, cx)
                .multi_line(true)
                .searchable(true)
                .floating_search(true)
        });
        let scratch_name = cx.new(|cx| InputState::new(window, cx));
        let scratch_search =
            cx.new(|cx| InputState::new(window, cx).placeholder("Find an alternative…"));
        let title = cx.new(|cx| InputState::new(window, cx));
        let query =
            cx.new(|cx| InputState::new(window, cx).placeholder("Word at cursor, or type…"));
        let rhyme_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Filter available rhymes…"));
        let chord_input = cx.new(|cx| InputState::new(window, cx).placeholder("Am7 or D/F#"));
        let library_search =
            cx.new(|cx| InputState::new(window, cx).placeholder("Search writing… ⌘L"));
        let tag_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Tags, separated by commas"));
        tag_input.update(cx, |s, cx| {
            s.set_value(drafts[0].tags.join(", "), window, cx)
        });
        editor.update(cx, |s, cx| s.set_value(drafts[0].body.clone(), window, cx));
        title.update(cx, |s, cx| s.set_value(drafts[0].title.clone(), window, cx));
        let home_focus = cx.focus_handle();
        if welcome {
            home_focus.focus(window);
        }
        let syllable_slider = cx.new(|_| {
            gpui_component::slider::SliderState::new()
                .min(0.)
                .max(3.)
                .step(1.)
                .default_value(preferences.syllable_filter as f32)
        });
        let word_settings_focus = cx.focus_handle();
        let inspector_focus = cx.focus_handle();
        let form_counts = cx.new(|cx| InputState::new(window, cx).placeholder("8 6 / 8 6"));
        let form_rhyme =
            cx.new(|cx| InputState::new(window, cx).placeholder("ABAB, or leave blank"));
        form_counts.update(cx, |s, c| {
            s.set_value(drafts[0].poetics.custom_counts.clone(), window, c)
        });
        form_rhyme.update(cx, |s, c| {
            s.set_value(drafts[0].poetics.custom_rhyme.clone(), window, c)
        });
        let collection_name = cx.new(|c| InputState::new(window, c).placeholder("Collection name"));
        let collection_description = cx.new(|c| {
            InputState::new(window, c)
                .placeholder("A theme, intention, or thread…")
                .multi_line(true)
        });
        let performance_input = cx.new(|c| {
            InputState::new(window, c)
                .multi_line(true)
                .placeholder("How should this line or section be performed?")
        });
        let replace_query =
            cx.new(|c| InputState::new(window, c).placeholder("Find literal text…"));
        let replace_value = cx.new(|c| InputState::new(window, c).placeholder("Replace with…"));
        let assistant_input = cx.new(|c| {
            InputState::new(window, c)
                .multi_line(true)
                .placeholder("What would you like help with?")
        });
        let mut this = Self {
            assistant: Default::default(),
            assistant_input: assistant_input.clone(),
            assistant_focus: cx.focus_handle(),
            replace_pending: None,
            replace_focus: cx.focus_handle(),
            replace_query: replace_query.clone(),
            replace_value: replace_value.clone(),
            performance_editor: None,
            performance_focus: cx.focus_handle(),
            performance_input: performance_input.clone(),
            collections: opened.library.collections,
            active_collection: None,
            collection_edit: None,
            collection_name: collection_name.clone(),
            collection_description: collection_description.clone(),
            collection_focus: cx.focus_handle(),
            annotation_revision: 0,
            chord_text_states: vec![],
            preferences,
            manuscript_fonts,
            font_picker: font_picker.clone(),
            preferences_open: false,
            welcome,
            first_run,
            home_focus,
            drafts,
            active: 0,
            editor: editor.clone(),
            scratch_editor: scratch_editor.clone(),
            scratch_name: scratch_name.clone(),
            scratch_search: scratch_search.clone(),
            scratch_view: None,
            scratch_context: false,
            pending_scratch: None,
            title: title.clone(),
            query: query.clone(),
            chord_input: chord_input.clone(),
            pending_chord: None,
            rhyme_input: rhyme_input.clone(),
            pending_rhyme: None,
            tools_open: false,
            chord_spelling: music::Spelling::Sharps,
            inspector: None,
            inspector_focus,
            form_counts: form_counts.clone(),
            form_rhyme: form_rhyme.clone(),
            library_search: library_search.clone(),
            tag_input: tag_input.clone(),
            catalog_candidate: None,
            catalog_scroll: ScrollHandle::new(),
            catalog_scope: Scope::All,
            catalog_sort: Sort::Recent,
            catalog_tag: None,
            show_tags: false,
            show_details: false,
            rhyme_page: 0,
            syllable_slider: syllable_slider.clone(),
            word_settings_focus,
            word_settings_open: false,
            rhyme_cache: None,
            subscriptions: vec![],
            emacs: Emacs::default(),
            status,
            store: opened.store,
            dirty: needs_migration,
            save_task: None,
            history_open: false,
            selected_version: None,
            export_open: false,
            io_busy: false,
            notice: None,
            focus: false,
            effect: fx::fade_from_fg(
                Color::Rgb(
                    (theme::palette().recessed >> 16) as u8,
                    (theme::palette().recessed >> 8) as u8,
                    theme::palette().recessed as u8,
                ),
                (1800, Interpolation::SineOut),
            ),
            started: Instant::now(),
        };
        this.subscriptions.push(cx.subscribe(
            &assistant_input,
            |t, input, event: &InputEvent, c| {
                t.emacs
                    .observe(input.entity_id(), &input.read(c).value(), event);
                if matches!(event, InputEvent::Change) {
                    t.assistant.cancel();
                    t.assistant.reply = None;
                    t.assistant.error = None;
                }
                c.notify();
            },
        ));
        for input in [
            replace_query,
            replace_value,
            form_counts,
            form_rhyme,
            collection_name,
            collection_description,
        ] {
            this.subscriptions
                .push(cx.subscribe(&input, |this, input, event: &InputEvent, cx| {
                    this.emacs
                        .observe(input.entity_id(), &input.read(cx).value(), event);
                    cx.notify();
                }));
        }
        this.subscriptions.push(cx.subscribe(
            &performance_input,
            |t, input, event: &InputEvent, c| {
                t.emacs
                    .observe(input.entity_id(), &input.read(c).value(), event);
                c.notify();
            },
        ));
        this.subscriptions.push(cx.subscribe_in(
            &syllable_slider,
            window,
            |this, _slider, event: &gpui_component::slider::SliderEvent, w, cx| {
                let gpui_component::slider::SliderEvent::Change(value) = event;
                let value = value.end().round().clamp(0., 3.) as u8;
                this.set_word_filters(this.preferences.rhyme_mode, value, w, cx);
            },
        ));
        this.subscriptions.push(cx.subscribe_in(
            &font_picker,
            window,
            |this,
             _,
             event: &gpui_component::select::SelectEvent<
                gpui_component::select::SearchableVec<String>,
            >,
             window,
             cx| {
                if let gpui_component::select::SelectEvent::Confirm(Some(name)) = event {
                    let mut value = this.preferences.clone();
                    value.typeface = 0;
                    value.manuscript_font = Some(name.clone());
                    this.set_preferences(value, window, cx);
                }
            },
        ));
        this.subscriptions.push(cx.observe(&editor, |_, _, cx| {
            let view = cx.entity().downgrade();
            cx.defer(move |cx| {
                _ = view.update(cx, |_, cx| cx.notify());
            });
        }));
        for input in [scratch_editor, scratch_name] {
            this.subscriptions
                .push(cx.subscribe(&input, |this, input, event: &InputEvent, cx| {
                    this.emacs
                        .observe(input.entity_id(), &input.read(cx).value(), event);
                    if matches!(event, InputEvent::Change) && this.capture_scratch(cx) {
                        this.schedule_save(cx);
                    }
                    cx.notify();
                }));
        }
        this.subscriptions.push(cx.subscribe(
            &scratch_search,
            |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    if let Some(p) = &mut this.pending_scratch {
                        p.selected = 0;
                        p.scroll.scroll_to_item(0);
                    }
                }
                cx.notify();
            },
        ));
        for input in [editor, title] {
            this.subscriptions
                .push(cx.subscribe(&input, |this, input, event: &InputEvent, cx| {
                    this.emacs
                        .observe(input.entity_id(), &input.read(cx).value(), event);
                    if matches!(event, InputEvent::Change) {
                        if this.capture(cx) {
                            this.schedule_save(cx);
                        }
                        cx.notify();
                    }
                }));
        }
        this.subscriptions
            .push(cx.subscribe(&query, |this, input, event: &InputEvent, cx| {
                this.emacs
                    .observe(input.entity_id(), &input.read(cx).value(), event);
                cx.notify();
            }));
        this.subscriptions.push(cx.subscribe(
            &rhyme_input,
            |this, input, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.reset_rhyme_picker();
                }
                this.emacs
                    .observe(input.entity_id(), &input.read(cx).value(), event);
                cx.notify();
            },
        ));
        this.subscriptions.push(cx.subscribe(
            &chord_input,
            |this, input, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.reset_chord_search();
                }
                this.emacs
                    .observe(input.entity_id(), &input.read(cx).value(), event);
                cx.notify();
            },
        ));
        this.subscriptions.push(cx.subscribe(
            &library_search,
            |this, input, event: &InputEvent, cx| {
                this.emacs
                    .observe(input.entity_id(), &input.read(cx).value(), event);
                if matches!(event, InputEvent::Change) {
                    this.catalog_candidate = None;
                    this.catalog_scroll.scroll_to_item(0);
                }
                cx.notify();
            },
        ));
        this.subscriptions.push(
            cx.subscribe(&tag_input, |this, input, event: &InputEvent, cx| {
                this.emacs
                    .observe(input.entity_id(), &input.read(cx).value(), event);
                if matches!(event, InputEvent::Change)
                    && this.store.can_write()
                    && !this.drafts[this.active].archived
                {
                    let tags = catalog::tags(&input.read(cx).value());
                    if tags != this.drafts[this.active].tags {
                        this.drafts[this.active].tags = tags;
                        this.dirty = true;
                        this.schedule_save(cx);
                    }
                }
                cx.notify();
            }),
        );
        this.subscriptions
            .push(cx.observe_window_appearance(window, |t, w, c| {
                if t.preferences.appearance == theme::Appearance::System {
                    theme::apply(t.preferences.appearance, w, c);
                    c.notify();
                }
            }));
        this.subscriptions.push(cx.observe_keystrokes(|t, e, _, c| {
            if e.action
                .as_ref()
                .is_some_and(|a| !a.as_any().is::<EmacsCommand>())
                && t.emacs.external_command()
            {
                t.status = "Argument cleared".into();
                c.notify();
            }
        }));
        if needs_migration {
            this.save();
        }
        this.subscriptions.push(cx.on_app_quit(|this, cx| {
            this.capture(cx);
            this.save();
            std::future::ready(())
        }));
        if !welcome {
            this.editor.read(cx).focus_handle(cx).focus(window);
        }
        this
    }
    fn editing_input(&self, window: &Window, cx: &App) -> Option<Entity<InputState>> {
        [
            &self.collection_name,
            &self.collection_description,
            &self.performance_input,
            &self.assistant_input,
            &self.replace_query,
            &self.replace_value,
            &self.form_counts,
            &self.form_rhyme,
            &self.scratch_editor,
            &self.scratch_name,
            &self.scratch_search,
            &self.editor,
            &self.title,
            &self.query,
            &self.chord_input,
            &self.rhyme_input,
            &self.library_search,
            &self.tag_input,
        ]
        .into_iter()
        .find(|input| input.read(cx).focus_handle(cx).is_focused(window))
        .cloned()
    }
    fn prefix_edit_key(&mut self, e: &KeyDownEvent, w: &mut Window, c: &mut Context<Self>) {
        if self.assistant.open {
            let key = &e.keystroke;
            if key.key == "escape" || (key.modifiers.control && key.key == "g") {
                w.prevent_default();
                c.stop_propagation();
                self.close_assistant(w, c);
                return;
            }
            if key.modifiers.platform && matches!(key.key.as_str(), "enter" | "return") {
                w.prevent_default();
                c.stop_propagation();
                self.ask_assistant(c);
                return;
            }
        }
        if self.performance_editor.is_some() {
            let key = &e.keystroke;
            let save = key.modifiers.platform && key.key == "enter";
            let cancel = key.key == "escape" || (key.modifiers.control && key.key == "g");
            if save || cancel {
                w.prevent_default();
                c.stop_propagation();
                if save {
                    self.save_performance(w, c);
                } else {
                    self.close_performance(w, c);
                }
                return;
            }
        }
        let Some(input) = self.editing_input(w, c) else {
            return;
        };
        if let Some(status) = self.emacs.prefix_key(e, &input, w, c) {
            self.status = status;
            w.prevent_default();
            c.stop_propagation();
            c.notify();
        }
    }
    fn edit_command(&mut self, action: &EmacsCommand, window: &mut Window, cx: &mut Context<Self>) {
        if self.assistant.open && matches!(action.command, emacs::Command::Quit) {
            self.close_assistant(window, cx);
            return;
        }
        if let Some(input) = self.editing_input(window, cx) {
            let mut moved_annotations = None;
            if input.entity_id() == self.editor.entity_id() && self.can_edit_manuscript() {
                let body = input.read(cx).value().to_string();
                if let Some(edit) = prose::plan_count(
                    &body,
                    input.read(cx).cursor(),
                    input.read(cx).selected_byte_range(),
                    action.command,
                    self.emacs.effective_count(),
                ) {
                    if !edit.lines.is_empty() {
                        self.capture(cx);
                        let mut new_body = body.clone();
                        new_body.replace_range(edit.range.clone(), &edit.text);
                        let line_move = matches!(
                            action.command,
                            emacs::Command::MoveLinesUp
                                | emacs::Command::MoveLinesDown
                                | emacs::Command::MoveStanzaUp
                                | emacs::Command::MoveStanzaDown
                        );
                        let new_lines = manuscript::lines(&new_body);
                        let line_anchor = |offset: usize| {
                            if line_move {
                                prose::line_start(&new_body, edit.map(offset).min(new_body.len()))
                            } else {
                                let row = body[..offset].bytes().filter(|b| *b == b'\n').count();
                                new_lines.get(row).map_or(new_body.len(), |l| l.range.start)
                            }
                        };
                        let d = &self.drafts[self.active];
                        let mut chords = d.chords.clone();
                        for a in &mut chords {
                            a.offset = edit.map(a.offset);
                        }
                        let mut keys = d.keys.clone();
                        for a in &mut keys {
                            a.offset = line_anchor(a.offset);
                        }
                        let mut readings = d.poetics.readings.clone();
                        for a in &mut readings {
                            a.offset = edit.map(a.offset);
                        }
                        let mut directions = d.directions.clone();
                        for a in &mut directions {
                            a.offset = line_anchor(a.offset);
                        }
                        chords.sort_by_key(|a| a.offset);
                        keys.sort_by_key(|a| a.offset);
                        readings.sort_by_key(|a| a.offset);
                        directions.sort_by_key(|a| a.offset);
                        moved_annotations = Some((new_body, chords, keys, readings, directions));
                    }
                }
            }
            let copied = if action.command == emacs::Command::CopyRegion
                && input.entity_id() == self.editor.entity_id()
            {
                let body = input.read(cx).value().to_string();
                let notes = performance::rebase(
                    &self.drafts[self.active].directions,
                    &self.drafts[self.active].body,
                    &body,
                );
                Some(performance::copy_range(
                    &body,
                    &notes,
                    input.read(cx).selected_byte_range(),
                ))
            } else {
                None
            };
            if let Some(status) = self.emacs.execute(action.command, &input, window, cx) {
                self.status = status;
            }
            if let Some((body, chords, keys, readings, directions)) = moved_annotations {
                let token = input.read(cx).editing_history_token();
                self.chord_text_states
                    .push((body, token, chords, keys, readings, directions));
                self.capture(cx);
            }
            if let Some(text) = copied {
                if !text.is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                }
            }
            cx.notify();
        } else {
            // Component-owned inputs (e.g. font search) retain standard editing.
            let native: Option<Box<dyn Action>> = match action.command {
                emacs::Command::DeleteForward => Some(Box::new(Delete)),
                emacs::Command::DeleteBackward => Some(Box::new(Backspace)),
                emacs::Command::Undo => Some(Box::new(Undo)),
                emacs::Command::Redo => Some(Box::new(Redo)),
                _ => None,
            };
            if let Some(native) = native {
                window.dispatch_action(native, cx);
            } else {
                cx.propagate();
            }
        }
    }
    fn capture(&mut self, cx: &App) -> bool {
        self.capture_scratch(cx);
        let next = self.editor.read(cx).value().to_string();
        let revision = self.editor.read(cx).editing_history_token();
        if next != self.drafts[self.active].body || revision != self.annotation_revision {
            let old = self.drafts[self.active].body.clone();
            let old_chords = self.drafts[self.active].chords.clone();
            let old_keys = self.drafts[self.active].keys.clone();
            let old_readings = self.drafts[self.active].poetics.readings.clone();
            let old_directions = self.drafts[self.active].directions.clone();
            let remembered = self
                .chord_text_states
                .iter()
                .rev()
                .find(|(body, token, _, _, _, _)| body == &next && *token == revision)
                .cloned();
            let chords = remembered
                .as_ref()
                .map(|(_, _, chords, _, _, _)| chords.clone())
                .unwrap_or_else(|| chord_layer::rebase(&old_chords, &old, &next));
            let readings = remembered
                .as_ref()
                .map(|(_, _, _, _, r, _)| r.clone())
                .unwrap_or_else(|| poetics::rebase(&old_readings, &old, &next));
            let directions = remembered
                .as_ref()
                .map(|(_, _, _, _, _, n)| n.clone())
                .unwrap_or_else(|| performance::rebase(&old_directions, &old, &next));
            let keys = remembered
                .map(|(_, _, _, keys, _, _)| keys)
                .unwrap_or_else(|| song_metadata::rebase(&old_keys, &old, &next));
            self.chord_text_states.retain(|(body, token, _, _, _, _)| {
                body != &old || *token != self.annotation_revision
            });
            self.chord_text_states.push((
                old,
                self.annotation_revision,
                old_chords.clone(),
                old_keys.clone(),
                old_readings.clone(),
                old_directions.clone(),
            ));
            if self.chord_text_states.len() > 200 {
                self.chord_text_states.remove(0);
            }
            // The checkpoint made by update must retain the old chord layer.
            let metadata_changed = old_chords != chords
                || old_keys != keys
                || old_readings != readings
                || old_directions != directions;
            if metadata_changed && self.drafts[self.active].body == next {
                self.drafts[self.active].checkpoint("Before moving annotations");
            }
            let changed = self.drafts[self.active]
                .update(self.title.read(cx).value().to_string(), next)
                || metadata_changed;
            self.annotation_revision = revision;
            self.drafts[self.active].chords = chords;
            self.drafts[self.active].keys = keys;
            self.drafts[self.active].poetics.readings = readings;
            self.drafts[self.active].directions = directions;
            self.dirty |= changed;
            return changed;
        }
        let changed = self.drafts[self.active].update(
            self.title.read(cx).value().to_string(),
            self.editor.read(cx).value().to_string(),
        );
        self.dirty |= changed;
        changed
    }
    fn schedule_save(&mut self, cx: &mut Context<Self>) {
        self.status = "Saving your words…".into();
        self.save_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(350))
                .await;
            _ = this.update(cx, |this, cx| {
                this.save();
                cx.notify();
            });
        }));
    }
    fn export_suno_clipboard(&mut self, cx: &mut Context<Self>) {
        self.capture(cx);
        let lyrics = transfer::suno_lyrics(&self.drafts[self.active]);
        if lyrics.trim().is_empty() {
            self.status = "There are no lyrics or section cues to copy yet".into();
        } else {
            cx.write_to_clipboard(ClipboardItem::new_string(lyrics));
            self.export_open = false;
            self.status = "Copied Suno lyrics — paste into Suno’s Lyrics field".into();
        }
        cx.notify();
    }
    fn current_library(&self) -> Library {
        let mut library = Library::new(self.drafts.clone());
        library.preferences = self.preferences.clone();
        library.collections = self.collections.clone();
        library
    }
    fn save(&mut self) -> bool {
        if !self.dirty {
            return true;
        }
        let result = self.store.save(&self.current_library());
        match result {
            Ok(()) => {
                self.dirty = false;
                self.status = "Saved on this Mac".into();
                true
            }
            Err(e) => {
                self.status = "Not saved — export a copy to keep your edits".into();
                self.notice = Some(format!("Your edits could not be saved: {e}"));
                false
            }
        }
    }
    fn clear_catalog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.active_collection = None;
        self.catalog_scope = Scope::All;
        self.catalog_tag = None;
        self.library_search
            .update(cx, |s, cx| s.set_value("", window, cx));
    }
    fn toggle_favorite(&mut self, cx: &mut Context<Self>) {
        if !self.store.can_write() {
            return;
        }
        self.capture(cx);
        self.drafts[self.active].favorite = !self.drafts[self.active].favorite;
        self.dirty = true;
        self.save();
        cx.notify();
    }
    fn toggle_archive(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.store.can_write() {
            return;
        }
        self.capture(cx);
        let archived = !self.drafts[self.active].archived;
        self.drafts[self.active].archived = archived;
        self.dirty = true;
        if !archived {
            self.clear_catalog(window, cx);
        }
        if self.save() {
            self.status = if archived {
                "Draft archived — it is safe in your Archive"
            } else {
                "Draft restored to your writing room"
            }
            .into();
        }
        cx.notify();
    }
    fn change_kind(&mut self, cx: &mut Context<Self>) {
        if !self.store.can_write() || self.drafts[self.active].archived {
            return;
        }
        self.capture(cx);
        self.drafts[self.active].checkpoint("Before changing form");
        self.drafts[self.active].kind = if self.drafts[self.active].kind == "SONG" {
            "POEM"
        } else {
            "SONG"
        }
        .into();
        self.drafts[self.active].updated_at = library::now();
        self.dirty = true;
        self.save();
        cx.notify();
    }
    fn new_draft(&mut self, kind: &str, window: &mut Window, cx: &mut Context<Self>) {
        if !self.store.can_write() {
            return;
        }
        self.welcome = false;
        self.first_run = false;
        self.capture(cx);
        let draft = if kind == "SONG" {
            Draft::new("Untitled song", "SONG", "[Verse 1]\n\n[Chorus]\n")
        } else {
            Draft::new("Untitled poem", "POEM", "")
        };
        self.drafts.push(draft);
        self.clear_catalog(window, cx);
        self.dirty = true;
        self.select(self.drafts.len() - 1, window, cx);
        self.save();
        self.title.read(cx).focus_handle(cx).focus(window);
    }
    fn checkpoint(&mut self, cx: &mut Context<Self>) {
        if self.drafts[self.active].archived || !self.store.can_write() {
            return;
        }
        self.capture(cx);
        let added = self.drafts[self.active].checkpoint("Saved version");
        self.dirty |= added;
        if self.save() {
            self.status = if added {
                "Version saved — your next idea can be different"
            } else {
                "This version is already in your history"
            }
            .into();
        }
        self.selected_version = self.drafts[self.active]
            .history
            .last()
            .map(|v| v.id.clone());
        self.history_open = true;
        self.focus = false;
        cx.notify();
    }
    fn restore_version(&mut self, version: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.drafts[self.active].archived || !self.store.can_write() {
            return;
        }
        self.capture(cx);
        match self.drafts[self.active].restore(version) {
            Ok(changed) => {
                self.dirty |= changed;
                self.load_editor(window, cx);
                if self.save() {
                    self.status = if changed {
                        "Version restored; your previous draft is kept in history"
                    } else {
                        "You are already writing this version"
                    }
                    .into();
                }
            }
            Err(e) => self.notice = Some(e.to_string()),
        }
        cx.notify();
    }
    fn load_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.assistant.cancel();
        self.assistant.open = false;
        self.performance_editor = None;
        self.replace_pending = None;
        self.inspector = None;
        if self.inspector_focus.is_focused(window) {
            self.editor.read(cx).focus_handle(cx).focus(window);
        }
        let counts = self.drafts[self.active].poetics.custom_counts.clone();
        let rhyme = self.drafts[self.active].poetics.custom_rhyme.clone();
        self.form_counts
            .update(cx, |s, c| s.set_value(counts, window, c));
        self.form_rhyme
            .update(cx, |s, c| s.set_value(rhyme, window, c));
        self.word_settings_open = false;
        if self.word_settings_focus.is_focused(window) {
            self.editor.read(cx).focus_handle(cx).focus(window);
        }
        self.scratch_view = None;
        self.pending_scratch = None;
        self.pending_chord = None;
        self.pending_rhyme = None;
        self.chord_text_states.clear();
        self.annotation_revision = 0;
        self.emacs.reset();
        self.tag_input.update(cx, |s, cx| {
            s.set_value(self.drafts[self.active].tags.join(", "), window, cx)
        });
        self.editor.update(cx, |s, cx| {
            s.set_value(self.drafts[self.active].body.clone(), window, cx)
        });
        self.title.update(cx, |s, cx| {
            s.set_value(self.drafts[self.active].title.clone(), window, cx)
        });
    }
    fn toggle_history(&mut self, cx: &mut Context<Self>) {
        self.pending_rhyme = None;
        self.history_open = !self.history_open;
        if self.history_open {
            self.preferences_open = false;
            self.tools_open = false;
            self.focus = false;
            self.selected_version = self.drafts[self.active]
                .history
                .last()
                .map(|v| v.id.clone());
        }
        cx.notify();
    }
    fn recover_backup(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.store.recover(&self.current_library()) {
            Ok(archive) => {
                self.status = "Backup recovered — ready to write".into();
                self.notice = Some(format!(
                    "Your unreadable original is preserved at {}",
                    archive.display()
                ));
                self.load_editor(window, cx);
            }
            Err(e) => self.notice = Some(format!("Recovery could not finish: {e}")),
        }
        cx.notify();
    }
    fn request_quit(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.capture(cx);
        if self.save() {
            return true;
        }
        let answer = window.prompt(
            PromptLevel::Warning,
            "Some edits have not been saved",
            Some("Keep writing to export a copy, or close without saving these edits."),
            &["Keep writing", "Close without saving"],
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            if answer.await.ok() == Some(1) {
                _ = this.update_in(cx, |this, _, cx| {
                    this.dirty = false;
                    cx.quit();
                });
            }
        })
        .detach();
        false
    }
    fn begin_import(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.io_busy || !self.store.can_write() {
            return;
        }
        self.capture(cx);
        self.io_busy = true;
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Import text, Markdown, ChordPro or Verse JSON".into()),
        });
        cx.spawn_in(window,async move |this,cx| {
            let result=paths.await;
            let paths=match result {
                Ok(Ok(Some(paths)))=>paths,
                Ok(Ok(None))=>{_ = this.update_in(cx,|this,_,cx|{this.io_busy=false;cx.notify();});return;},
                error=>{_ = this.update_in(cx,|this,_,cx|{this.io_busy=false;this.notice=Some(format!("The file picker could not open: {error:?}"));cx.notify();});return;},
            };
            let (drafts,collections,errors)=cx.background_executor().spawn(async move {
                let mut drafts=vec![];let mut collections=vec![];let mut errors=vec![];
                for path in paths {match transfer::import_bundle(&path) {Ok(mut imported)=>{drafts.append(&mut imported.drafts);collections.append(&mut imported.collections);},Err(e)=>errors.push(format!("{}: {e}",path.file_name().unwrap_or_default().to_string_lossy()))}}
                (drafts,collections,errors)
            }).await;
            _ = this.update_in(cx,|this,window,cx|{
                this.io_busy=false;
                // A disk conflict may have made the library read-only while the picker was open.
                if !this.store.can_write() {this.notice=Some("Import cancelled because the library is viewing only. Your source files are unchanged.".into());cx.notify();return;}
                let count=drafts.len();
                if count>0 || !collections.is_empty() {this.capture(cx);let index=this.drafts.len();this.drafts.extend(drafts);this.collections.extend(collections);this.clear_catalog(window,cx);this.dirty=true;if count>0 {this.select(index,window,cx);}if this.save(){this.status=format!("Imported {count} {}",if count==1 {"draft"} else {"drafts"});}}
                if !errors.is_empty() {this.notice=Some(format!("Some files were not imported:\n{}",errors.join("\n")));}
                else if count==0 {this.status="No drafts found in the selected file".into();}
                cx.notify();
            });
        }).detach();
        cx.notify();
    }
    fn begin_export(&mut self, format: ExportFormat, window: &mut Window, cx: &mut Context<Self>) {
        if self.io_busy {
            return;
        }
        self.capture(cx);
        self.io_busy = true;
        self.export_open = false;
        self.restore_popup_focus(window, cx);
        let draft = self.drafts[self.active].clone();
        let mut library = self.current_library();
        if matches!(
            format,
            ExportFormat::CollectionText | ExportFormat::CollectionMarkdown
        ) {
            library.collections = self.selected_collection().cloned().into_iter().collect();
        }
        let filename = transfer::filename(
            if matches!(
                format,
                ExportFormat::CollectionText | ExportFormat::CollectionMarkdown
            ) {
                self.selected_collection()
                    .map(|s| s.title.as_str())
                    .unwrap_or("Collection")
            } else if matches!(format, ExportFormat::Library) {
                "Verse library"
            } else {
                &draft.title
            },
            format,
        );
        let directory = std::env::var_os("HOME")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        let path = cx.prompt_for_new_path(&directory, Some(&filename));
        cx.spawn_in(window, async move |this, cx| {
            let path = match path.await {
                Ok(Ok(Some(path))) => path,
                Ok(Ok(None)) => {
                    _ = this.update_in(cx, |this, _, cx| {
                        this.io_busy = false;
                        cx.notify();
                    });
                    return;
                }
                error => {
                    _ = this.update_in(cx, |this, _, cx| {
                        this.io_busy = false;
                        this.notice = Some(format!("The save dialog could not open: {error:?}"));
                        cx.notify();
                    });
                    return;
                }
            };
            let allowed = this
                .update_in(cx, |this, _, _| !this.store.is_internal_path(&path))
                .unwrap_or(false);
            let result = if allowed {
                cx.background_executor()
                    .spawn(async move {
                        transfer::export(&path, format, &draft, &library).map(|_| path)
                    })
                    .await
            } else {
                Err(anyhow::anyhow!(
                    "Choose a different file; that path stores Verse's working library or backup"
                ))
            };
            _ = this.update_in(cx, |this, _, cx| {
                this.io_busy = false;
                match result {
                    Ok(path) => {
                        this.status = format!(
                            "Exported {}",
                            path.file_name().unwrap_or_default().to_string_lossy()
                        )
                    }
                    Err(e) => this.notice = Some(format!("Export did not finish: {e}")),
                };
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    fn select(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.capture(cx);
        self.save();
        self.active = index;
        self.chord_text_states.clear();
        self.annotation_revision = 0;
        self.load_editor(window, cx);
        self.selected_version = self.drafts[index].history.last().map(|v| v.id.clone());
        cx.notify();
    }
}
fn label(text: impl Into<SharedString>) -> Div {
    div()
        .text_xs()
        .text_color(rgb(theme::palette().muted))
        .child(text.into())
}
fn chip(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Stateful<Div> {
    div()
        .id(id)
        .px_3()
        .py_2()
        .rounded_md()
        .bg(rgb(theme::palette().raised))
        .text_sm()
        .cursor_pointer()
        .hover(|s| s.bg(rgb(theme::palette().hover)))
        .child(text.into())
}
actions!(
    verse_app,
    [
        CloseAssistant,
        OpenAssistant,
        AskAssistant,
        InspectLine,
        EditPerformance,
        QueryReplace,
        SavePerformance,
        ClosePerformance,
        CloseInspector,
        PreviousInspectorLine,
        NextInspectorLine,
        SaveCustomForm,
        CloseWordSettings,
        CloseExport,
        CloseCollection,
        SaveCollection,
        CreateScratch,
        SaveScratch,
        ReturnScratch,
        OpenScratchPicker,
        ConfirmScratch,
        CancelScratch,
        NextScratch,
        PreviousScratch,
        KeepScratch,
        QuitApp,
        SaveLibrary,
        ImportDrafts,
        ExportText,
        ExportSunoClipboard,
        ExportMarkdown,
        ExportChordPro,
        ToggleTools,
        InsertVerse,
        InsertChorus,
        InsertBridge,
        InsertPreChorus,
        InsertIntro,
        InsertOutro,
        ToggleGutter,
        ShowWelcome,
        CloseWelcome,
        NewSong,
        NewPoem,
        OpenPreferences,
        BeginRhymePicker,
        ConfirmRhymePicker,
        CancelRhymePicker,
        NextRhymeChoice,
        PreviousRhymeChoice,
        BeginChordEntry,
        ConfirmChordEntry,
        CancelChordEntry,
        NextChordChoice,
        PreviousChordChoice,
        FocusLibrary,
        FocusEditor,
        FocusWords,
        CatalogNext,
        CatalogPrevious,
        OpenCatalog,
        ExportLibrary,
        SaveVersion,
        ToggleHistory
    ]
);
fn main() {
    Application::new().with_assets(assets::Assets).run(|cx| {
        assets::register_fonts(cx);
        gpui_component::init(cx);

        emacs::bind_keys(cx);
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.set_menus(vec![
            Menu {
                name: "Verse".into(),
                items: vec![
                    MenuItem::action("Writing preferences…", OpenPreferences),
                    MenuItem::separator(),
                    MenuItem::os_submenu("Services", SystemMenuType::Services),
                    MenuItem::separator(),
                    MenuItem::action("Quit Verse", QuitApp),
                ],
            },
            Menu {
                name: "File".into(),
                items: vec![
                    MenuItem::action("New song", NewSong),
                    MenuItem::action("New poem", NewPoem),
                    MenuItem::separator(),
                    MenuItem::action("Import writing…", ImportDrafts),
                    MenuItem::separator(),
                    MenuItem::action("Export to clipboard for Suno", ExportSunoClipboard),
                    MenuItem::action("Export draft as text…", ExportText),
                    MenuItem::action("Export draft as Markdown…", ExportMarkdown),
                    MenuItem::action("Export song as ChordPro…", ExportChordPro),
                    MenuItem::action("Back up entire Verse library…", ExportLibrary),
                    MenuItem::separator(),
                    MenuItem::action("Save version", SaveVersion),
                    MenuItem::action("Show draft history", ToggleHistory),
                    MenuItem::action("Open writing tools", ToggleTools),
                    MenuItem::action("Toggle rhyme gutter", ToggleGutter),
                    MenuItem::action("Place chord at word…", BeginChordEntry),
                    MenuItem::action("Insert rhyme at cursor…", BeginRhymePicker),
                    MenuItem::action("Ask an assistant…", OpenAssistant),
                    MenuItem::action("Inspect line rhythm…", InspectLine),
                    MenuItem::action("Edit performance direction…", EditPerformance),
                    MenuItem::separator(),
                    MenuItem::action("Find a draft", FocusLibrary),
                    MenuItem::action("Go to manuscript", FocusEditor),
                    MenuItem::action("Go to word desk", FocusWords),
                ],
            },
            Menu {
                name: "Scratch".into(),
                items: vec![
                    MenuItem::action("Create from selection", CreateScratch),
                    MenuItem::action("Save scratch", SaveScratch),
                    MenuItem::action("Return to current", ReturnScratch),
                    MenuItem::action("Choose an alternative…", OpenScratchPicker),
                    MenuItem::action("Keep audition", KeepScratch),
                ],
            },
            Menu {
                name: "Structure".into(),
                items: vec![
                    MenuItem::action("Insert verse line", InsertVerse),
                    MenuItem::action("Insert chorus line", InsertChorus),
                    MenuItem::action("Insert bridge line", InsertBridge),
                    MenuItem::action("Insert pre-chorus line", InsertPreChorus),
                    MenuItem::action("Insert intro line", InsertIntro),
                    MenuItem::action("Insert outro line", InsertOutro),
                ],
            },
            Menu {
                name: "Help".into(),
                items: vec![MenuItem::action(
                    "Start here & Emacs editing keys",
                    ShowWelcome,
                )],
            },
            Menu {
                name: "Edit".into(),
                items: vec![
                    MenuItem::action("Undo", Undo),
                    MenuItem::action("Redo", Redo),
                    MenuItem::separator(),
                    MenuItem::action("Cut", Cut),
                    MenuItem::action("Copy", Copy),
                    MenuItem::action("Paste", Paste),
                    MenuItem::action("Select All", SelectAll),
                ],
            },
        ]);
        cx.bind_keys([
            KeyBinding::new("alt-%", QueryReplace, Some("Input")),
            KeyBinding::new("ctrl-;", EditPerformance, None),
            KeyBinding::new(
                "cmd-enter",
                SavePerformance,
                Some("PerformancePopup > Input"),
            ),
            KeyBinding::new("escape", ClosePerformance, Some("PerformancePopup > Input")),
            KeyBinding::new("ctrl-g", ClosePerformance, Some("PerformancePopup > Input")),
            KeyBinding::new("cmd-alt-i", InspectLine, None),
            KeyBinding::new("escape", CloseInspector, Some("LineInspector")),
            KeyBinding::new("ctrl-g", CloseInspector, Some("LineInspector")),
            KeyBinding::new("alt-up", PreviousInspectorLine, Some("LineInspector")),
            KeyBinding::new("alt-down", NextInspectorLine, Some("LineInspector")),
            KeyBinding::new("enter", SaveCustomForm, Some("CustomForm > Input")),
            KeyBinding::new("ctrl-g", CloseWordSettings, Some("WordSettings")),
            KeyBinding::new("escape", CloseCollection, Some("CollectionPopup")),
            KeyBinding::new("ctrl-g", CloseCollection, Some("CollectionPopup")),
            KeyBinding::new("cmd-enter", SaveCollection, Some("CollectionPopup")),
            KeyBinding::new("escape", CloseExport, Some("ExportPopup")),
            KeyBinding::new("ctrl-g", CloseExport, Some("ExportPopup")),
            KeyBinding::new("cmd-shift-d", CreateScratch, None),
            KeyBinding::new("cmd-s", SaveScratch, None),
            KeyBinding::new("cmd-enter", ReturnScratch, None),
            KeyBinding::new("cmd-shift-p", OpenScratchPicker, None),
            KeyBinding::new("cmd-shift-enter", KeepScratch, None),
            KeyBinding::new("enter", ConfirmScratch, Some("ScratchPicker > Input")),
            KeyBinding::new("escape", CancelScratch, Some("ScratchPicker > Input")),
            KeyBinding::new("ctrl-g", CancelScratch, Some("ScratchPicker > Input")),
            KeyBinding::new("down", NextScratch, Some("ScratchPicker > Input")),
            KeyBinding::new("up", PreviousScratch, Some("ScratchPicker > Input")),
            KeyBinding::new("tab", NextScratch, Some("ScratchPicker > Input")),
            KeyBinding::new("shift-tab", PreviousScratch, Some("ScratchPicker > Input")),
            KeyBinding::new("cmd-r", BeginRhymePicker, None),
            KeyBinding::new("enter", ConfirmRhymePicker, Some("RhymePicker > Input")),
            KeyBinding::new("escape", CancelRhymePicker, Some("RhymePicker > Input")),
            KeyBinding::new("ctrl-g", CancelRhymePicker, Some("RhymePicker > Input")),
            KeyBinding::new("down", NextRhymeChoice, Some("RhymePicker > Input")),
            KeyBinding::new("up", PreviousRhymeChoice, Some("RhymePicker > Input")),
            KeyBinding::new("tab", NextRhymeChoice, Some("RhymePicker > Input")),
            KeyBinding::new(
                "shift-tab",
                PreviousRhymeChoice,
                Some("RhymePicker > Input"),
            ),
            KeyBinding::new("down", NextChordChoice, Some("ChordEntry > Input")),
            KeyBinding::new("up", PreviousChordChoice, Some("ChordEntry > Input")),
            KeyBinding::new("tab", NextChordChoice, Some("ChordEntry > Input")),
            KeyBinding::new("shift-tab", PreviousChordChoice, Some("ChordEntry > Input")),
            KeyBinding::new("cmd-k", BeginChordEntry, None),
            KeyBinding::new("enter", ConfirmChordEntry, Some("ChordEntry > Input")),
            KeyBinding::new("escape", CancelChordEntry, Some("ChordEntry > Input")),
            KeyBinding::new("cmd-alt-j", OpenAssistant, None),
            KeyBinding::new("cmd-enter", AskAssistant, Some("AssistantTask")),
            KeyBinding::new("escape", CloseAssistant, Some("AssistantTask")),
            KeyBinding::new("ctrl-g", CloseAssistant, Some("AssistantTask")),
            KeyBinding::new("cmd-,", OpenPreferences, None),
            KeyBinding::new("cmd-l", FocusLibrary, None),
            KeyBinding::new("cmd-alt-1", FocusEditor, None),
            KeyBinding::new("cmd-alt-2", FocusWords, None),
            KeyBinding::new("down", CatalogNext, Some("CatalogSearch > Input")),
            KeyBinding::new("up", CatalogPrevious, Some("CatalogSearch > Input")),
            KeyBinding::new("enter", OpenCatalog, Some("CatalogSearch > Input")),
            KeyBinding::new("escape", FocusEditor, Some("CatalogSearch > Input")),
            KeyBinding::new("cmd-n", NewSong, None),
            KeyBinding::new("cmd-shift-n", NewPoem, None),
            KeyBinding::new("cmd-?", ShowWelcome, None),
            KeyBinding::new("escape", CloseWelcome, Some("Welcome")),
            KeyBinding::new("cmd-q", QuitApp, None),
            KeyBinding::new("cmd-o", ImportDrafts, None),
            KeyBinding::new("cmd-shift-t", ToggleTools, None),
            KeyBinding::new("cmd-shift-g", ToggleGutter, None),
            KeyBinding::new("cmd-shift-e", ExportText, None),
            KeyBinding::new("cmd-shift-s", SaveVersion, None),
            KeyBinding::new("ctrl-x ctrl-s", SaveLibrary, Some("Input")),
            KeyBinding::new("ctrl-s", Search, Some("Input")),
            KeyBinding::new("cmd-1", InsertVerse, Some("Manuscript > Input")),
            KeyBinding::new("cmd-2", InsertChorus, Some("Manuscript > Input")),
            KeyBinding::new("cmd-3", InsertBridge, Some("Manuscript > Input")),
            KeyBinding::new("cmd-4", InsertPreChorus, Some("Manuscript > Input")),
            KeyBinding::new("cmd-5", InsertIntro, Some("Manuscript > Input")),
            KeyBinding::new("cmd-6", InsertOutro, Some("Manuscript > Input")),
        ]);
        cx.open_window(
            WindowOptions {
                window_min_size: Some(size(px(1040.), px(680.))),
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1280.), px(850.)),
                    cx,
                ))),
                titlebar: Some(TitlebarOptions {
                    title: Some(
                        if cfg!(feature = "assistant-experiment") {
                            "Verse Assistant Test"
                        } else {
                            "Verse — a home for your words"
                        }
                        .into(),
                    ),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |w, cx| {
                let view = cx.new(|cx| Verse::new(w, cx));
                let weak = view.downgrade();
                w.on_window_should_close(cx, move |window, cx| {
                    weak.update(cx, |this, cx| this.request_quit(window, cx))
                        .unwrap_or(true)
                });
                let weak = view.downgrade();
                let handle = w.window_handle();
                cx.on_action(move |_: &QuitApp, cx| {
                    let weak = weak.clone();
                    // Keyboard actions can arrive while the window is borrowed for dispatch.
                    cx.defer(move |cx| {
                        _ = handle.update(cx, |_, window, cx| {
                            _ = weak.update(cx, |this, cx| {
                                if this.request_quit(window, cx) {
                                    cx.quit();
                                }
                            });
                        });
                    });
                });
                cx.new(|cx| Root::new(view, w, cx))
            },
        )
        .expect("open Verse window");
        cx.activate(true);
    });
}
