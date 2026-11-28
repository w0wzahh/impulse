use gpui_kit::{
    App, Div, ElementId, FontWeight, InteractiveElement, ParentElement, SharedString, Stateful, Styled, TextTransform, div, px,
};

use tweak_theme::Type;

use crate::{Radius, Role, Text, Tokens, tokens};

/// `element` in `face`'s family and the fallbacks for the scripts it does not cover.
pub(crate) fn typeset<E: Styled>(mut element: E, face: Type, t: &Tokens) -> E {
    element.text_style().font_fallbacks = t.fallbacks().cloned();
    element.font_family(t.family(face).clone())
}

/// A text role on any element: family, size, weight, case and tracking, all set, so nothing leaks from a parent.
pub fn styled<E: Styled>(element: E, role: Text, t: &Tokens) -> E {
    let face = t.character.of_text(role);
    typeset(element, face, t)
        .text_size(t.text(face.size))
        .font_weight(FontWeight(face.weight))
        .letter_spacing(face.tracking)
        .text_transform(if face.caps { TextTransform::Uppercase } else { TextTransform::None })
}

/// Text in a role, in the color it inherits.
pub fn text(role: Text, content: impl Into<SharedString>, cx: &App) -> Div {
    styled(div(), role, tokens(cx)).child(content.into())
}

pub fn eyebrow(content: impl Into<SharedString>, cx: &App) -> Div {
    text(Text::Eyebrow, content, cx).text_color(tokens(cx).color.text_3)
}

pub fn title(content: impl Into<SharedString>, cx: &App) -> Div {
    text(Text::Title, content, cx).text_color(tokens(cx).color.text_1)
}

pub fn name(content: impl Into<SharedString>, cx: &App) -> Div {
    text(Text::Name, content, cx).text_color(tokens(cx).color.text_1)
}

pub fn hint(content: impl Into<SharedString>, cx: &App) -> Div {
    text(Text::Hint, content, cx).text_color(tokens(cx).color.text_3)
}

pub fn figure(content: impl Into<SharedString>, cx: &App) -> Div {
    text(Text::Figure, content, cx).text_color(tokens(cx).color.text_1)
}

/// A small tag in a role's wash.
pub fn badge(content: impl Into<SharedString>, role: Role, cx: &App) -> Div {
    let t = tokens(cx);
    let tone = t.color.tone(role);
    text(Text::Tag, content, cx).flex_none().px(t.u(2.)).py(px(1.)).rounded(t.radius(Radius::Full)).bg(tone.soft).text_color(tone.ink)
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
