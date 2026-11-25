//! The design engine: `Knobs` in, `Tokens` out, widgets that read only the tokens.

pub mod color;
pub mod knobs;
mod tokens;
pub mod widgets;

use gpui_kit::{App, Global};

pub use knobs::Knobs;
pub use tokens::{Face, Pattern, Radius, Role, Tokens};

struct Theme(Tokens);

impl Global for Theme {}

pub fn tokens(cx: &App) -> &Tokens {
    &cx.global::<Theme>().0
}

/// Resolves the knobs once and repaints every window; widgets read the result.
pub fn set(cx: &mut App, knobs: Knobs) {
    if cx.try_global::<Theme>().is_some_and(|theme| theme.0.knobs == knobs) {
        return;
    }
    cx.set_global(Theme(tokens::resolve(knobs)));
    cx.refresh_windows();
}
