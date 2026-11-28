use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, prelude::*};
use tweak_ui::{
    Role,
    widgets::{Press, Size, Spot, Toast, Toasts, Variant, button, hint, toast},
};

use super::{page, row, section, view};

const SPOTS: [(&str, &str, Spot); 6] = [
    ("top-left", "Top left", Spot::TopLeft),
    ("top-center", "Top center", Spot::TopCenter),
    ("top-right", "Top right", Spot::TopRight),
    ("bottom-left", "Bottom left", Spot::BottomLeft),
    ("bottom-center", "Bottom center", Spot::BottomCenter),
    ("bottom-right", "Bottom right", Spot::BottomRight),
];

struct Demo;

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Demo)
}

/// Shows `what` in the window's corner.
fn show(what: Toast, window: &mut Window, cx: &mut App) {
    if let Some(toasts) = Toasts::of(window, cx) {
        toasts.push(what, cx);
    }
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tone = |id: &'static str, label: &'static str, role: Role, what: Toast, cx: &App| {
            button(id, label, Variant::Outline, role, Size::Md, cx).on_press(move |_, w, cx| show(what.clone(), w, cx))
        };
        page(cx)
            .child(
                section("TONES", cx)
                    .child(
                        row(cx)
                            .child(tone("neutral", "Neutral", Role::Neutral, toast("Saved").body("The preset is on disk."), cx))
                            .child(tone("success", "Success", Role::Success, toast("Updated").role(Role::Success), cx))
                            .child(tone("warning", "Warning", Role::Warning, toast("Low on space").role(Role::Warning), cx))
                            .child(tone("danger", "Danger", Role::Danger, toast("Could not save").role(Role::Danger), cx)),
                    )
                    .child(hint(
                        "A toast goes by itself after five seconds, and waits while the pointer or the focus is on the stack.",
                        cx,
                    )),
            )
            .child(
                section("ACTION", cx)
                    .child(row(cx).child(tone(
                        "action",
                        "Delete",
                        Role::Neutral,
                        toast("Preset deleted").sticky().action("Undo", |_, _| {}),
                        cx,
                    )))
                    .child(hint(
                        "It stays until it is dismissed, from its button, its action or the cross. The focus goes back where it was.",
                        cx,
                    )),
            )
            .child(
                section("PLACE", cx)
                    .child(row(cx).children(SPOTS.iter().map(|&(id, label, spot)| {
                        button(id, label, Variant::Outline, Role::Neutral, Size::Md, cx).on_press(move |_, w, cx| {
                            if let Some(toasts) = Toasts::of(w, cx) {
                                toasts.place(spot, cx);
                            }
                            show(toast(label).body("The stack stands here from now on."), w, cx);
                        })
                    })))
                    .child(hint(
                        "A corner, or the middle of the top or the bottom edge. It is the window's, and it starts at the bottom right.",
                        cx,
                    )),
            )
            .child(
                section("STACK", cx)
                    .child(row(cx).child(button("many", "Show several", Variant::Outline, Role::Neutral, Size::Md, cx).on_press(
                        |_, w, cx| {
                            for at in 1..=4 {
                                show(
                                    toast(format!("Toast {at}")).body("Older ones sit behind the newest, and open under the pointer."),
                                    w,
                                    cx,
                                );
                            }
                        },
                    )))
                    .child(hint("Five show at once; the older ones are hidden, and still run out their time.", cx)),
            )
    }
}
