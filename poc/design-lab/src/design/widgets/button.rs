use gpui_kit::{
    App, BoxShadow, Div, ElementId, FontWeight, InteractiveElement, ParentElement, SharedString, Stateful, Styled, div, prelude::*, px,
};

use super::text::voiced;
use crate::design::{Radius, Role, tokens};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    Solid,
    Soft,
    Outline,
    Ghost,
}

/// Heights are fixed: density moves paddings and gaps, never a control's size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Sm,
    Md,
    Lg,
}

/// The caller adds the click.
pub fn button(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    variant: Variant,
    role: Role,
    size: Size,
    cx: &App,
) -> Stateful<Div> {
    let t = tokens(cx);
    let c = &t.color;
    let tone = c.tone(role);
    let neutral = role == Role::Neutral;
    let (height, pad, text_step) = match size {
        Size::Sm => (32., 12., 13.),
        Size::Md => (34., 12., 13.),
        Size::Lg => (36., 16., 13.5),
    };
    let ring = |color| BoxShadow::new(px(0.), px(0.), color).spread_radius(px(1.)).inset();
    let base = div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(px(height))
        .px(px(pad))
        .rounded(t.radius(Radius::Base))
        .text_size(t.text(text_step))
        .font_weight(if t.character.caps { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
        .cursor_pointer()
        .map(|base| voiced(base, t))
        .child(text.into());
    match variant {
        Variant::Solid => base.bg(tone.base).text_color(tone.fg).font_weight(FontWeight::SEMIBOLD).hover(move |style| style.bg(tone.hover)),
        Variant::Soft => base.bg(tone.soft).text_color(tone.ink).hover(move |style| style.bg(tone.soft_hover)),
        Variant::Outline => {
            let text = if neutral { c.text_2 } else { tone.ink };
            let (hover, text_hover) = (c.hover, if neutral { c.text_1 } else { tone.ink });
            base.text_color(text).shadow(vec![ring(tone.edge)]).hover(move |style| style.bg(hover).text_color(text_hover))
        }
        Variant::Ghost => {
            let (hover, text_1) = if role == Role::Danger { (tone.soft, tone.ink) } else { (c.hover, c.text_1) };
            base.text_color(if neutral { c.text_2 } else { tone.ink }).hover(move |style| style.bg(hover).text_color(text_1))
        }
    }
}
