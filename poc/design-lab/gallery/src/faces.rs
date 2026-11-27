//! The gallery's own compositions of kit parts: what a kit control takes from its app.

use gpui_kit::{App, Div, ElementId, InteractiveElement, ParentElement, SharedString, Stateful, Styled, px};
use tweak_ui::{
    Text, tokens,
    widgets::{frame, text},
};

use crate::icons::Icon;

/// A select's trigger: the current label and a chevron, in a frame.
pub fn select_face(id: impl Into<ElementId>, label: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    let t = tokens(cx);
    frame(cx)
        .id(id)
        .h(px(30.))
        .flex()
        .items_center()
        .justify_between()
        .px(t.u(2.5))
        .cursor_pointer()
        .child(text(Text::Field, label, cx))
        .child(Icon::ChevronDown.svg(11., t.color.text_3))
}
