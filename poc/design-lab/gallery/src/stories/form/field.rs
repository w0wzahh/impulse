use gpui_kit::{AnyView, App, AppContext, Context, Entity, IntoElement, Render, Window, component::input::InputState, prelude::*};
use tweak_ui::widgets::field;

use crate::stories::{page, section, text_box, view};

/// One state for each sample: two fields on one state would share a caret and a tab stop.
struct Fields {
    plain: Entity<InputState>,
    hinted: Entity<InputState>,
    required: Entity<InputState>,
    wrong: Entity<InputState>,
}

pub fn make(window: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |cx| Fields {
        plain: cx.new(|cx| InputState::new(window, cx).placeholder("Player")),
        hinted: cx.new(|cx| InputState::new(window, cx).placeholder("123456")),
        required: cx.new(|cx| InputState::new(window, cx).placeholder("Player")),
        wrong: cx.new(|cx| InputState::new(window, cx).default_value("not an address")),
    })
}

impl Render for Fields {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        page(cx)
            .child(section("CAPTION", cx).child(field("Name").child(text_box(&self.plain, "Name", false, cx))))
            .child(section("HINT", cx).child(field("Code").hint("Six digits, from the app").child(text_box(
                &self.hinted,
                "Code",
                false,
                cx,
            ))))
            .child(section("REQUIRED", cx).child(field("Name").required().child(text_box(&self.required, "Name", false, cx))))
            .child(section("ERROR", cx).child(
                field("Email").required().hint("Never shown: the error takes its place").error("Not an email address").child(text_box(
                    &self.wrong,
                    "Email",
                    false,
                    cx,
                )),
            ))
    }
}
