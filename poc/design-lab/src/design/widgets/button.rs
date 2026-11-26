use gpui_kit::{App, BoxShadow, Div, ElementId, InteractiveElement, ParentElement, SharedString, Stateful, Styled, div, px};

use super::text::styled;
use crate::design::{Radius, Role, Text, tokens};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    Solid,
    Soft,
    Outline,
    Ghost,
}

/// Heights follow the style, never density.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Sm,
    Md,
    Lg,
}

/// A button with a caption; the caller adds the click.
pub fn button(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    variant: Variant,
    role: Role,
    size: Size,
    cx: &App,
) -> Stateful<Div> {
    pressable(id, variant, role, size, cx).child(text.into())
}

/// A button's face and caption style with no content: the caller adds icons, text and the click.
pub fn pressable(id: impl Into<ElementId>, variant: Variant, role: Role, size: Size, cx: &App) -> Stateful<Div> {
    let t = tokens(cx);
    let c = &t.color;
    let tone = c.tone(role);
    let neutral = role == Role::Neutral;
    let control = t.character.controls[size as usize];
    let ring = |color| BoxShadow::new(px(0.), px(0.), color).spread_radius(px(1.)).inset();
    let base = styled(div(), Text::Label, t)
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap(t.u(2.5))
        .h(px(control.height))
        .px(px(if size == Size::Lg { 16. } else { 12. }))
        .rounded(t.radius(Radius::Base))
        .text_size(t.text(control.text))
        .cursor_pointer();
    match variant {
        Variant::Solid => base.bg(tone.base).text_color(tone.fg).hover(move |style| style.bg(tone.hover)),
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
