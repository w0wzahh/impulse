use gpui_kit::{
    App, Div, Entity, SharedString, TextTransform,
    component::input::{Textarea, TextareaState},
    prelude::*,
};

use crate::{Text, tokens, widgets::frame};

/// A multi-line field named `name` in a frame, over the caller's `state`, as a text field's is: `TextareaState::new(..)`
/// with `.auto_grow(min_rows, max_rows)` for one that grows with its text. The text role's family and size, never its
/// case or tracking, which the caret would not follow.
pub fn textarea(state: &Entity<TextareaState>, name: impl Into<SharedString>, cx: &App) -> Div {
    let t = tokens(cx);
    let face = t.character.of_text(Text::Field);
    let editor = Textarea::new(state)
        .appearance(false)
        .aria_label(name)
        .px_0()
        .font_family(t.family(face).clone())
        .text_size(t.text(face.size))
        .letter_spacing(0.)
        .text_transform(TextTransform::None);
    frame(cx).w_full().px(t.u(3.)).py(t.u(2.)).child(editor)
}
