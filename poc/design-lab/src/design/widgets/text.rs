use gpui_kit::{App, Div, FontWeight, ParentElement, SharedString, Styled, div, prelude::*, px};

use crate::design::{Radius, Role, Tokens, tokens};

/// In capitals when the character asks; an allocation per frame until the fork's text-transform.
pub(super) fn cased(text: impl Into<SharedString>, t: &Tokens) -> SharedString {
    let text = text.into();
    if t.character.caps { text.to_uppercase().into() } else { text }
}

/// The mono family on metadata when the character asks, else the inherited one.
pub(super) fn meta_font<E: Styled>(element: E, t: &Tokens) -> E {
    if t.character.mono_meta { element.font_family(t.mono().clone()) } else { element }
}

/// The micro-label naming the value under it; pass it in capitals.
pub fn eyebrow(text: impl Into<SharedString>, cx: &App) -> Div {
    let t = tokens(cx);
    div().text_size(t.text(11.)).font_weight(FontWeight::SEMIBOLD).text_color(t.color.text_3).child(text.into())
}

pub fn title(text: impl Into<SharedString>, cx: &App) -> Div {
    let t = tokens(cx);
    div().text_size(t.text(20.)).font_weight(FontWeight(650.)).text_color(t.color.text_1).child(cased(text, t))
}

pub fn label(text: impl Into<SharedString>, cx: &App) -> Div {
    let t = tokens(cx);
    div().text_size(t.text(13.5)).font_weight(FontWeight::MEDIUM).text_color(t.color.text_1).child(cased(text, t))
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
        .child(cased(text, t))
}
