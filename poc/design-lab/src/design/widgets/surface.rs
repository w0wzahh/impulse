use gpui_kit::{App, Deferred, Div, IntoElement, Styled, deferred, div, prelude::*, px};

use crate::design::{Face, Radius, tokens};

/// The side of a bar that meets the content.
#[derive(Clone, Copy, Debug)]
pub enum Edge {
    Top,
    Right,
    Bottom,
}

/// A card or panel on the stage.
pub fn panel(cx: &App) -> Div {
    let t = tokens(cx);
    face(&t.material.panel).rounded(t.radius(Radius::Xl))
}

/// A float over the page: menus, popovers, dialogs.
pub fn pop(cx: &App) -> Div {
    let t = tokens(cx);
    face(&t.material.pop).rounded(t.radius(Radius::Lg))
}

/// What opens over the page: drawn after it, its focus rings included, with its own rings over it.
pub fn overlay(element: impl IntoElement) -> Deferred {
    deferred(element).with_priority(1)
}

/// The window's chrome: a title bar, a sidebar, a status bar; a panel's material, a hairline on its `edge`.
pub fn bar(edge: Edge, cx: &App) -> Div {
    let face = &tokens(cx).material.bar;
    let bar = filled(face).border_color(face.stroke);
    match edge {
        Edge::Top => bar.border_t_1(),
        Edge::Right => bar.border_r_1(),
        Edge::Bottom => bar.border_b_1(),
    }
}

/// A field's or a select's outline, over the face it sits on.
pub fn frame(cx: &App) -> Div {
    let t = tokens(cx);
    div().rounded(t.radius(Radius::Base)).border_1().border_color(t.color.stroke_2)
}

/// Accent corners over a featured panel, which must be `relative`; none unless the style asks.
pub fn brackets(cx: &App) -> Vec<Div> {
    let t = tokens(cx);
    if !t.character.brackets {
        return Vec::new();
    }
    let bracket = || div().absolute().size(px(10.)).border_color(t.color.accent.base);
    vec![
        bracket().left(px(-1.)).top(px(-1.)).border_l_2().border_t_2(),
        bracket().right(px(-1.)).top(px(-1.)).border_r_2().border_t_2(),
        bracket().left(px(-1.)).bottom(px(-1.)).border_l_2().border_b_2(),
        bracket().right(px(-1.)).bottom(px(-1.)).border_r_2().border_b_2(),
    ]
}

fn face(face: &Face) -> Div {
    filled(face).border_1().border_color(face.stroke).shadow(face.shadows.clone())
}

fn filled(face: &Face) -> Div {
    div().bg(face.fill).when_some(face.backdrop, |div, filter| div.backdrop_filter(filter))
}
