use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, base::Align, prelude::*, px};
use tweak_ui::widgets::{Dropdown, MenuEvent, hint};

use crate::{
    faces::select_face,
    stories::{page, row, section, setter, view},
};

const OPTIONS: [&str; 4] = ["Flat", "Subtle", "Glass", "Outline"];

/// Which select: as wide as its trigger, a wide list from its start, a wide list to its end.
const SELECTS: usize = 3;

struct Selects {
    /// Each select's current option, and whether its list is open.
    state: [(usize, bool); SELECTS],
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Selects { state: [(0, false); SELECTS] })
}

impl Selects {
    fn select(&self, which: usize, width: f32, cx: &mut Context<Self>) -> Dropdown {
        let on_event = setter(cx, move |this: &mut Self, event| match event {
            MenuEvent::Pick(at) => this.state[which] = (at, false),
            MenuEvent::Open(open) => this.state[which].1 = open,
        });
        let (current, open) = self.state[which];
        let id = ("dropdown", which);
        Dropdown::new(move |label| select_face(id, label, cx).w(px(width)), "Surface", OPTIONS, current, on_event).open(open)
    }
}

impl Render for Selects {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        page(cx).child(section("SELECT", cx).child(self.select(0, 240., cx))).child(
            section("A LIST WIDER THAN ITS TRIGGER", cx)
                .child(
                    row(cx)
                        .child(self.select(1, 110., cx).width(px(240.)))
                        .child(self.select(2, 110., cx).width(px(240.)).align(Align::End)),
                )
                .child(hint("The first list lines up with its trigger's start, the second with its end.", cx)),
        )
    }
}
