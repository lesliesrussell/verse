//! Rosewood colors shared by app chrome and native components.
use super::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Appearance {
    #[default]
    Dark,
    Light,
    System,
}
#[derive(Clone, Copy)]
pub struct Palette {
    pub background: u32,
    pub recessed: u32,
    pub surface: u32,
    pub raised: u32,
    pub hover: u32,
    pub border: u32,
    pub text: u32,
    pub secondary: u32,
    pub muted: u32,
    pub accent: u32,
    pub focus: u32,
    pub selection: u32,
    pub success: u32,
    pub warning: u32,
    pub error: u32,
    pub info: u32,
}
pub const DARK: Palette = Palette {
    background: 0x201A19,
    recessed: 0x1B1615,
    surface: 0x292120,
    raised: 0x342927,
    hover: 0x40312E,
    border: 0x57413C,
    text: 0xEAD8CF,
    secondary: 0xC0A69B,
    muted: 0xA58B80,
    accent: 0xD99A8B,
    focus: 0xEDB4A1,
    selection: 0x593C36,
    success: 0xB7BE8A,
    warning: 0xDDB476,
    error: 0xEE9386,
    info: 0xCDAF98,
};
pub const LIGHT: Palette = Palette {
    background: 0xF4EAE6,
    recessed: 0xEADDD7,
    surface: 0xFAF2ED,
    raised: 0xFFF8F3,
    hover: 0xE4D2CA,
    border: 0xCDB4AA,
    text: 0x392824,
    secondary: 0x6D5148,
    muted: 0x816258,
    accent: 0x934C40,
    focus: 0x7D392F,
    selection: 0xE4C5BA,
    success: 0x596331,
    warning: 0x805B24,
    error: 0xA1332D,
    info: 0x795746,
};
// UI styling helpers without a Context use the current UI-thread palette.
thread_local! { static CURRENT: std::cell::Cell<Palette> = const { std::cell::Cell::new(DARK) }; }
pub fn palette() -> Palette {
    CURRENT.with(|p| p.get())
}
pub fn tint(color: u32, alpha: u32) -> u32 {
    (color << 8) | alpha
}
pub fn apply(appearance: Appearance, w: &mut Window, c: &mut App) {
    let mode = match appearance {
        Appearance::Dark => ThemeMode::Dark,
        Appearance::Light => ThemeMode::Light,
        Appearance::System => w.appearance().into(),
    };
    let p = if mode.is_dark() { DARK } else { LIGHT };
    CURRENT.with(|v| v.set(p));
    Theme::change(mode, None, c);
    gpui_component::floating::set_palette(gpui_component::floating::Palette {
        background: tint(p.raised, 0xf2),
        border: tint(p.border, 0xdd),
        foreground: p.text,
        selected: tint(p.selection, 0xff),
        hover: tint(p.hover, 0xff),
    });
    let t = &mut Theme::global_mut(c).colors;
    t.background = rgb(p.background).into();
    t.foreground = rgb(p.text).into();
    t.border = rgb(p.border).into();
    t.input = rgb(p.border).into();
    t.caret = rgb(p.focus).into();
    t.muted = rgb(p.hover).into();
    t.muted_foreground = rgb(p.muted).into();
    t.primary = rgb(p.accent).into();
    t.primary_hover = rgb(p.focus).into();
    t.primary_active = rgb(p.focus).into();
    t.primary_foreground = rgb(p.background).into();
    t.secondary = rgb(p.raised).into();
    t.secondary_hover = rgb(p.hover).into();
    t.secondary_active = rgb(p.selection).into();
    t.secondary_foreground = rgb(p.secondary).into();
    t.selection = rgb(p.selection).into();
    t.ring = rgb(p.focus).into();
    t.sidebar = rgb(p.recessed).into();
    t.sidebar_foreground = rgb(p.text).into();
    t.sidebar_border = rgb(p.border).into();
    t.sidebar_accent = rgb(p.selection).into();
    t.sidebar_accent_foreground = rgb(p.text).into();
    t.list = rgb(p.raised).into();
    t.list_head = rgb(p.raised).into();
    t.list_even = rgb(p.surface).into();
    t.scrollbar = rgb(p.recessed).into();
    t.scrollbar_thumb = rgb(p.border).into();
    t.scrollbar_thumb_hover = rgb(p.muted).into();
    t.slider_bar = rgb(p.accent).into();
    t.slider_thumb = rgb(p.focus).into();
    t.title_bar = rgb(p.recessed).into();
    t.title_bar_border = rgb(p.border).into();
    t.link = rgb(p.accent).into();
    t.link_hover = rgb(p.focus).into();
    t.link_active = rgb(p.focus).into();
    t.success = rgb(p.surface).into();
    t.success_foreground = rgb(p.success).into();
    t.warning = rgb(p.surface).into();
    t.warning_foreground = rgb(p.warning).into();
    t.danger = rgb(p.surface).into();
    t.danger_foreground = rgb(p.error).into();
    t.info = rgb(p.surface).into();
    t.info_foreground = rgb(p.info).into();
    gpui_component::floating::install(c);
    w.refresh();
}
