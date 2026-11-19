//! Collection shelves and their compact floating editor.
use super::*;
impl Verse {
    pub(super) fn selected_collection(&self) -> Option<&collections::Collection> {
        self.active_collection
            .as_ref()
            .and_then(|id| self.collections.iter().find(|s| &s.id == id))
    }
    pub(super) fn collection_indices(&self, mut visible: Vec<usize>) -> Vec<usize> {
        if let Some(shelf) = self.selected_collection() {
            visible.retain(|&i| shelf.drafts.contains(&self.drafts[i].id));
            visible.sort_by_key(|&i| {
                shelf
                    .drafts
                    .iter()
                    .position(|id| *id == self.drafts[i].id)
                    .unwrap()
            });
        }
        visible
    }
    pub(super) fn open_collection(
        &mut self,
        id: Option<String>,
        w: &mut Window,
        c: &mut Context<Self>,
    ) {
        self.capture(c);
        let shelf = id
            .as_ref()
            .and_then(|id| self.collections.iter().find(|s| s.id == *id));
        let name = shelf.map(|s| s.title.clone()).unwrap_or_default();
        let description = shelf.map(|s| s.description.clone()).unwrap_or_default();
        self.collection_name
            .update(c, |s, c| s.set_value(name, w, c));
        self.collection_description
            .update(c, |s, c| s.set_value(description, w, c));
        self.collection_edit = Some(id.unwrap_or_default());
        self.tools_open = false;
        self.history_open = false;
        self.preferences_open = false;
        self.welcome = false;
        self.focus = false;
        self.inspector = None;
        self.pending_chord = None;
        self.pending_rhyme = None;
        self.pending_scratch = None;
        self.export_open = false;
        self.word_settings_open = false;
        self.collection_name.read(c).focus_handle(c).focus(w);
        c.notify();
    }
    pub(super) fn close_collection(&mut self, w: &mut Window, c: &mut Context<Self>) {
        self.collection_edit = None;
        self.restore_popup_focus(w, c);
        c.notify();
    }
    pub(super) fn save_collection(&mut self, w: &mut Window, c: &mut Context<Self>) {
        if !self.store.can_write() {
            return;
        }
        let Some(id) = self.collection_edit.clone() else {
            return;
        };
        let title = self.collection_name.read(c).value().trim().to_owned();
        if title.is_empty() {
            self.notice = Some("Give your collection a name first.".into());
            c.notify();
            return;
        }
        let description = self.collection_description.read(c).value().to_string();
        if let Some(s) = self.collections.iter_mut().find(|s| s.id == id) {
            s.title = title;
            s.description = description;
        } else {
            let mut s = collections::Collection::new(&title);
            s.description = description;
            self.active_collection = Some(s.id.clone());
            self.collections.push(s);
        }
        self.capture(c);
        self.dirty = true;
        self.save();
        self.close_collection(w, c);
    }
    fn change_membership(&mut self, id: String, delta: Option<isize>, c: &mut Context<Self>) {
        if !self.store.can_write() {
            return;
        }
        let Some(s) = self
            .collection_edit
            .as_ref()
            .and_then(|id| self.collections.iter_mut().find(|s| &s.id == id))
        else {
            return;
        };
        if let Some(delta) = delta {
            s.move_draft(&id, delta);
        } else {
            s.toggle(&id);
        }
        self.capture(c);
        self.dirty = true;
        self.save();
        c.notify();
    }
    pub(super) fn collection_shelves(&self, c: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(label("COLLECTIONS"))
                    .when(self.store.can_write(), |d| {
                        d.child(
                            floating::chip("new-collection", "+")
                                .on_click(c.listener(|t, _, w, c| t.open_collection(None, w, c))),
                        )
                    }),
            )
            .child(
                div()
                    .id("collection-shelves")
                    .max_h(px(150.))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .children(self.collections.iter().enumerate().map(|(i, s)| {
                        let id = s.id.clone();
                        let edit = id.clone();
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .min_w_0()
                            .child(
                                div()
                                    .id(("shelf", i))
                                    .flex_1()
                                    .min_w_0()
                                    .px_2()
                                    .py_1()
                                    .rounded_md()
                                    .text_sm()
                                    .truncate()
                                    .cursor_pointer()
                                    .bg(if self.active_collection.as_ref() == Some(&id) {
                                        rgba(floating::selected())
                                    } else {
                                        rgba(0x00000000)
                                    })
                                    .hover(|d| d.bg(rgba(floating::hover())))
                                    .child(format!("{} · {}", s.title, s.drafts.len()))
                                    .on_click(c.listener(move |t, _, w, c| {
                                        t.clear_catalog(w, c);
                                        t.active_collection = Some(id.clone());
                                        c.notify();
                                    })),
                            )
                            .child(floating::chip(("edit-shelf", i), "…").on_click(c.listener(
                                move |t, _, w, c| t.open_collection(Some(edit.clone()), w, c),
                            )))
                    })),
            )
    }
    pub(super) fn collection_popup(&self, c: &mut Context<Self>) -> Div {
        let id = self.collection_edit.as_deref().unwrap_or("");
        let shelf = self.collections.iter().find(|s| s.id == id);
        let writable = self.store.can_write();
        let mut rows: Vec<_> = shelf
            .map(|s| {
                s.drafts
                    .iter()
                    .filter_map(|id| self.drafts.iter().position(|d| d.id == *id))
                    .collect()
            })
            .unwrap_or_default();
        rows.extend(
            (0..self.drafts.len())
                .filter(|&i| !shelf.is_some_and(|s| s.drafts.contains(&self.drafts[i].id))),
        );
        div().absolute().inset_0().occlude()
            .on_mouse_down(MouseButton::Left,c.listener(|t,_,w,c|t.close_collection(w,c)))
            .child(floating::at(point(px(245.),px(90.)), floating::surface().id("collection-popup").key_context("CollectionPopup").track_focus(&self.collection_focus)
                .w(px(420.)).max_h(px(650.)).p_4().flex().flex_col().gap_3()
                .on_mouse_down(MouseButton::Left,|_,_,c|c.stop_propagation())
                .child(div().flex().justify_between().child(label(if shelf.is_some(){"YOUR COLLECTION"}else{"A NEW SHELF"}))
                    .child(floating::chip("close-collection","×").on_click(c.listener(|t,_,w,c|t.close_collection(w,c)))))
                .child(Input::new(&self.collection_name).appearance(false).disabled(!writable))
                .child(div().h(px(70.)).child(Input::new(&self.collection_description).appearance(false).disabled(!writable)))
                .when(writable,|d|d.child(floating::chip("save-collection","Save collection · ⌘↵").on_click(c.listener(|t,_,w,c|t.save_collection(w,c)))))
                .when(shelf.is_none(),|d|d.child(label("Save your shelf, then add writing and arrange its order.")))
                .when_some(shelf,|d,shelf|d
                    .child(label("PIECES · ↑ ↓ arrange · − removes from this shelf only"))
                    .child(div().id("collection-members").max_h(px(300.)).overflow_y_scroll().flex().flex_col().gap_1()
                        .children(rows.into_iter().map(|i|{
                            let draft=&self.drafts[i];let member=shelf.drafts.contains(&draft.id);
                            let toggle=draft.id.clone();let up=toggle.clone();let down=toggle.clone();
                            div().flex().items_center().gap_1().child(div().flex_1().min_w_0().truncate().text_sm().child(format!("{} {}{}",if draft.kind=="SONG"{"♫"}else{"✎"},draft.title,if draft.archived{" (archived)"}else{""})))
                                .when(writable,|d|d
                                    .when(member,|d|d.child(floating::chip(("shelf-up",i),"↑").on_click(c.listener(move|t,_,_,c|t.change_membership(up.clone(),Some(-1),c))))
                                        .child(floating::chip(("shelf-down",i),"↓").on_click(c.listener(move|t,_,_,c|t.change_membership(down.clone(),Some(1),c)))))
                                    .child(floating::chip(("shelf-toggle",i),if member{"−"}else{"+"}).on_click(c.listener(move|t,_,_,c|t.change_membership(toggle.clone(),None,c)))))
                        }))))
                .when(shelf.is_some(),|d|d.child(label("Changes to pieces and order save immediately. Names and descriptions use Save.")))))
    }
}
