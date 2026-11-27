use gpui_kit::{App, Div, Entity, SharedString, TextAlign, base::NumberInput, component::input::InputState, prelude::*, px};

use super::input;
use crate::{
    Radius, Text, tokens,
    widgets::{Size, button::glyph, icon, surface::frame},
};

const GLYPH: f32 = 12.;
const WIDTH: f32 = 120.;

/// A number field over `state`, `-` and `+` at its sides, named `name`, 120 px wide unless the caller sizes it. The state is the caller's,
/// as a text field's is: `InputState::new(..).step(1.).min(0.).max(100.)`, `default_value` for the first. Up and Down
/// step it, the keys it takes are digits, and it clamps to its range on a step and on blur; its text is the value, and
/// a `Change` event says when it moved. The buttons take no focus: the field keeps it.
pub fn number_input(state: &Entity<InputState>, name: impl Into<SharedString>, cx: &App) -> Div {
    let t = tokens(cx);
    let c = t.color;
    let sizing = t.character.controls[Size::Md as usize];
    // The buttons sit inside the frame's border, so their outer corners are a pixel tighter.
    let inside = (t.radius(Radius::Base) - px(1.)).max(px(0.));
    let side = move |button: gpui_kit::base::Button, label: &'static str, path: &'static str| {
        button
            .accessibility_label(label)
            .flex()
            .items_center()
            .justify_center()
            .w(px(sizing.height))
            .h_full()
            .hover(move |style| style.bg(c.hover))
            .child(icon(path, GLYPH, c.text_2))
    };
    frame(cx).w(px(WIDTH)).h(px(sizing.height)).child(
        NumberInput::new(state)
            .size_full()
            .accessibility_label(name)
            .decrement_button(move |button| side(button, "Decrease", glyph::MINUS).rounded_l(inside))
            .input(input(state, Text::Field, cx).h_full().text_align(TextAlign::Center))
            .increment_button(move |button| side(button, "Increase", glyph::PLUS).rounded_r(inside)),
    )
}
