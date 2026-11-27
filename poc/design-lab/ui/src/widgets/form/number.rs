use gpui_kit::{
    App, Entity, IntoElement, Pixels, RenderOnce, SharedString, TextAlign, Window,
    base::{Button, NumberInput as Stepper},
    component::input::InputState,
    prelude::*,
    px,
};
use gpui_kit::{StyleRefinement, base::StyledExt};

use super::input;
use crate::{
    Radius, Text, tokens,
    widgets::{Size, button::glyph, icon, surface::frame},
};

const GLYPH: f32 = 12.;
const WIDTH: f32 = 120.;

/// A number field over `state`, `-` and `+` at its sides, named `name`, 120 px wide unless `width` says. The state is
/// the caller's, as a text field's is: `InputState::new(..).step(1.).min(0.).max(100.)`, `default_value` for the first.
/// Up and Down step it, the keys it takes are digits, and it clamps to its range on a step and on blur; its text is the
/// value, and a `Change` event says when it moved. The buttons take no focus: the field keeps it.
#[derive(IntoElement)]
pub struct NumberInput {
    state: Entity<InputState>,
    name: SharedString,
    glyphs: (&'static str, &'static str),
    width: Pixels,
    style: StyleRefinement,
}

pub fn number_input(state: &Entity<InputState>, name: impl Into<SharedString>) -> NumberInput {
    NumberInput {
        state: state.clone(),
        name: name.into(),
        glyphs: (glyph::MINUS, glyph::PLUS),
        width: px(WIDTH),
        style: StyleRefinement::default(),
    }
}

impl NumberInput {
    /// The svgs of `-` and `+`, paths in the app's assets, over the stock minus and plus.
    pub fn glyphs(mut self, minus: &'static str, plus: &'static str) -> Self {
        self.glyphs = (minus, plus);
        self
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }
}

impl Styled for NumberInput {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NumberInput {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { state, name, glyphs, width, style } = self;
        let t = tokens(cx);
        let c = t.color;
        let sizing = t.character.controls[Size::Md as usize];
        // The buttons sit inside the frame's border, so their outer corners are a pixel tighter.
        let inside = (t.radius(Radius::Base) - px(1.)).max(px(0.));
        let side = move |button: Button, label: &'static str, path: &'static str| {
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
        frame(cx).w(width).h(px(sizing.height)).refine_style(&style).child(
            Stepper::new(&state)
                .size_full()
                .accessibility_label(name)
                .decrement_button(move |button| side(button, "Decrease", glyphs.0).rounded_l(inside))
                .input(input(&state, Text::Field, cx).h_full().text_align(TextAlign::Center))
                .increment_button(move |button| side(button, "Increase", glyphs.1).rounded_r(inside)),
        )
    }
}
