use gpui_kit::{App, Div, FontWeight, ParentElement, SharedString, Styled, TextTransform, div, prelude::*, px};

use crate::design::{Radius, Role, Tokens, tokens};

/// In spaced capitals when the character asks.
pub(super) fn voiced<E: Styled>(element: E, t: &Tokens) -> E {
    if t.character.caps { element.text_transform(TextTransform::Uppercase).letter_spacing(t.character.tracking) } else { element }
}

/// The mono family on metadata when the character asks, else the inherited one.
pub(super) fn meta_font<E: Styled>(element: E, t: &Tokens) -> E {
    if t.character.mono_meta { element.font_family(t.mono().clone()) } else { element }
}

/// The micro-label naming the value under it: the one role in capitals in every style.
pub fn eyebrow(text: impl Into<SharedString>, cx: &App) -> Div {
    let t = tokens(cx);
    div()
        .text_size(t.text(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(t.color.text_3)
        .text_transform(TextTransform::Uppercase)
        .letter_spacing(0.14)
        .child(text.into())
}

pub fn title(text: impl Into<SharedString>, cx: &App) -> Div {
    let t = tokens(cx);
    div()
        .text_size(t.text(20.))
        .font_weight(FontWeight(650.))
        .text_color(t.color.text_1)
        .letter_spacing(-0.01)
        .map(|div| voiced(div, t))
        .child(text.into())
}

pub fn label(text: impl Into<SharedString>, cx: &App) -> Div {
    let t = tokens(cx);
    div().text_size(t.text(13.5)).font_weight(FontWeight::MEDIUM).text_color(t.color.text_1).map(|div| voiced(div, t)).child(text.into())
}

pub fn hint(text: impl Into<SharedString>, cx: &App) -> Div {
    let t = tokens(cx);
    div().text_size(t.text(12.5)).text_color(t.color.text_3).child(text.into())
}

/// A big number: a stat's value.
pub fn figure(text: impl Into<SharedString>, cx: &App) -> Div {
    let t = tokens(cx);
    div().text_size(t.text(28.)).font_weight(FontWeight(650.)).text_color(t.color.text_1).map(|div| meta_font(div, t)).child(text.into())
}

/// A small tag in a role's wash.
pub fn badge(text: impl Into<SharedString>, role: Role, cx: &App) -> Div {
    let t = tokens(cx);
    let tone = t.color.tone(role);
    div()
        .flex_none()
        .px(t.u(2.))
        .py(px(1.))
        .rounded(t.radius(Radius::Full))
        .bg(tone.soft)
        .text_color(tone.ink)
        .text_size(t.text(11.5))
        .font_weight(FontWeight::MEDIUM)
        .map(|div| meta_font(div, t))
        .map(|div| voiced(div, t))
        .child(text.into())
}
