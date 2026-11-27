use gpui_kit::{AnyView, App, Context, IntoElement, Render, StatefulInteractiveElement, Window, prelude::*};
use tweak_ui::{
    Role,
    widgets::{Size, Variant, button, hint, tip},
};

use super::{page, row, section, view};

struct Tooltips;

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Tooltips)
}

impl Render for Tooltips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        page(cx).child(
            section("HOVER", cx).child(
                row(cx)
                    .child(button("save", "Save", Variant::Solid, Role::Accent, Size::Md, cx).tooltip(tip("Writes the file to disk")))
                    .child(
                        button("discard", "Discard", Variant::Outline, Role::Danger, Size::Md, cx)
                            .tooltip(tip("Drops every change since the last save")),
                    )
                    .child(hint("A tooltip is a hint: the control keeps its own name.", cx)),
            ),
        )
    }
}
