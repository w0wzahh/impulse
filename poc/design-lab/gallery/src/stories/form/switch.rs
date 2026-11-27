use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, prelude::*};
use tweak_ui::widgets::{Press, switch};

use crate::stories::{labelled, page, section, view};

const ITEMS: [&str; 3] = ["Hotkeys in game", "Sound cues", "Start with Windows"];

struct Switches([bool; 3]);

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Switches([true, false, true]))
}

impl Render for Switches {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        page(cx).child(section("PLAYGROUND", cx).children(ITEMS.iter().enumerate().map(|(at, &label)| {
            labelled(
                switch(("switch", at), label, self.0[at], cx).on_press(cx.listener(move |this, _, _, cx| {
                    this.0[at] = !this.0[at];
                    cx.notify();
                })),
                label,
                cx,
            )
        })))
    }
}
