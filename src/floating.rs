//! Transient UI: shared surface, quiet controls, caret or trigger anchoring.
use super::*;
pub(super) use gpui_component::floating::{hover, selected, surface};
pub(super) fn at(position: Point<Pixels>, content: impl IntoElement) -> AnyElement {
    deferred(
        anchored()
            .position(position)
            .anchor(Corner::TopLeft)
            .snap_to_window_with_margin(px(12.))
            .child(content),
    )
    .into_any_element()
}
pub(super) fn chip(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Stateful<Div> {
    div()
        .id(id)
        .px_2()
        .py_1()
        .rounded_md()
        .text_sm()
        .cursor_pointer()
        .hover(|s| s.bg(rgba(hover())))
        .child(text.into())
}
pub(super) fn query(input: &Entity<InputState>) -> Input {
    use gpui_component::Sizable as _;
    Input::new(input)
        .appearance(false)
        .focus_bordered(false)
        .small()
        .h(px(30.))
        .prefix(gpui_component::Icon::new(gpui_component::IconName::Search).size(px(13.)))
}
impl Verse {
    pub(super) fn restore_popup_focus(&self, window: &mut Window, cx: &App) {
        if matches!(
            self.scratch_view,
            Some(scratch_ui::ScratchView::Edit { .. })
        ) {
            self.scratch_editor.read(cx).focus_handle(cx).focus(window);
        } else if self.welcome || self.scratch_view.is_some() {
            self.home_focus.focus(window);
        } else {
            self.editor.read(cx).focus_handle(cx).focus(window);
        }
    }
    pub(super) fn close_export(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.export_open = false;
        self.restore_popup_focus(window, cx);
        cx.notify();
    }
    pub(super) fn toggle_export(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.export_open {
            self.close_export(window, cx);
            return;
        }
        self.pending_chord = None;
        self.pending_rhyme = None;
        self.pending_scratch = None;
        self.export_open = true;
        self.home_focus.focus(window);
        cx.notify();
    }
    pub(super) fn popup_anchor(&self, offset: usize, cx: &App) -> Point<Pixels> {
        let editor = if matches!(
            self.scratch_view,
            Some(scratch_ui::ScratchView::Edit { .. })
        ) {
            &self.scratch_editor
        } else {
            &self.editor
        };
        let offset = if matches!(
            self.scratch_view,
            Some(scratch_ui::ScratchView::Edit { .. })
        ) {
            editor.read(cx).cursor()
        } else {
            offset
        };
        editor
            .read(cx)
            .overlay_position(offset)
            .map(|(position, height)| position + point(px(8.), height * 0.65 - px(2.)))
            .unwrap_or(point(px(320.), px(180.)))
    }
}
