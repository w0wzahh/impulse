use std::rc::Rc;

use gpui_kit::{AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce, Role as Aria, SharedString, Window, div, prelude::*};
use gpui_kit::{
    StyleRefinement,
    base::{MotionReveal, StyledExt},
};

use crate::{
    motion::slide,
    tokens,
    widgets::{
        button::glyph,
        control::{Press, control},
        icon,
    },
};

const GLYPH: f32 = 14.;

pub(crate) type OnToggle = Rc<dyn Fn(bool, &mut Window, &mut App)>;

struct Fold {
    id: ElementId,
    name: SharedString,
    open: bool,
    on_toggle: OnToggle,
}

/// A header over a body. With `fold` the whole header is a button with a chevron at its end that opens and closes the
/// body; without it the body is always there. The caller keeps whether it is open, as a select's owner does. The body
/// grows and shrinks while the theme's motion allows it, and is no part of the tree once it has shrunk.
#[derive(IntoElement)]
pub struct Collapsible {
    header: AnyElement,
    fold: Option<Fold>,
    glyphs: (&'static str, &'static str),
    body: Vec<AnyElement>,
    style: StyleRefinement,
}

pub fn collapsible(header: impl IntoElement) -> Collapsible {
    Collapsible {
        header: header.into_any_element(),
        fold: None,
        glyphs: (glyph::CHEVRON_DOWN, glyph::CHEVRON_UP),
        body: Vec::new(),
        style: StyleRefinement::default(),
    }
}

impl Collapsible {
    /// Makes the header a button named `name`, which sends the state it asks for.
    pub fn fold(
        self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        open: bool,
        on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.fold_with(id, name, open, Rc::new(on_toggle))
    }

    /// `fold` for a callback already boxed.
    pub(crate) fn fold_with(mut self, id: impl Into<ElementId>, name: impl Into<SharedString>, open: bool, on_toggle: OnToggle) -> Self {
        self.fold = Some(Fold { id: id.into(), name: name.into(), open, on_toggle });
        self
    }

    /// The svgs of the chevron closed and open, paths in the app's assets, over the stock down and up.
    pub fn glyphs(mut self, closed: &'static str, open: &'static str) -> Self {
        self.glyphs = (closed, open);
        self
    }
}

impl ParentElement for Collapsible {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(elements);
    }
}

impl Styled for Collapsible {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Collapsible {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { header, fold, glyphs, body, style } = self;
        let t = tokens(cx);
        let gap = t.u(2.);
        let column = div().flex().flex_col();
        let body = (!body.is_empty()).then(|| div().flex().flex_col().gap(gap).pt(gap).children(body));
        let Some(Fold { id, name, open, on_toggle }) = fold else {
            return column.child(header).children(body).refine_style(&style);
        };
        let chevron = icon(if open { glyphs.1 } else { glyphs.0 }, GLYPH, t.color.text_3);
        let row = div()
            .id(id.clone())
            .flex()
            .items_center()
            .justify_between()
            .gap(gap)
            .w_full()
            .cursor_pointer()
            .child(div().min_w_0().flex_1().child(header))
            .child(chevron);
        let head = control(row, Aria::Button, name, cx).aria_expanded(open).on_press(move |_, window, cx| on_toggle(!open, window, cx));
        let progress = slide((id.clone(), "reveal"), open, window, cx);
        // The reveal clips what overhangs its body, so only a body that is moving is in one.
        let body = body.and_then(|body| match (open, progress) {
            (true, 1.) => Some(body.into_any_element()),
            (false, 0.) => None,
            _ => Some(MotionReveal::new((id, "reveal"), progress, body.into_any_element()).into_any_element()),
        });
        column.child(head).children(body).refine_style(&style)
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc, time::Duration};

    use gpui_kit::{Context, Render, TestAppContext, px};
    use tweak_theme::{Knobs, Motion, Overrides, resolve};

    use super::*;
    use crate::testing::{app, draw, window_of};

    /// A folding header over a 40 px body, and the height the pair is drawn at.
    struct Fold {
        open: bool,
        height: Rc<Cell<f32>>,
    }

    impl Render for Fold {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let height = self.height.clone();
            div().on_children_prepainted(move |bounds, _, _| height.set(bounds[0].size.height.into())).child(
                collapsible(div().h(px(20.)).child("Header")).fold("fold", "Details", self.open, |_, _, _| {}).child(div().h(px(40.))),
            )
        }
    }

    /// The heights closed, a third of the way into opening, open, and closed again, at the level `motion`.
    fn heights(motion: Motion) -> [f32; 4] {
        let mut cx: TestAppContext = app();
        cx.update(|cx| crate::set(cx, &resolve(&Knobs { motion, ..Knobs::default() }, &Overrides::default(), None)));
        let height = Rc::new(Cell::new(0.));
        let window = window_of(&mut cx, {
            let height = height.clone();
            move |_| Fold { open: false, height }
        });
        let view = window.downcast::<Fold>().unwrap();
        let mut at = |open: Option<bool>, elapsed: Duration| {
            if let Some(open) = open {
                view.update(&mut cx, |view, _, cx| {
                    view.open = open;
                    cx.notify();
                })
                .unwrap();
            }
            cx.executor().advance_clock(elapsed);
            // A frame to measure the body, one to size it by what was measured.
            (0..3).for_each(|_| draw(&mut cx, window));
            height.get()
        };
        let closed = at(None, Duration::ZERO);
        let opening = at(Some(true), Duration::from_millis(60));
        let open = at(None, Duration::from_secs(1));
        let closed_again = at(Some(false), Duration::from_secs(1));
        [closed, opening, open, closed_again]
    }

    #[test]
    fn a_body_grows_and_shrinks_with_full_motion_and_snaps_with_none() {
        let [closed, opening, open, closed_again] = heights(Motion::Full);
        assert!(closed_again == closed && open > closed, "{closed} {open} {closed_again}");
        assert!(opening > closed && opening < open, "{closed} {opening} {open}");
        let [closed, opening, open, _] = heights(Motion::None);
        assert!(opening == open && open > closed, "{closed} {opening} {open}");
    }
}
