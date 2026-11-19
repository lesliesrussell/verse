//! Small embedded monochrome icon set for native component controls.
use gpui::{AssetSource, SharedString};
use std::borrow::Cow;
pub struct Assets;
const ICONS: &[(&str, &[u8])] = &[
    (
        "icons/help-circle.svg",
        include_bytes!("../assets/icons/help-circle.svg"),
    ),
    (
        "icons/writing-tools.svg",
        include_bytes!("../assets/icons/writing-tools.svg"),
    ),
    (
        "icons/export.svg",
        include_bytes!("../assets/icons/export.svg"),
    ),
    (
        "icons/focus-enter.svg",
        include_bytes!("../assets/icons/focus-enter.svg"),
    ),
    (
        "icons/focus-exit.svg",
        include_bytes!("../assets/icons/focus-exit.svg"),
    ),
    (
        "icons/settings.svg",
        include_bytes!("../assets/icons/settings.svg"),
    ),
    (
        "icons/music-note.svg",
        include_bytes!("../assets/icons/music-note.svg"),
    ),
    (
        "icons/quill.svg",
        include_bytes!("../assets/icons/quill.svg"),
    ),
    (
        "icons/search.svg",
        include_bytes!("../assets/icons/search.svg"),
    ),
    (
        "icons/inbox.svg",
        include_bytes!("../assets/icons/inbox.svg"),
    ),
    (
        "icons/close.svg",
        include_bytes!("../assets/icons/close.svg"),
    ),
    (
        "icons/chevron-left.svg",
        include_bytes!("../assets/icons/chevron-left.svg"),
    ),
    (
        "icons/chevron-right.svg",
        include_bytes!("../assets/icons/chevron-right.svg"),
    ),
    (
        "icons/chevron-up.svg",
        include_bytes!("../assets/icons/chevron-up.svg"),
    ),
    (
        "icons/chevron-down.svg",
        include_bytes!("../assets/icons/chevron-down.svg"),
    ),
    (
        "icons/case-sensitive.svg",
        include_bytes!("../assets/icons/case-sensitive.svg"),
    ),
    (
        "icons/replace.svg",
        include_bytes!("../assets/icons/replace.svg"),
    ),
    (
        "icons/check.svg",
        include_bytes!("../assets/icons/check.svg"),
    ),
];
impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        Ok(ICONS
            .iter()
            .find(|(name, _)| *name == path)
            .map(|(_, data)| Cow::Borrowed(*data)))
    }
    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(ICONS
            .iter()
            .filter(|(name, _)| name.starts_with(path))
            .map(|(name, _)| SharedString::from(*name))
            .collect())
    }
}

/// Embedded so the manuscript default is identical on every installation.
pub fn register_fonts(cx: &gpui::App) {
    cx.text_system()
        .add_fonts(vec![
            Cow::Borrowed(include_bytes!("../assets/fonts/CourierPrime-Regular.ttf")),
            Cow::Borrowed(include_bytes!("../assets/fonts/CourierPrime-Italic.ttf")),
        ])
        .expect("the bundled Courier Prime font must load");
}
