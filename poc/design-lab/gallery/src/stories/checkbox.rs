use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, prelude::*};
use tweak_ui::{
    Text, tokens,
    widgets::{Check, checkbox, hint, text},
};

use super::{page, row, section, view};

const ITEMS: [&str; 3] = ["Overlay", "Sound cues", "Auto update"];

struct Checkboxes {
    on: bool,
    items: [bool; ITEMS.len()],
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Checkboxes { on: true, items: [true, false, true] })
}

impl Render for Checkboxes {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let labelled = |check: Check, label: &'static str| {
            row(cx).gap(t.u(2.5)).child(checkbox(label, label, check)).child(text(Text::Body, label, cx))
        };
        let count = self.items.iter().filter(|&&on| on).count();
        let all = match count {
            0 => Check::Off,
            n if n == ITEMS.len() => Check::On,
            _ => Check::Mixed,
        };
        page(cx)
            .child(
                section("PLAYGROUND", cx).child(
                    row(cx)
                        .gap(t.u(2.5))
                        .child(checkbox("playground", "Playground", self.on).on_press(cx.listener(|this, _, _, cx| {
                            this.on = !this.on;
                            cx.notify();
                        })))
                        .child(text(Text::Body, "Press it, or Tab to it and press Space", cx)),
                ),
            )
            .child(
                section("STATES", cx).child(
                    row(cx)
                        .gap(t.u(6.))
                        .child(labelled(Check::Off, "Off"))
                        .child(labelled(Check::On, "On"))
                        .child(labelled(Check::Mixed, "Mixed")),
                ),
            )
            .child(
                section("SELECT ALL", cx).child(
                    row(cx)
                        .flex_col()
                        .items_start()
                        .child(
                            row(cx)
                                .gap(t.u(2.5))
                                .child(checkbox("all", "All", all).on_press(cx.listener(move |this, _, _, cx| {
                                    this.items.fill(count < ITEMS.len());
                                    cx.notify();
                                })))
                                .child(text(Text::Body, "All", cx)),
                        )
                        .children(ITEMS.iter().enumerate().map(|(at, &label)| {
                            row(cx)
                                .gap(t.u(2.5))
                                .child(checkbox(label, label, self.items[at]).on_press(cx.listener(move |this, _, _, cx| {
                                    this.items[at] = !this.items[at];
                                    cx.notify();
                                })))
                                .child(text(Text::Body, label, cx))
                        })),
                ),
            )
            .child(
                section("GLYPHS", cx).child(
                    row(cx)
                        .gap(t.u(2.5))
                        .child(checkbox("glyph", "Star", Check::On).glyphs("icons/star-fill.svg", "icons/minus.svg"))
                        .child(hint("`.glyphs(on, mixed)` takes the app's own svgs", cx)),
                ),
            )
    }
}
