//! Keyboard routes preserve manuscript editing bindings and filtered library order.
use super::*;

impl Verse {
    pub(super) fn catalog_indices(&self, cx: &App) -> Vec<usize> {
        self.collection_indices(catalog::visible(
            &self.drafts,
            self.catalog_scope,
            &self.library_search.read(cx).value(),
            self.catalog_tag.as_deref(),
            self.catalog_sort,
        ))
    }
    pub(super) fn catalog_candidate_index(&self, visible: &[usize]) -> Option<usize> {
        self.catalog_candidate
            .as_ref()
            .and_then(|id| visible.iter().copied().find(|&i| self.drafts[i].id == *id))
            .or_else(|| visible.first().copied())
    }
    pub(super) fn focus_library(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.pending_chord = None;
        self.pending_rhyme = None;
        if self.welcome {
            self.close_welcome(window, cx);
        }
        self.focus = false;
        let visible = self.catalog_indices(cx);
        let selected = visible
            .iter()
            .copied()
            .find(|&i| i == self.active)
            .or_else(|| visible.first().copied());
        self.catalog_candidate = selected.map(|i| self.drafts[i].id.clone());
        if let Some(i) = selected.and_then(|i| visible.iter().position(|&v| v == i)) {
            self.catalog_scroll.scroll_to_item(i);
        }
        self.library_search.read(cx).focus_handle(cx).focus(window);
        cx.notify();
    }
    pub(super) fn step_catalog(&mut self, direction: isize, cx: &mut Context<Self>) {
        let visible = self.catalog_indices(cx);
        let current = self.catalog_candidate_index(&visible);
        if let Some(i) = catalog::step(&visible, current, direction) {
            self.catalog_candidate = Some(self.drafts[i].id.clone());
            self.catalog_scroll
                .scroll_to_item(visible.iter().position(|&v| v == i).unwrap());
        }
        cx.notify();
    }
    pub(super) fn open_catalog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let visible = self.catalog_indices(cx);
        if let Some(i) = self.catalog_candidate_index(&visible) {
            self.select(i, window, cx);
            self.editor.read(cx).focus_handle(cx).focus(window);
        } else {
            self.status = "No matching drafts — change the search or clear your filters".into();
        }
        cx.notify();
    }
    pub(super) fn focus_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.performance_editor = None;
        self.inspector = None;
        self.return_scratch(window, cx);
        self.pending_chord = None;
        self.pending_rhyme = None;
        if self.welcome {
            self.close_welcome(window, cx);
        }
        self.editor.read(cx).focus_handle(cx).focus(window);
        cx.notify();
    }
    pub(super) fn focus_words(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.pending_chord = None;
        self.pending_rhyme = None;
        if self.welcome {
            self.close_welcome(window, cx);
        }
        self.focus = false;
        self.preferences_open = false;
        self.tools_open = false;
        self.history_open = false;
        self.query.read(cx).focus_handle(cx).focus(window);
        cx.notify();
    }
}
