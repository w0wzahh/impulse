use gpui_kit::{AnyView, App, Context, IntoElement, Render, Window, prelude::*};
use tweak_ui::{
    Role,
    widgets::{Dialog, Dialogs, Press, Size, Variant, button, dialog, dialog_card, hint},
};

use super::{page, row, section, view};

struct Demo;

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Demo)
}

/// Opens `what` over the window's other dialogs.
fn open(what: Dialog, window: &mut Window, cx: &mut App) {
    if let Some(dialogs) = Dialogs::of(window, cx) {
        dialogs.open(what, window, cx);
    }
}

fn discard() -> Dialog {
    dialog("Discard draft?", |this, _, cx| {
        let (cancel, confirm) = (this.clone(), this.clone());
        dialog_card()
            .title("Discard draft?")
            .description("What you wrote is not saved anywhere else. Escape or a press outside the card keeps it.")
            .actions([
                button("cancel", "Keep editing", Variant::Outline, Role::Neutral, Size::Md, cx)
                    .on_press(move |_, w, cx| cancel.close(w, cx)),
                button("discard", "Discard", Variant::Solid, Role::Danger, Size::Md, cx).on_press(move |_, w, cx| confirm.close(w, cx)),
            ])
            .into_any_element()
    })
    .alert()
}

/// A dialog that opens another over itself: `depth` is how many there are already.
fn stacked(depth: usize) -> Dialog {
    dialog(format!("Dialog {depth}"), move |this, _, cx| {
        let close = this.clone();
        dialog_card()
            .title(format!("Dialog {depth}"))
            .description("Open another over it: the ones under it lift and fade, a third deep goes. Escape closes the top one.")
            .actions([
                button("close", "Close", Variant::Outline, Role::Neutral, Size::Md, cx).on_press(move |_, w, cx| close.close(w, cx)),
                button("deeper", "Open another", Variant::Solid, Role::Accent, Size::Md, cx)
                    .on_press(move |_, w, cx| open(stacked(depth + 1), w, cx)),
            ])
            .into_any_element()
    })
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        page(cx)
            .child(
                section("DIALOG", cx)
                    .child(
                        row(cx).child(
                            button("open", "Open a dialog", Variant::Outline, Role::Neutral, Size::Md, cx)
                                .on_press(|_, w, cx| open(stacked(1), w, cx)),
                        ),
                    )
                    .child(hint(
                        "Focus goes into it, Tab stays in it, Escape or a press outside closes it and the focus goes back here.",
                        cx,
                    )),
            )
            .child(
                section("ALERT", cx)
                    .child(
                        row(cx).child(
                            button("alert", "Discard the draft", Variant::Outline, Role::Danger, Size::Md, cx)
                                .on_press(|_, w, cx| open(discard(), w, cx)),
                        ),
                    )
                    .child(hint("An alert has its own role and is not closed by a press on the scrim.", cx)),
            )
            .child(section("MOTION", cx).child(hint(
                "Tweaks, Motion: full lifts and fades the dialogs under the top one, reduced only fades them, none snaps.",
                cx,
            )))
    }
}
