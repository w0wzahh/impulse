use gpui_kit::{
    App, Bounds, BoxShadow, Corners, Deferred, Div, IntoElement, Styled, canvas, deferred, div, fill, point, prelude::*, px, size,
};

use crate::design::{Face, Pattern, Radius, tokens};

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

/// The page's background: its color, the accent's soft blobs and a dot or line pattern; fills its parent.
pub fn stage(cx: &App) -> impl IntoElement {
    let look = tokens(cx).stage.clone();
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<gpui_kit::Pixels>, _, window, _| {
            window.paint_quad(fill(bounds, look.base));
            let (w, h) = (bounds.size.width.as_f32(), bounds.size.height.as_f32());
            // GPUI has no radial gradient: a blob is the blurred shadow of an ellipse. A blur wider than its core
            // spreads the color too thin to see, so the core keeps 0.4 of the radii and the blur the rest.
            for blob in &look.blobs {
                let (rx, ry) = (blob.radii.0 * w, blob.radii.1 * h);
                let core = size(px(rx * 0.8), px(ry * 0.8));
                let center = point(bounds.left() + px(blob.at.0 * w), bounds.top() + px(blob.at.1 * h));
                let shape = Bounds::new(point(center.x - core.width / 2., center.y - core.height / 2.), core);
                let blur = BoxShadow::new(px(0.), px(0.), blob.color).blur_radius(px(rx.min(ry) * 0.4));
                window.paint_drop_shadows(shape, Corners::all(core.width.min(core.height) / 2.), &[blur]);
            }
            match look.pattern {
                Some(Pattern::Dots { step, color }) => {
                    let mut y = bounds.top() + px(step / 2. - 1.);
                    while y < bounds.bottom() {
                        let mut x = bounds.left() + px(step / 2. - 1.);
                        while x < bounds.right() {
                            window.paint_quad(fill(Bounds::new(point(x, y), size(px(2.), px(2.))), color).corner_radii(px(1.)));
                            x += px(step);
                        }
                        y += px(step);
                    }
                }
                Some(Pattern::Grid { step, color }) => {
                    let mut x = bounds.left() + px(step - 1.);
                    while x < bounds.right() {
                        window.paint_quad(fill(Bounds::new(point(x, bounds.top()), size(px(1.), bounds.size.height)), color));
                        x += px(step);
                    }
                    let mut y = bounds.top() + px(step - 1.);
                    while y < bounds.bottom() {
                        window.paint_quad(fill(Bounds::new(point(bounds.left(), y), size(bounds.size.width, px(1.))), color));
                        y += px(step);
                    }
                }
                None => {}
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}
