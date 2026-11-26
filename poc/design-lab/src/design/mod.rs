//! The design engine: `Knobs` in, `Tokens` out, widgets that read only the tokens.

pub mod color;
pub mod knobs;
mod style;
mod tokens;
pub mod widgets;

use gpui_kit::{
    App, Global,
    component::{Theme, ThemeMode},
};

pub use knobs::Knobs;
pub use style::Text;
pub use tokens::{Face, Pattern, Radius, Role, Tokens};

struct Current(Tokens);

impl Global for Current {}

pub fn tokens(cx: &App) -> &Tokens {
    &cx.global::<Current>().0
}

/// Resolves the knobs once and repaints every window; widgets read the result.
pub fn set(cx: &mut App, knobs: Knobs) {
    if cx.try_global::<Current>().is_some_and(|theme| theme.0.knobs == knobs) {
        return;
    }
    let tokens = tokens::resolve(knobs);
    stock(&tokens, cx);
    cx.set_global(Current(tokens));
    cx.refresh_windows();
}

/// gpui-component's theme, which its inputs and scrollbars read, from the tokens.
fn stock(t: &Tokens, cx: &mut App) {
    let c = &t.color;
    let mode = if t.knobs.mode == knobs::Mode::Dark { ThemeMode::Dark } else { ThemeMode::Light };
    if Theme::global(cx).mode != mode {
        Theme::change(mode, None, cx);
    }
    let theme = Theme::global_mut(cx);
    theme.font_family = t.font().clone();
    theme.mono_font_family = t.mono().clone();
    theme.radius = t.radius(Radius::Base);
    theme.foreground = c.text_1;
    theme.muted_foreground = c.text_3;
    theme.caret = c.text_1;
    theme.selection = c.accent.soft;
    theme.border = c.stroke_2;
    theme.input = c.stroke_2;
    theme.ring = c.accent.edge;
    theme.popover = t.stage.base;
    theme.popover_foreground = c.text_1;
    theme.scrollbar_thumb = c.stroke_3;
    theme.scrollbar_thumb_hover = c.text_4;
}
