use gpui_kit::{AnyView, App, AppContext, Context, Entity, IntoElement, Render, Window, div, prelude::*, px};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Dropdown, MenuEvent, Popover, Press, Side, Size, Variant, button, hint, popover, text},
};

use super::{page, row, section, setter, view};
use crate::faces::select_face;

const OPTIONS: [&str; 4] = ["Flat", "Subtle", "Glass", "Outline"];

/// What the form's dropdown shows: kept here, as a popover's content is built each frame it is shown.
struct Pick {
    current: usize,
    open: bool,
}

struct Demo {
    pick: Entity<Pick>,
    /// Whether the popover its owner opens is open.
    owned: bool,
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |cx| Demo { pick: cx.new(|_| Pick { current: 0, open: false }), owned: false })
}

/// A button that opens a popover saying `words`, preferring `side`.
fn sample(label: &'static str, side: Side, words: &'static str, cx: &App) -> Popover {
    let trigger = button(label, label, Variant::Outline, Role::Neutral, Size::Md, cx);
    popover(label, trigger, move |_, _, cx| text(Text::Body, words, cx)).side(side).width(px(220.))
}

/// A popover with a dropdown: its list opens over the popover.
fn form(pick: Entity<Pick>, cx: &App) -> Popover {
    let trigger = button("form", "Appearance", Variant::Outline, Role::Neutral, Size::Md, cx);
    popover("Appearance", trigger, move |this, _, cx| {
        let (current, open) = (pick.read(cx).current, pick.read(cx).open);
        let weak = pick.downgrade();
        let on_event = move |event, _: &mut Window, cx: &mut App| {
            weak.update(cx, |pick, cx| {
                match event {
                    MenuEvent::Pick(at) => (pick.current, pick.open) = (at, false),
                    MenuEvent::Open(open) => pick.open = open,
                }
                cx.notify();
            })
            .ok();
        };
        let select = Dropdown::new(|label| select_face("surface", label, cx).w_full(), "Surface", OPTIONS, current, on_event).open(open);
        let close = this.clone();
        div()
            .flex()
            .flex_col()
            .gap(tokens(cx).u(3.))
            .child(text(Text::Body, "A list opened in a popover is over it.", cx))
            .child(select)
            .child(
                div()
                    .flex()
                    .justify_end()
                    .child(button("done", "Done", Variant::Solid, Role::Accent, Size::Md, cx).on_press(move |_, w, cx| close.close(w, cx))),
            )
    })
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pick = self.pick.clone();
        page(cx)
            .child(
                section("SIDES", cx)
                    .child(
                        row(cx)
                            .child(sample("Top", Side::Top, "Above its button, the side it prefers.", cx))
                            .child(sample("Right", Side::Right, "To the right of its button.", cx))
                            .child(sample("Bottom", Side::Bottom, "Below its button, the default.", cx))
                            .child(sample("Left", Side::Left, "To the left of its button.", cx)),
                    )
                    .child(hint("The focus goes into it, Escape or a press outside closes it and the focus goes back to the button.", cx)),
            )
            .child(
                section("AT AN EDGE", cx)
                    .child(div().flex().justify_end().child(sample("Right edge", Side::Right, "Prefers the right, flips to the left.", cx)))
                    .child(hint(
                        "A side is a preference: it flips to the opposite side, and shifts into the window, when it does not fit.",
                        cx,
                    )),
            )
            .child(
                section("FORM", cx)
                    .child(row(cx).child(form(pick, cx)))
                    .child(hint("A dropdown in it opens over it, and Escape closes the list before the popover.", cx)),
            )
            .child(
                section("OPENED BY ITS OWNER", cx)
                    .child(
                        row(cx)
                            .child(button("elsewhere", "Open it from here", Variant::Solid, Role::Accent, Size::Md, cx).on_press(
                                cx.listener(|this, _, _, cx| {
                                    this.owned = true;
                                    cx.notify();
                                }),
                            ))
                            .child(
                                sample("Owned", Side::Bottom, "Opened by a button elsewhere, and told when it is closed.", cx)
                                    .open(self.owned)
                                    .on_open_change(setter(cx, |this: &mut Demo, open: bool| this.owned = open)),
                            ),
                    )
                    .child(hint("Its owner says whether it is open; a press, Escape or a press outside only ask it to close.", cx)),
            )
            .child(
                section("MOTION", cx)
                    .child(hint("Tweaks, Motion: full rises it into place and fades it, reduced only fades, none snaps.", cx)),
            )
    }
}
