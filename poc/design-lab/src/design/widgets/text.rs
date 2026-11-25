use gpui_kit::{App, Div, FontWeight, ParentElement, SharedString, Styled, div, px};

use crate::design::{Radius, Role, tokens};

/// The micro-label naming the value under it; pass it uppercase (GPUI has no text-transform).
pub fn eyebrow(text: impl Into<SharedString>, cx: &App) -> Div {
    let t = tokens(cx);
    div().text_size(t.text(11.)).font_weight(FontWeight::SEMIBOLD).text_color(t.color.text_3).child(text.into())
}

pub fn title(text: impl Into<SharedString>, cx: &App) -> Div {
    let t = tokens(cx);
    div().text_size(t.text(20.)).font_weight(FontWeight(650.)).text_color(t.color.text_1).child(text.into())
}

pub fn label(text: impl Into<SharedString>, cx: &App) -> Div {
    let t = tokens(cx);
    div().text_size(t.text(13.5)).font_weight(FontWeight::MEDIUM).text_color(t.color.text_1).child(text.into())
}

pub fn hint(text: impl Into<SharedString>, cx: &App) -> Div {
    let t = tokens(cx);
    div().text_size(t.text(12.5)).text_color(t.color.text_3).child(text.into())
}

/// A small pill in a role's wash.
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
        .child(text.into())
}
