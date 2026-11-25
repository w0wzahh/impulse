use std::rc::Rc;

use gpui_kit::{App, Div, ElementId, FontWeight, Hsla, SharedString, Stateful, Window, div, prelude::*, px};

use super::text::{meta_font, voiced};
use crate::design::{Radius, Tokens, knobs::Choices, tokens};

/// One of a knob's options. Soft: the current one in the accent's wash, in a well (the web's `ToggleGroup`).
/// Solid: filled with the accent, in a hairline frame (Impulse's).
pub fn segmented<T: Choices>(id: &'static str, current: T, on_pick: impl Fn(T, &mut Window, &mut App) + 'static, cx: &App) -> Div {
    let t = tokens(cx);
    let c = t.color;
    let solid = t.character.solid_pick;
    let on_pick = Rc::new(on_pick);
    let track = div().flex().rounded(t.radius(Radius::Base)).map(|track| match solid {
        true => track.border_1().border_color(c.stroke_2),
        // The hover wash reads on every surface.
        false => track.p(px(3.)).gap(px(2.)).bg(c.hover),
    });
    track.children(T::ALL.iter().enumerate().map(|(index, &option)| {
        let on_pick = on_pick.clone();
        let lit = (option == current).then_some(if solid { (c.accent.base, c.accent.fg) } else { (c.accent.soft, c.accent.ink) });
        cell(option.label(), lit, t)
            .id((id, index))
            .flex_1()
            .h(px(28.))
            .cursor_pointer()
            .when(lit.is_none(), |cell| cell.hover(move |style| style.text_color(c.text_1)))
            .on_click(move |_, window, cx| on_pick(option, window, cx))
    }))
}

/// The caller adds the click.
pub fn switch(id: impl Into<ElementId>, on: bool, cx: &App) -> Stateful<Div> {
    let t = tokens(cx);
    let c = t.color;
    if t.character.solid_pick {
        // An off-on pair, as Impulse's.
        let pair = |text, lit| cell(text, lit, t).w(px(34.)).h_full().px_0();
        return div()
            .id(id)
            .flex()
            .flex_none()
            .h(px(24.))
            .border_1()
            .border_color(c.stroke_2)
            .rounded(t.radius(Radius::Sm))
            .cursor_pointer()
            .child(pair("Off", (!on).then_some((c.neutral.soft, c.text_1))))
            .child(pair("On", on.then_some((c.accent.base, c.accent.fg))));
    }
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .w(px(34.))
        .h(px(20.))
        .p(px(2.))
        .rounded(px(10.))
        .cursor_pointer()
        .bg(if on { c.accent.base } else { c.stroke_3 })
        .when(on, |track| track.justify_end())
        .child(div().size(px(16.)).rounded(px(8.)).bg(c.thumb).shadow(vec![t.elevation.thumb.clone()]))
}

/// A color to pick, ringed while picked; the caller adds the click.
pub fn swatch(id: impl Into<ElementId>, color: impl Into<Hsla>, picked: bool, cx: &App) -> Stateful<Div> {
    let ring = tokens(cx).color.text_1;
    div()
        .id(id)
        .size(px(26.))
        .flex_none()
        .p(px(3.))
        .rounded(px(13.))
        .border_2()
        .border_color(if picked { ring } else { ring.opacity(0.) })
        .cursor_pointer()
        .child(div().size_full().rounded(px(9.)).bg(color.into()))
}

/// An option's box: `lit` is its fill and ink, else it is muted.
fn cell(text: impl Into<SharedString>, lit: Option<(Hsla, Hsla)>, t: &Tokens) -> Div {
    let mono = t.character.mono_meta;
    div()
        .flex()
        .justify_center()
        .items_center()
        .px(t.u(3.))
        .rounded(t.radius(Radius::Sm))
        .text_size(t.text(if mono { 11.5 } else { 12.5 }))
        .font_weight(if mono { FontWeight::BOLD } else { FontWeight::MEDIUM })
        .map(|cell| meta_font(cell, t))
        .map(|cell| match lit {
            Some((fill, ink)) => cell.bg(fill).text_color(ink),
            None => cell.text_color(t.color.text_2),
        })
        .map(|cell| voiced(cell, t))
        .child(text.into())
}
