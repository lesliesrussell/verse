//! Shared floating chrome. The host sets its palette with the application theme.
use gpui::{Div, InteractiveElement as _, Styled as _, div, px, rgb, rgba};
#[derive(Clone, Copy)]
pub struct Palette { pub background:u32,pub border:u32,pub foreground:u32,pub selected:u32,pub hover:u32 }
thread_local! {static PALETTE: std::cell::Cell<Palette> = const {std::cell::Cell::new(Palette {
    background:0x342927f2,border:0x57413cdd,foreground:0xead8cf,selected:0x593c36ff,hover:0x40312eff,
})};}
pub fn set_palette(value:Palette) {PALETTE.with(|p|p.set(value));}
pub fn background()->u32 {PALETTE.with(|p|p.get().background)}
pub fn border()->u32 {PALETTE.with(|p|p.get().border)}
pub fn foreground()->u32 {PALETTE.with(|p|p.get().foreground)}
pub fn selected()->u32 {PALETTE.with(|p|p.get().selected)}
pub fn hover()->u32 {PALETTE.with(|p|p.get().hover)}
pub const RADIUS: f32 = 12.;
pub fn surface() -> Div {
    div().bg(rgba(background())).border_1().border_color(rgba(border()))
        .rounded(px(RADIUS)).text_sm().text_color(rgb(foreground())).occlude()
}
pub fn install(cx: &mut gpui::App) {
    let theme = crate::Theme::global_mut(cx);
    theme.colors.popover = rgba(background()).into();
    theme.colors.popover_foreground = rgb(foreground()).into();
    theme.colors.accent = rgba(selected()).into();
    theme.colors.accent_foreground = rgb(foreground()).into();
    theme.colors.list_active = rgba(selected()).into();
    theme.colors.list_hover = rgba(hover()).into();
    theme.colors.list_active_border = rgba(border()).into();
}
