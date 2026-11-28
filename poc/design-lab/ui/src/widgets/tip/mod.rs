//! A tooltip: what an element says when the pointer rests on it, on the side it prefers, in a pop's material with a
//! nose when the theme has noses. The timing and the placement are gpui-base's: a delay before it shows, a grace period
//! in which the next one shows at once, the preferred side flipped and shifted to fit the window.

mod glide;
mod layer;
#[cfg(test)]
mod tests;
mod trigger;

use std::time::Duration;

use gpui_kit::{
    Bounds, Context, InteractiveElement, IntoElement, ParentElement, Pixels, Render, Role as Aria, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::*, px,
};

pub use layer::TipLayer;
pub use trigger::{Tipped, tipped};

use crate::{
    Text, tokens,
    widgets::{Side, pop_toward, text},
};

/// Between a nose's tip and the element it points at.
const AIR: Pixels = px(2.);

/// What a tooltip says and where it prefers to be. It is a hint: the control's own name is `control`'s.
#[derive(Clone)]
pub struct Tip {
    text: SharedString,
    side: Side,
    delay: Option<Duration>,
}

pub fn tip(text: impl Into<SharedString>) -> Tip {
    Tip { text: text.into(), side: Side::Top, delay: None }
}

impl Tip {
    /// The side of the element it prefers, above it by default.
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// How long the pointer rests before it shows, in place of the app's (`TooltipDefaults`); a tip entered within the
    /// grace period of another shows at once all the same.
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = Some(delay);
        self
    }
}

/// `.tip(..)` on a stateful element, which keys the tip by its id. Last: what it returns is no longer the element.
pub trait WithTip: StatefulInteractiveElement + IntoElement + Sized {
    fn tip(mut self, tip: Tip) -> Tipped {
        let key = self.interactivity().element_id.clone().expect("a stateful element has an id");
        tipped(key, self, tip)
    }
}

impl<E: StatefulInteractiveElement + IntoElement> WithTip for E {}

struct View {
    text: SharedString,
    target: Bounds<Pixels>,
    side: Side,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(test)]
        tests::SHOWN.with(|shown| shown.borrow_mut().push(self.text.clone()));
        let t = tokens(cx);
        let (body, gap) = pop_toward(self.target, cx);
        // A nose's tip stands off its target by a little, as a tooltip's does; a bare body already has its gap.
        let gap = if t.nose { gap + AIR } else { gap };
        let body = body
            .id("tip")
            .role(Aria::Tooltip)
            .aria_label(self.text.clone())
            .px(t.u(2.5))
            .py(t.u(1.5))
            .max_w(px(240.))
            .text_color(t.color.text_1)
            .child(text(Text::Tag, self.text.clone(), cx));
        // The gap the nose needs, on the placement's axis and on both of its sides: the overlay measures what it
        // places, and the side it lands on is not known here. A tip flips a gap sooner than it must.
        div().map(|wrap| if self.side.vertical() { wrap.py(gap) } else { wrap.px(gap) }).child(body)
    }
}
