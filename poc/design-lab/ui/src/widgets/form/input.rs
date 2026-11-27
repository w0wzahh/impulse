use gpui_kit::{
    App, Entity, TextTransform,
    component::input::{Input, InputState},
    prelude::*,
};

use crate::{Text, tokens};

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
