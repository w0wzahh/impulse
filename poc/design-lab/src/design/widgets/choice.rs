use std::rc::Rc;

use gpui_kit::{App, Div, ElementId, FontWeight, Hsla, Stateful, Window, div, prelude::*, px};

use crate::design::{Radius, knobs::Choices, tokens};

/// One of a knob's options, the current one in the accent's soft tone (the web's `ToggleGroup`).
pub fn segmented<T: Choices>(id: &'static str, current: T, on_pick: impl Fn(T, &mut Window, &mut App) + 'static, cx: &App) -> Div {
    let t = tokens(cx);
    let c = t.color;
    let on_pick = Rc::new(on_pick);
    // The track is a well: the hover wash reads on every surface.
    div().flex().p(px(3.)).gap(px(2.)).rounded(t.radius(Radius::Base)).bg(c.hover).children(T::ALL.iter().enumerate().map(
        |(index, &option)| {
            let on_pick = on_pick.clone();
            div()
                .id((id, index))
                .flex()
                .flex_1()
                .justify_center()
                .items_center()
                .h(px(28.))
                .px(t.u(3.))
                .rounded(t.radius(Radius::Sm))
                .text_size(t.text(12.5))
                .font_weight(FontWeight::MEDIUM)
                .cursor_pointer()
                .map(|item| match option == current {
                    true => item.bg(c.accent.soft).text_color(c.accent.ink),
                    false => item.text_color(c.text_2).hover(move |style| style.text_color(c.text_1)),
                })
                .on_click(move |_, window, cx| on_pick(option, window, cx))
                .child(option.label())
        },
    ))
}

/// The caller adds the click.
pub fn switch(id: impl Into<ElementId>, on: bool, cx: &App) -> Stateful<Div> {
    let t = tokens(cx);
    let c = t.color;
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
