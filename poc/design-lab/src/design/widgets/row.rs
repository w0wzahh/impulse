use gpui_kit::{
    App, Div, ElementId, Entity, FontWeight, Hsla, Role as Aria, SharedString, Stateful, Svg, TextTransform,
    component::input::{Input, InputState},
    div,
    prelude::*,
    px, svg,
};

use super::{control::control, text::styled};
use crate::design::{Radius, Text, tokens};

/// An svg at `path` in the app's assets, in `color`: an icon takes no color from its parent.
pub fn icon(path: &'static str, size: f32, color: impl Into<Hsla>) -> Svg {
    svg().path(path).size(px(size)).flex_none().text_color(color)
}

/// A `side` px square around `glyph`, which lights on hover; `name` says what it does. The caller adds `on_press`.
pub fn icon_button(id: impl Into<ElementId>, name: impl Into<SharedString>, glyph: Svg, side: f32, cx: &App) -> Stateful<Div> {
    const GROUP: &str = "icon-button";
    let t = tokens(cx);
    let (hover, lit) = (t.color.hover, t.color.text_1);
    let square = div()
        .id(id)
        .group(GROUP)
        .size(px(side))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(t.radius(Radius::Sm))
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .child(glyph.group_hover(GROUP, move |style| style.text_color(lit)));
    control(square, Aria::Button, name, cx)
}

/// A row's look: washed while `selected`, else lit on hover. Its collection gives it a role (`control`) and decides
/// whether it is a tab stop.
pub fn list_row(id: impl Into<ElementId>, selected: bool, cx: &App) -> Stateful<Div> {
    let t = tokens(cx);
    let c = t.color;
    // A filled pick marks the row itself and takes a grey wash; a soft one takes the accent's.
    let wash = if t.character.solid_pick { c.selected } else { c.accent.soft };
    div().id(id).flex().items_center().rounded(t.radius(Radius::Base)).cursor_pointer().map(|row| match selected {
        true => row.bg(wash),
        false => row.hover(move |style| style.bg(c.hover)),
    })
}

/// A key or a chord: shrinks with its row, its text cut.
pub fn keycap(id: impl Into<ElementId>, text: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    let t = tokens(cx);
    styled(div(), Text::Tag, t)
        .id(id)
        .min_w_0()
        .px(px(6.))
        .py(px(3.))
        .font_weight(FontWeight::MEDIUM)
        .rounded(t.radius(Radius::Sm))
        .border_1()
        .border_color(t.color.stroke_2)
        .bg(t.color.hover)
        .text_color(t.color.text_2)
        .truncate()
        .child(text.into())
}

/// A text field without a face, for a `well`: the role's family and size, never its case or tracking, which the
/// caret would not follow.
pub fn input(state: &Entity<InputState>, role: Text, cx: &App) -> Input {
    let t = tokens(cx);
    let face = t.character.of_text(role);
    Input::new(state)
        .appearance(false)
        .px_0()
        .font_family(t.family(face).clone())
        .text_size(t.text(face.size))
        .letter_spacing(0.)
        .text_transform(TextTransform::None)
}
