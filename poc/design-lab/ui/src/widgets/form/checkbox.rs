use gpui_kit::{App, Div, ElementId, Role as Aria, SharedString, Stateful, Toggled, div, prelude::*, px};

use crate::{
    Radius, tokens,
    widgets::{button::glyph, control::control, icon},
};

const SIDE: f32 = 16.;
const GLYPH: f32 = 12.;

/// A checkbox's state; `Mixed` is a select-all over some of its items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    Off,
    On,
    Mixed,
}

impl From<bool> for Check {
    fn from(on: bool) -> Self {
        if on { Self::On } else { Self::Off }
    }
}

/// A checkbox named `name`; the caller adds `on_press`.
pub fn checkbox(id: impl Into<ElementId>, name: impl Into<SharedString>, check: impl Into<Check>, cx: &App) -> Stateful<Div> {
    let check = check.into();
    let t = tokens(cx);
    let c = t.color;
    let (mark, toggled) = match check {
        Check::Off => (None, Toggled::False),
        Check::On => (Some(glyph::CHECK), Toggled::True),
        Check::Mixed => (Some(glyph::MINUS), Toggled::Mixed),
    };
    let face = div()
        .id(id)
        .size(px(SIDE))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(t.radius(Radius::Sm))
        .border_1()
        .cursor_pointer()
        .aria_toggled(toggled)
        .map(|face| match mark {
            Some(path) => face.bg(c.accent.base).border_color(c.accent.base).child(icon(path, GLYPH, c.accent.fg)),
            None => face.border_color(c.stroke_2).hover(move |style| style.bg(c.hover)),
        });
    control(face, Aria::CheckBox, name, cx)
}
